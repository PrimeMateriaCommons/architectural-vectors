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
        actual = "sha256:" + hashlib.sha256(open(src, "rb").read()).hexdigest()
        if actual != doc["source_hash"]:
            raise ValueError(f"source_hash mismatch: {actual} != {doc['source_hash']}")

def main():
    schema = json.load(open("/run/media/multiplic/AGI/archi-vectors/crates/.av/contracts/document.av"))
    docs_dir = "/run/media/multiplic/AGI/archi-vectors/crates/prismpm/docs"
    for fname in ("PLAN_ML_DSA_87.av", "PK-ADR-0002-ml-dsa-87-holo-and-av-signing.av"):
        doc = json.load(open(os.path.join(docs_dir, fname)))
        validate_document(doc, schema, base_dir=docs_dir)

    base = json.load(open(os.path.join(docs_dir, "PLAN_ML_DSA_87.av")))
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

    print(f"DOCUMENT SCHEMA PASS: 2 valid + {len(bad_cases)} fail-closed rejections verified.")
    return 0

if __name__ == "__main__":
    sys.exit(main())
