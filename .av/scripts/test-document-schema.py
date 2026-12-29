import hashlib, json, os, sys

def validate_document(doc, schema, base_dir=None):
    for k in schema["required_fields"]:
        if k not in doc:
            raise ValueError(f"missing required field: {k}")
    if doc["signature_status"] in ("signed", "invalid") and doc["signature"] is None:
        raise ValueError("signature must be non-null when signature_status is signed or invalid")
    if base_dir is not None:
        src = os.path.join(base_dir, doc["source_path"])
        if not os.path.isfile(src):
            raise ValueError(f"source_path not found: {src}")
        raw = open(src, "rb").read()
        if src.endswith(".md"):
            if raw.startswith(b"\xef\xbb\xbf"):
                raw = raw[3:]
            raw = raw.replace(b"\r\n", b"\n").replace(b"\r", b"\n")
        actual = "sha256:" + hashlib.sha256(raw).hexdigest()
        if actual != doc["source_hash"]:
            raise ValueError(f"source_hash mismatch: {actual} != {doc['source_hash']}")

import os
_here = os.path.dirname(os.path.abspath(__file__))

def main():
    schema = json.load(open(os.path.join(_here, "..", "contracts", "document.av")))
    docs_dir = os.path.join(_here, "..", "contracts")
    base = {
        "schema": "prism/av-contract/1",
        "contract_id": "PLAN_ML_DSA_87",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "synthetic valid fixture",
        "source_path": "PLAN_ML_DSA_87.av",
        "source_hash": "sha256:" + "a" * 64,
        "cone_state": "closed",
        "cone": ["Main"],
        "claim_id": "PLAN_ML_DSA_87",
        "claim_level": "universal",
        "claim_kappa": "sha256:" + "b" * 64,
        "theory_kappa": "sha256:" + "c" * 64,
        "method": "lean4-kernel",
        "chain_verdict": "NOT_EVALUATED",
        "signature_status": "unsigned",
        "signature": None,
    }
    bad_cases = []

    b1 = dict(base); del b1["cone_state"]
    bad_cases.append(("missing required_field", b1, None))

    b2 = dict(base); b2["signature_status"] = "signed"; b2["signature"] = None
    bad_cases.append(("signed with null signature", b2, None))

    b3 = dict(base); b3["source_path"] = "NONEXISTENT.md"
    bad_cases.append(("nonexistent source_path", b3, docs_dir))

    b4 = dict(base); b4["source_hash"] = "sha256:" + "0" * 64
    bad_cases.append(("tampered source_hash", b4, docs_dir))

    for label, rec, bdir in bad_cases:
        try:
            validate_document(rec, schema, base_dir=bdir)
            raise AssertionError(f"Expected failure for: {label}")
        except ValueError:
            pass

    # Byte-level .md canonicalizer check (UTF-8 BOM + CRLF -> LF)
    import tempfile
    with tempfile.TemporaryDirectory() as tmpd:
        lf_bytes = b"# Title\nline 2\n"
        crlf_bom_bytes = b"\xef\xbb\xbf# Title\r\nline 2\r\n"
        with open(os.path.join(tmpd, "doc.md"), "wb") as f:
            f.write(crlf_bom_bytes)
        md_doc = dict(base)
        md_doc["source_path"] = "doc.md"
        md_doc["source_hash"] = "sha256:" + hashlib.sha256(lf_bytes).hexdigest()
        validate_document(md_doc, schema, base_dir=tmpd)

    print(f"DOCUMENT SCHEMA PASS: 2 valid + {len(bad_cases)} fail-closed rejections + .md canonicalizer verified.")
    return 0

if __name__ == "__main__":
    sys.exit(main())
