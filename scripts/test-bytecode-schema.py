import json
import os
import re
import sys

_SHA256_RE = re.compile(r"^sha256:[0-9a-f]{64}$")
_SEM_KAPPA_RE = re.compile(r"^(blake3|sha256):[0-9a-f]{64}$")


def validate_bytecode(doc, schema):
    for k in schema.get("forbidden_fields", []):
        if k in doc:
            raise ValueError(f"forbidden field present: {k}")

    for k in schema["required_fields"]:
        if k not in doc:
            raise ValueError(f"missing required field: {k}")

    fields = schema["fields"]

    if doc["bytecode_hash"] is not None:
        if not isinstance(doc["bytecode_hash"], str) or not _SHA256_RE.match(doc["bytecode_hash"]):
            raise ValueError(f"invalid bytecode_hash: {doc['bytecode_hash']!r}")

    if not isinstance(doc["source_kappa"], str) or not _SHA256_RE.match(doc["source_kappa"]):
        raise ValueError(f"invalid source_kappa: {doc['source_kappa']!r}")

    if not isinstance(doc["compiler_id"], str) or not doc["compiler_id"]:
        raise ValueError(f"invalid compiler_id: {doc['compiler_id']!r}")

    if doc["compiler_semantics_kappa"] is not None:
        if not isinstance(doc["compiler_semantics_kappa"], str) or not _SEM_KAPPA_RE.match(doc["compiler_semantics_kappa"]):
            raise ValueError(f"invalid compiler_semantics_kappa: {doc['compiler_semantics_kappa']!r}")

    if doc["target"] not in fields["target"]["enum"]:
        raise ValueError(f"unknown target: {doc['target']!r}")

    if not isinstance(doc["method"], str) or not doc["method"]:
        raise ValueError(f"invalid method: {doc['method']!r}")

    if doc["chain_verdict"] not in fields["chain_verdict"]["values"]:
        raise ValueError(f"invalid chain_verdict: {doc['chain_verdict']!r}")

    if doc["cone_state"] not in fields["cone_state"]["values"]:
        raise ValueError(f"unknown cone_state: {doc['cone_state']!r}")

    if doc["cone_state"] in ("open_under_budget", "invalid_object", "unattempted", "unreachable"):
        if doc.get("parameter") not in fields["parameter"]["values"]:
            raise ValueError(f"cone_state={doc['cone_state']} requires valid parameter")

    if doc["signature_status"] not in fields["signature_status"]["values"]:
        raise ValueError(f"invalid signature_status: {doc['signature_status']!r}")

    if doc["signature_status"] in ("signed", "invalid") and doc["signature"] is None:
        raise ValueError("signature must be non-null when signature_status is signed or invalid")

    if doc["cone_state"] == "closed":
        if doc["bytecode_hash"] is None or doc["target"] is None:
            raise ValueError("cone_state=closed requires non-null bytecode_hash and target")


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    schema = json.load(open(os.path.join(here, "..", "contracts", "bytecode.av")))

    base = {
        "schema": "prism/av-bytecode/1",
        "contract_id": "ref-png-bytecode",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "synthetic valid bytecode fixture",
        "bytecode_hash": "sha256:" + "a" * 64,
        "source_kappa": "sha256:" + "b" * 64,
        "compiler_id": "rustc-1.82.0",
        "compiler_semantics_kappa": "blake3:" + "c" * 64,
        "target": "wasm32-wasi",
        "method": "rustc",
        "chain_verdict": "NOT_EVALUATED",
        "cone_state": "unattempted",
        "parameter": "workflow",
        "signature_status": "pending-release",
        "signature": None,
    }

    # 2 valid cases: wasm32-wasi and core-wasm@1
    v1 = dict(base)
    validate_bytecode(v1, schema)

    v2 = dict(base)
    v2["target"] = "core-wasm@1"
    v2["method"] = "bytecode"
    v2["compiler_semantics_kappa"] = "sha256:" + "d" * 64
    validate_bytecode(v2, schema)

    # v3: declared reference, no compiler -> null semantics is valid
    v3 = dict(base)
    v3["method"] = "schema-validation"
    v3["compiler_semantics_kappa"] = None
    validate_bytecode(v3, schema)

    bad_cases = []

    b1 = dict(base); del b1["bytecode_hash"]
    bad_cases.append(("missing bytecode_hash", b1))

    b2 = dict(base); b2["bytecode_hash"] = "blake3:" + "a" * 64
    bad_cases.append(("non-sha256 bytecode_hash", b2))

    b3 = dict(base); b3["target"] = "x86_64-unknown"
    bad_cases.append(("unknown target", b3))

    b4 = dict(base); del b4["compiler_id"]
    bad_cases.append(("missing compiler_id", b4))

    b5 = dict(base); del b5["source_kappa"]
    bad_cases.append(("missing source_kappa", b5))

    b6 = dict(base); b6["chain_verdict"] = "PASSED"
    bad_cases.append(("chain_verdict outside enum", b6))

    b7 = dict(base); b7["signature_status"] = "signed"; b7["signature"] = None
    bad_cases.append(("signed with null signature", b7))

    b8 = dict(base); b8["cone_state"] = "closed"; b8["target"] = None
    bad_cases.append(("cone_state closed with null target", b8))

    for label, rec in bad_cases:
        try:
            validate_bytecode(rec, schema)
            raise AssertionError(f"Expected failure for: {label}")
        except ValueError:
            pass

    print(f"BYTECODE SCHEMA PASS: 3 synthetic valid (incl. null compiler_semantics_kappa) + {len(bad_cases)} fail-closed rejections verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
