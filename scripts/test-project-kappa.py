#!/usr/bin/env python3
"""Fail-closed unit test for project_kappa.py projector (av/kappa/1).

Verifies: 1 valid .av -> .kappa projection (strips attestation/cache fields,
recomputes claim_kappa, content-binds source_hash) + fail-closed rejections
for every refusal path: UNKNOWN_AV_FIELD, MISSING_FIELD (x10), BAD_HASH_FORMAT
(x3), CLAIM_KAPPA_MISMATCH, THEORY_KAPPA_MISMATCH (document method), SOURCE_NOT_FOUND,
SOURCE_HASH_MISMATCH, BAD_CONE_STATE, BAD_CLAIM_LEVEL, BAD_CHAIN_VERDICT, BAD_CONE.

The valid case writes a real .md source, its real .av anchor, projects to .kappa,
and asserts zero writeback, determinism, and that the projected .kappa passes
test-kappa-schema's validate_kappa.
"""
import hashlib
import json
import os
import sys
import tempfile
from importlib.util import spec_from_file_location, module_from_spec

HERE = os.path.dirname(os.path.abspath(__file__))

spec = spec_from_file_location("project_kappa", HERE + "/project_kappa.py")
proj = module_from_spec(spec)
spec.loader.exec_module(proj)

SCHEMA_PATH = HERE + "/../contracts/kappa.av"
schema = json.load(open(SCHEMA_PATH, "r", encoding="utf-8"))

spec_mod = spec_from_file_location("tks", HERE + "/test-kappa-schema.py")
tks = module_from_spec(spec_mod)
spec_mod.loader.exec_module(tks)
validate_kappa = tks.validate_kappa


def make_valid_av(tmpd):
    """Build a real .md source + .av anchor whose projection passes all checks."""
    md_bytes = b"# Kappa Producer ADR-0004\n\nFirst real .kappa source.\n"
    md_path = os.path.join(tmpd, "ADR-0004-kappa-producer.md")
    with open(md_path, "wb") as f:
        f.write(md_bytes)

    source_hash = proj.md_canon.md_sha256(md_bytes)
    claim = ("ADR-0004 kappa producer: project_kappa(av) turns the kappa layer from "
             "schema + validator + synthetic fixture into producer + real artifact; "
             "zero writeback; claim_kappa recomputed and compared; source_hash "
             "content-bound via md_canon; source_kappa = kappa_digest(kappa_obj).")
    claim_kappa = "sha256:" + hashlib.sha256(proj.canonical_json_bytes(claim)).hexdigest()
    theory_kappa = proj.kappa_digest(proj.THEORY_OBJECT)

    av = {
        "claim": claim,
        "claim_level": "universal",
        "cone_state": "unattempted",
        "cone": [],
        "method": "document",
        "chain_verdict": "NOT_EVALUATED",
        "source_path": "ADR-0004-kappa-producer.md",
        "source_hash": source_hash,
        "claim_kappa": claim_kappa,
        "theory_kappa": theory_kappa,
        # forbidden fields that must be dropped by the projector
        "signature_status": "unsigned",
        "signature": None,
        "transmission": "local",
        "holo_hash": "blake3:" + "d" * 64,
    }
    av_path = os.path.join(tmpd, "ADR-0004-kappa-producer.av")
    with open(av_path, "w") as f:
        json.dump(av, f, indent=2)
        f.write("\n")
    return md_path, av_path, av


def main():
    with tempfile.TemporaryDirectory() as tmpd:
        md_path, av_path, valid_av = make_valid_av(tmpd)

        # ---- Valid case: projects, strips forbidden fields, matches .kappa ----
        before_av_sha = "sha256:" + hashlib.sha256(open(av_path, "rb").read()).hexdigest()

        kappa_obj = proj.project_kappa(valid_av, av_path=av_path)

        assert kappa_obj["spec"] == "av/kappa/1", kappa_obj["spec"]
        for k in proj.KEPT_FIELDS:
            assert kappa_obj[k] == valid_av[k], k
        for stripped in ("signature_status", "signature", "transmission", "holo_hash"):
            assert stripped not in kappa_obj, stripped
        assert kappa_obj["claim_kappa"] == "sha256:" + hashlib.sha256(
            proj.canonical_json_bytes(valid_av["claim"])).hexdigest()

        errs = validate_kappa(kappa_obj, schema)
        assert not errs, errs

        # Determinism: two projections byte-identical
        kappa_obj2 = proj.project_kappa(valid_av, av_path=av_path)
        assert proj.canonical_json_bytes(kappa_obj) == proj.canonical_json_bytes(kappa_obj2)

        # Zero writeback: .av unchanged after projection
        after_av_sha = "sha256:" + hashlib.sha256(open(av_path, "rb").read()).hexdigest()
        assert before_av_sha == after_av_sha, "projector wrote back to .av"

        # ---- Fail-closed rejections ----
        bad_cases = []

        # UNKNOWN_AV_FIELD
        b = dict(valid_av); b["bogus_field"] = 1
        bad_cases.append(("unknown field", b))

        # MISSING_FIELD x10
        for f in proj.KEPT_FIELDS:
            b = dict(valid_av); del b[f]
            bad_cases.append((f"missing {f}", b))

        # BAD_HASH_FORMAT x3
        for hfield in ("source_hash", "claim_kappa", "theory_kappa"):
            b = dict(valid_av); b[hfield] = "blake3:" + "0" * 64
            bad_cases.append((f"blake3 in {hfield}", b))
        b = dict(valid_av); b["claim_kappa"] = "sha256:abc"
        bad_cases.append(("short sha256 claim_kappa", b))

        # CLAIM_KAPPA_MISMATCH
        b = dict(valid_av); b["claim_kappa"] = "sha256:" + "0" * 64
        bad_cases.append(("claim_kappa mismatch", b))

        # THEORY_KAPPA_MISMATCH (document method only)
        b = dict(valid_av); b["theory_kappa"] = "sha256:" + "0" * 64
        bad_cases.append(("theory_kappa mismatch (document)", b))

        # SOURCE_NOT_FOUND
        b = dict(valid_av); b["source_path"] = "NOPE.md"
        bad_cases.append(("source not found", b))

        # SOURCE_HASH_MISMATCH
        b = dict(valid_av); b["source_hash"] = "sha256:" + "0" * 64
        bad_cases.append(("source hash mismatch", b))

        # Enums
        b = dict(valid_av); b["cone_state"] = "bogus"
        bad_cases.append(("bad cone_state", b))
        b = dict(valid_av); b["claim_level"] = "bogus"
        bad_cases.append(("bad claim_level", b))
        b = dict(valid_av); b["chain_verdict"] = "bogus"
        bad_cases.append(("bad chain_verdict", b))
        b = dict(valid_av); b["cone"] = "not-an-array"
        bad_cases.append(("bad cone not array", b))

        rejected = 0
        for label, rec in bad_cases:
            try:
                proj.project_kappa(rec, av_path=md_path)
                raise AssertionError(f"Expected failure for: {label}")
            except proj.ProjectorError:
                rejected += 1

        # Signed .av projects fine; forbidden fields dropped
        signed_av = dict(valid_av)
        signed_av["signature_status"] = "signed"
        signed_av["signature"] = "somesig"
        proj_k = proj.project_kappa(signed_av, av_path=md_path)
        assert "signature" not in proj_k and "signature_status" not in proj_k

    print(f"PROJECT KAPPA PASS: 1 valid projection (stripped fields, recomputed claim_kappa, "
          f"content-bound source_hash, zero writeback, deterministic) + {rejected} fail-closed "
          f"rejections verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
