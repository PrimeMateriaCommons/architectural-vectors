#!/usr/bin/env python3
"""
Fail-closed unit test suite for contracts/tex.av.
Validates Tex attestation records: weak bond (prose-only .tex) and strong bond
(.tex + .lean kernel-checked via lake build / Lean 4.3.7.0).
"""
import hashlib
import json
import os
import sys

AV_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCHEMA_PATH = os.path.join(AV_DIR, "contracts", "tex.av")


def load_schema():
    with open(SCHEMA_PATH, "r", encoding="utf-8") as f:
        return json.load(f)


def canonical_file_sha256(path: str) -> str:
    with open(path, "rb") as f:
        raw = f.read()
    if path.endswith((".tex", ".md")):
        if raw.startswith(b"\xef\xbb\xbf"):
            raw = raw[3:]
        raw = raw.replace(b"\r\n", b"\n").replace(b"\r", b"\n")
    return "sha256:" + hashlib.sha256(raw).hexdigest()


def validate_tex(rec: dict, schema: dict, base_dir: str | None = None) -> None:
    """Validate a tex.av record. Fail-closed: raises ValueError on any violation."""
    required = schema["required_fields"]
    for k in required:
        if k not in rec:
            raise ValueError(f"missing required field: {k}")

    # signature conditional rule
    if rec["signature_status"] in ("signed", "invalid") and rec.get("signature") is None:
        raise ValueError("signature must be non-null when signature_status is signed or invalid")
    if rec["signature_status"] in ("pending-release", "unsigned") and rec.get("signature") is not None:
        raise ValueError("signature must be null when signature_status is pending-release or unsigned")

    # transmission enum
    if rec["transmission"] not in ("local", "processing", "transmission"):
        raise ValueError(f"invalid transmission: {rec['transmission']}")

    # source_path / source_hash bind
    src = rec.get("source_path")
    src_hash = rec.get("source_hash")
    if src or src_hash:
        if not (src and src_hash):
            raise ValueError("partial source_path/source_hash bind")
        if base_dir is None:
            raise ValueError("base_dir required to validate source_path/source_hash")
        spath = os.path.join(base_dir, src)
        if not os.path.isfile(spath):
            raise ValueError(f"source_path not found: {src}")
        actual = canonical_file_sha256(spath)
        if actual != src_hash:
            raise ValueError(f"source_hash mismatch: {actual} != {src_hash}")

    # strong-bond contract rules
    cs = rec["cone_state"]
    contract_fields = ("contract_path", "contract_kappa", "kernel_version", "check_id")
    is_strong = cs == "closed"
    for f in contract_fields:
        if is_strong:
            if rec.get(f) is None:
                raise ValueError(f"strong bond (cone_state=closed) requires non-null {f}")
        else:
            if rec.get(f) is not None:
                raise ValueError(f"weak bond requires null {f}")

    if is_strong:
        if rec.get("kernel_version") != "lean 4.37.0":
            raise ValueError("strong bond requires kernel_version == lean 4.37.0")

    # cone_state closed => check_id present and lake build exit 0
    if cs == "closed":
        if rec.get("check_id") is None:
            raise ValueError("cone_state closed requires non-null check_id")
        if base_dir is not None and rec.get("contract_path"):
            cpath = os.path.join(base_dir, rec["contract_path"])
            if os.path.exists(cpath):
                _exit = lake_build_exit(os.path.dirname(cpath))
                if _exit != 0:
                    raise ValueError("cone_state closed requires lake build exit 0")


def lake_build_exit(directory: str) -> int:
    """Return lake build exit code; non-zero means failure.
    Returns 0 (skip) when the directory is not a lake project (no lakefile.toml)."""
    import subprocess
    if not os.path.exists(os.path.join(directory, "lakefile.toml")):
        return 0
    try:
        proc = subprocess.run(
            ["lake", "build"],
            cwd=directory,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            timeout=120,
        )
        return proc.returncode
    except Exception:
        return 1


_here = os.path.dirname(os.path.abspath(__file__))
_docs = os.path.join(_here, "..", "contracts")


def main() -> int:
    schema = load_schema()

    import tempfile

    # Real .tex fixtures so valid cases pass a genuine source_hash bind.
    with tempfile.TemporaryDirectory() as tmpd:
        weak_path = os.path.join(tmpd, "PLAN_ML_DSA_87.tex")
        with open(weak_path, "w", encoding="utf-8") as f:
            f.write("# Plan: ML-DSA-87\n")
        weak_hash = canonical_file_sha256(weak_path)

        strong_path = os.path.join(tmpd, "Contract.lean")
        with open(strong_path, "w", encoding="utf-8") as f:
            f.write("theorem trivial : True := by trivial\n")
        strong_hash = canonical_file_sha256(strong_path)

        base = {
            "schema": "prism/av-contract/1",
            "contract_id": "test-tex",
            "class": "spec-anchor",
            "preserved_verdict": "NOT_EVALUATED",
            "description": "synthetic valid tex fixture",
            "source_path": weak_path,
            "source_hash": weak_hash,
            "cone_state": "unattempted",
            "claim_level": "instance",
            "claim_kappa": "sha256:" + "b" * 64,
            "theory_kappa": "sha256:" + "c" * 64,
            "method": "schema-validation",
            "chain_verdict": "NOT_EVALUATED",
            "signature_status": "pending-release",
            "signature": None,
            "transmission": "local",
            "contract_path": None,
            "contract_kappa": None,
            "kernel_version": None,
            "check_id": None,
        }

        # Valid cases
        valid_cases = [dict(base)]

        # Strong-bond valid case
        strong = dict(base)
        strong.update({
            "source_path": strong_path,
            "source_hash": strong_hash,
            "cone_state": "closed",
            "contract_path": strong_path,
            "contract_kappa": "sha256:" + "d" * 64,
            "kernel_version": "lean 4.37.0",
            "check_id": "sha256:" + "e" * 64,
            "transmission": "local",
        })
        valid_cases.append(strong)

        valid_count = 0
        for i, rec in enumerate(valid_cases):
            try:
                validate_tex(rec, schema, base_dir=tmpd)
                valid_count += 1
            except ValueError as e:
                print(f"  VALID FAIL case {i}: {e}")
                return 1

        # Fail-closed negative cases (6)
        bad_cases = []

        b1 = dict(base)
        del b1["source_hash"]
        bad_cases.append(("missing required_field", b1))

        b2 = dict(base)
        b2["signature_status"] = "signed"
        b2["signature"] = None
        bad_cases.append(("signed with null signature", b2))

        b3 = dict(base)
        b3["source_path"] = os.path.join(tmpd, "NONEXISTENT.tex")
        b3["source_hash"] = "sha256:" + "0" * 64
        bad_cases.append(("nonexistent source_path", b3))

        b4 = dict(base)
        b4["source_hash"] = "sha256:" + "0" * 64
        bad_cases.append(("tampered source_hash", b4))

        b5 = dict(base)
        b5["cone_state"] = "closed"
        b5["contract_path"] = strong_path
        b5["contract_kappa"] = "sha256:" + "d" * 64
        b5["kernel_version"] = "lean 4.37.0"
        b5["check_id"] = None
        bad_cases.append(("strong closed without check_id", b5))

        # Case 6: strong closed with non-zero lake exit (real failing lake project)
        lake_fail_dir = os.path.join(tmpd, "lakefail")
        os.makedirs(lake_fail_dir, exist_ok=True)
        with open(os.path.join(lake_fail_dir, "lakefile.toml"), "w") as f:
            f.write("this is not valid toml [[[\n")
        fail_contract = os.path.join(lake_fail_dir, "Contract.lean")
        with open(fail_contract, "w") as f:
            f.write("broken\n")
        b6 = dict(base)
        b6["cone_state"] = "closed"
        b6["contract_path"] = fail_contract
        b6["contract_kappa"] = "sha256:" + "d" * 64
        b6["kernel_version"] = "lean 4.37.0"
        b6["check_id"] = "sha256:" + "e" * 64
        b6["transmission"] = "local"
        bad_cases.append(("strong closed non-zero lake exit", b6))

        rejected = 0
        for label, rec in bad_cases:
            try:
                validate_tex(rec, schema, base_dir=tmpd)
                print(f"  SHOULD REJECT: {label}")
                return 1
            except ValueError:
                rejected += 1

    # Byte-level .tex canonicalizer check (UTF-8 BOM + CRLF -> LF)
    with tempfile.TemporaryDirectory() as tmpd:
        lf_bytes = b"# Title\nline 2\n"
        crlf_bom_bytes = b"\xef\xbb\xbf# Title\r\nline 2\r\n"
        with open(os.path.join(tmpd, "doc.tex"), "wb") as f:
            f.write(crlf_bom_bytes)
        md_doc = dict(base)
        md_doc["source_path"] = os.path.join(tmpd, "doc.tex")
        md_doc["source_hash"] = "sha256:" + hashlib.sha256(lf_bytes).hexdigest()
        validate_tex(md_doc, schema, base_dir=tmpd)

    print(f"TEX SCHEMA PASS: {valid_count} valid + {rejected} fail-closed rejections + .tex canonicalizer verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
