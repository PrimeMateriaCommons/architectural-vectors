#!/usr/bin/env python3
"""project_kappa(av) projector — av/kappa/1.

Projects a .av attestation record into its .kappa content-addressed claim
projection: a pure function of the .av, carrying only the fields that bind
the claim to its theory and source (sha256:<64-hex> κ labels).

Zero writeback: the projector never touches the input .av. The link from
.av to κ is claim_kappa/theory_kappa (sub-part digests); the link from an
anchor to the κ is source_kappa = kappa_digest(kappa_obj). No field of .av
stores the κ-file digest — that would be a cycle.

Dropped (never copied): signature, signature_status, signed, transmission,
holo_hash — the 5 κ-forbidden fields. Any other unknown field → fail-closed
UNKNOWN_AV_FIELD (the drop list is explicit, not a whitelist).

Hash semantics:
  - claim_kappa = sha256(JCS(claim)) — recomputed and compared (catches a
    claim edit without a κ change).
  - theory_kappa = sha256(JCS({"axioms": [], "kernel": null})) when
    method == "document" (recomputed); otherwise declared, format-checked only
    (named residual: theory_kappa declared for non-document methods).
  - source_hash must equal sha256(md_canonicalize(bytes at source_path))
    — content-bound to the source file (shared md_canon.py).

usage: project_kappa.py --av <path> [--out <path>] [--check]
  --check: project and compare to existing .kappa (exit 0 if identical, 1 if
           drift).
Exit codes: 0 ok, 1 refusal, 2 usage.
"""
import hashlib
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import md_canon  # noqa: E402  — shared canonicalizer

KEPT_FIELDS = (
    "claim",
    "claim_level",
    "cone_state",
    "cone",
    "method",
    "chain_verdict",
    "source_path",
    "source_hash",
    "claim_kappa",
    "theory_kappa",
)

FORBIDDEN_FIELDS = ("signature", "signature_status", "signed", "transmission", "holo_hash")

HASH_RE = re.compile(r"^sha256:[0-9a-f]{64}$")

THEORY_OBJECT = {"axioms": [], "kernel": None}

CONE_STATES = ("closed", "closed_negation", "open_under_budget",
               "invalid_object", "unattempted", "unreachable")
CLAIM_LEVELS = ("universal", "instance")
CHAIN_VERDICTS = ("NOT_EVALUATED", "EVALUATED", "PROOF_DEFERRED")


def canonical_json_bytes(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def kappa_digest(obj):
    """sha256(RFC 8785 JCS(obj bytes)) — the .kappa content-addressed digest."""
    return "sha256:" + hashlib.sha256(canonical_json_bytes(obj)).hexdigest()


class ProjectorError(ValueError):
    pass


def project_kappa(av_doc, av_path=None):
    """Pure projection: dict -> dict (the κ object), never touches .av."""
    # Unknown field refusal — the drop list is explicit, not a whitelist.
    for k in av_doc:
        if k not in KEPT_FIELDS and k not in ("spec",) and k not in FORBIDDEN_FIELDS:
            raise ProjectorError(f"UNKNOWN_AV_FIELD: {k}")

    out = {"spec": "av/kappa/1"}
    for f in KEPT_FIELDS:
        if f not in av_doc:
            raise ProjectorError(f"MISSING_FIELD: {f}")
        out[f] = av_doc[f]

    # Hash format checks (lowercase hex, sha256 prefix).
    for h in ("claim_kappa", "theory_kappa", "source_hash"):
        v = out[h]
        if not isinstance(v, str) or not HASH_RE.match(v):
            raise ProjectorError(f"BAD_HASH_FORMAT: {h}={v!r}")

    # Recompute claim_kappa and compare — catches a claim edit without a κ change.
    expected_claim_kappa = "sha256:" + hashlib.sha256(canonical_json_bytes(out["claim"])).hexdigest()
    if out["claim_kappa"] != expected_claim_kappa:
        raise ProjectorError(f"CLAIM_KAPPA_MISMATCH: {out['claim_kappa']} != {expected_claim_kappa}")

    # theory_kappa: recompute only for method == "document"; else declared.
    if out["method"] == "document":
        expected_theory_kappa = kappa_digest(THEORY_OBJECT)
        if out["theory_kappa"] != expected_theory_kappa:
            raise ProjectorError(f"THEORY_KAPPA_MISMATCH: {out['theory_kappa']} != {expected_theory_kappa}")

    # Enum checks.
    if out["cone_state"] not in CONE_STATES:
        raise ProjectorError(f"BAD_CONE_STATE: {out['cone_state']!r}")
    if out["claim_level"] not in CLAIM_LEVELS:
        raise ProjectorError(f"BAD_CLAIM_LEVEL: {out['claim_level']!r}")
    if out["chain_verdict"] not in CHAIN_VERDICTS:
        raise ProjectorError(f"BAD_CHAIN_VERDICT: {out['chain_verdict']!r}")
    if not isinstance(out["cone"], list) or not all(isinstance(c, str) for c in out["cone"]):
        raise ProjectorError("BAD_CONE: cone must be an array of strings")

    # Content-bind source_hash to the source file bytes.
    src_path = os.path.join(os.path.dirname(av_path), out["source_path"]) if av_path else out["source_path"]
    if not os.path.isfile(src_path):
        raise ProjectorError(f"SOURCE_NOT_FOUND: {out['source_path']}")
    with open(src_path, "rb") as f:
        src_raw = f.read()
    expected_source_hash = md_canon.md_sha256(src_raw)
    if out["source_hash"] != expected_source_hash:
        raise ProjectorError(f"SOURCE_HASH_MISMATCH: {out['source_hash']} != {expected_source_hash}")

    return out


def main():
    # Parse CLI: --av <path> [--out <path>] [--check]
    args = sys.argv[1:]
    av_path = None
    out_path = None
    check = False
    i = 0
    while i < len(args):
        a = args[i]
        if a == "--av" and i + 1 < len(args):
            av_path = args[i + 1]; i += 2
        elif a == "--out" and i + 1 < len(args):
            out_path = args[i + 1]; i += 2
        elif a == "--check":
            check = True; i += 1
        else:
            print("usage: project_kappa.py --av <path> [--out <path>] [--check]", file=sys.stderr)
            return 2

    if av_path is None:
        print("usage: project_kappa.py --av <path> [--out <path>] [--check]", file=sys.stderr)
        return 2

    with open(av_path, "r", encoding="utf-8") as f:
        av_doc = json.load(f)

    try:
        kappa_obj = project_kappa(av_doc, av_path=av_path)
    except ProjectorError as e:
        print(f"REFUSED: {e}", file=sys.stderr)
        return 1
    except FileNotFoundError as e:
        print(f"REFUSED: SOURCE_NOT_FOUND: {e}", file=sys.stderr)
        return 1

    kappa_bytes = canonical_json_bytes(kappa_obj)
    digest = "sha256:" + hashlib.sha256(kappa_bytes).hexdigest()

    if check and out_path is not None:
        try:
            with open(out_path, "rb") as f:
                existing = f.read()
        except FileNotFoundError:
            existing = None
        if existing == kappa_bytes:
            print(f"PROJECT KAPPA CHECK: {out_path} unchanged ({digest})")
            return 0
        print(f"PROJECT KAPPA CHECK: {out_path} drift — existing does not match projection ({digest})", file=sys.stderr)
        return 1

    if out_path is not None:
        with open(out_path, "wb") as f:
            f.write(kappa_bytes + b"\n")
        print(f"projected {out_path} ({digest})")
    else:
        print(f"kappa {digest}: {canonical_json_bytes(kappa_obj).decode('utf-8')}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
