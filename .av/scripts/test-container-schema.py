import json
import os
import re
import sys

_SHA256_RE = re.compile(r"^sha256:[0-9a-f]{64}$")


def validate_container(doc, schema):
    for k in schema.get("forbidden_fields", []):
        if k in doc:
            raise ValueError(f"forbidden field present: {k}")

    for k in schema["required_fields"]:
        if k not in doc:
            raise ValueError(f"missing required field: {k}")

    fields = schema["fields"]

    if not isinstance(doc["container_hash"], str) or not _SHA256_RE.match(doc["container_hash"]):
        raise ValueError(f"invalid container_hash: {doc['container_hash']!r}")

    if doc["container_format"] not in fields["container_format"]["values"]:
        raise ValueError(f"unknown container_format: {doc['container_format']!r}")

    if not isinstance(doc["source_kappa"], str) or not _SHA256_RE.match(doc["source_kappa"]):
        raise ValueError(f"invalid source_kappa: {doc['source_kappa']!r}")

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

    if not isinstance(doc["binary_chunks"], list):
        raise ValueError("binary_chunks must be a list")

    bin_item_fields = fields["binary_chunks"]["items"]["fields"]
    for idx, entry in enumerate(doc["binary_chunks"]):
        if not isinstance(entry, dict):
            raise ValueError(f"binary_chunks[{idx}] must be an object")
        for req in fields["binary_chunks"]["items"]["required_fields"]:
            if req not in entry:
                raise ValueError(f"binary_chunks[{idx}] missing required field: {req}")
        if entry["chunk_type"] not in bin_item_fields["chunk_type"]["values"]:
            raise ValueError(f"binary_chunks[{idx}] invalid chunk_type: {entry['chunk_type']!r}")
        if not isinstance(entry["payload_hash"], str) or not _SHA256_RE.match(entry["payload_hash"]):
            raise ValueError(f"binary_chunks[{idx}] invalid payload_hash: {entry['payload_hash']!r}")
        if not isinstance(entry["payload_size"], int) or isinstance(entry["payload_size"], bool) or entry["payload_size"] < 0:
            raise ValueError(f"binary_chunks[{idx}] invalid payload_size: {entry['payload_size']!r}")
        if not isinstance(entry["chunk_index"], int) or isinstance(entry["chunk_index"], bool) or entry["chunk_index"] < 0:
            raise ValueError(f"binary_chunks[{idx}] invalid chunk_index: {entry['chunk_index']!r}")

    if "text_chunks" in doc and doc["text_chunks"] is not None:
        if not isinstance(doc["text_chunks"], list):
            raise ValueError("text_chunks must be a list")
        txt_item_fields = fields["text_chunks"]["items"]["fields"]
        for idx, entry in enumerate(doc["text_chunks"]):
            if not isinstance(entry, dict):
                raise ValueError(f"text_chunks[{idx}] must be an object")
            for req in fields["text_chunks"]["items"]["required_fields"]:
                if req not in entry:
                    raise ValueError(f"text_chunks[{idx}] missing required field: {req}")
            if entry["chunk_type"] not in txt_item_fields["chunk_type"]["values"]:
                raise ValueError(f"text_chunks[{idx}] invalid chunk_type: {entry['chunk_type']!r}")
            if not isinstance(entry["keyword"], str) or not entry["keyword"]:
                raise ValueError(f"text_chunks[{idx}] invalid keyword: {entry['keyword']!r}")
            if not isinstance(entry["text_hash"], str) or not _SHA256_RE.match(entry["text_hash"]):
                raise ValueError(f"text_chunks[{idx}] invalid text_hash: {entry['text_hash']!r}")


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    schema = json.load(open(os.path.join(here, "..", "contracts", "container.av")))

    base = {
        "schema": "prism/av-container/1",
        "contract_id": "ref-png-container",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "synthetic valid container fixture",
        "container_hash": "sha256:" + "a" * 64,
        "container_format": "png",
        "text_chunks": [
            {"chunk_type": "tEXt", "keyword": "Author", "text_hash": "sha256:" + "1" * 64}
        ],
        "binary_chunks": [
            {"chunk_type": "avEC", "payload_hash": "sha256:" + "2" * 64, "payload_size": 128, "chunk_index": 1}
        ],
        "source_kappa": "sha256:" + "b" * 64,
        "chain_verdict": "NOT_EVALUATED",
        "cone_state": "unattempted",
        "parameter": "workflow",
        "signature_status": "pending-release",
        "signature": None,
    }

    # 2 valid cases: one tEXt+avEC, one iTXt+pwSM
    v1 = dict(base)
    validate_container(v1, schema)

    v2 = dict(base)
    v2["text_chunks"] = [
        {"chunk_type": "iTXt", "keyword": "Description", "text_hash": "sha256:" + "3" * 64, "language_tag": "en"}
    ]
    v2["binary_chunks"] = [
        {"chunk_type": "pwSM", "payload_hash": "sha256:" + "4" * 64, "payload_size": 256, "chunk_index": 2}
    ]
    validate_container(v2, schema)

    bad_cases = []

    b1 = dict(base); del b1["container_hash"]
    bad_cases.append(("missing container_hash", b1))

    b2 = dict(base); b2["container_hash"] = "md5:" + "a" * 32
    bad_cases.append(("non-sha256 container_hash", b2))

    b3 = dict(base); b3["container_format"] = "jpeg"
    bad_cases.append(("unknown container_format", b3))

    b4 = dict(base); b4["binary_chunks"] = [{"chunk_type": "avEC", "payload_size": 128, "chunk_index": 1}]
    bad_cases.append(("binary_chunks missing payload_hash", b4))

    b5 = dict(base); b5["binary_chunks"] = [{"chunk_type": "avEC", "payload_hash": "sha256:" + "2" * 64, "chunk_index": 1}]
    bad_cases.append(("binary_chunks missing payload_size", b5))

    b6 = dict(base); b6["binary_chunks"] = [{"chunk_type": "aVEC", "payload_hash": "sha256:" + "2" * 64, "payload_size": 128, "chunk_index": 1}]
    bad_cases.append(("chunk_type outside avEC/pwSM", b6))

    b7 = dict(base); b7["text_chunks"] = [{"chunk_type": "tEXt", "text_hash": "sha256:" + "1" * 64}]
    bad_cases.append(("text_chunks missing keyword", b7))

    b8 = dict(base); b8["cone_state"] = "unknown_state"
    bad_cases.append(("unknown cone_state", b8))

    b9 = dict(base); del b9["source_kappa"]
    bad_cases.append(("missing source_kappa", b9))

    for label, rec in bad_cases:
        try:
            validate_container(rec, schema)
            raise AssertionError(f"Expected failure for: {label}")
        except ValueError:
            pass

    print(f"CONTAINER SCHEMA PASS: 2 valid + {len(bad_cases)} fail-closed rejections verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
