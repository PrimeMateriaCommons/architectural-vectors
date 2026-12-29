#!/usr/bin/env python3
"""Deterministic outbound emitter: agent.av -> agentfacts.json (JCS + sha256)."""
import hashlib
import json
import pathlib
import sys

AV_DIR = pathlib.Path(__file__).resolve().parent.parent
AGENT_AV_PATH = AV_DIR / "contracts" / "agent.av"
SCHEMA_PATH = AV_DIR / "contracts" / "agentfacts_schema.json"
OUT_PATH = AV_DIR / "contracts" / "agentfacts.json"


def jcs_bytes(obj: object) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def sha256_prefixed(data: bytes) -> str:
    return "sha256:" + hashlib.sha256(data).hexdigest()


def build_agentfacts(agent_av: dict, anchor_path: str, anchor_bytes: bytes) -> dict:
    anchor_core = {k: v for k, v in agent_av.items() if k != "agentfacts_hash"}
    return {
        "@context": "https://nanda.dev/ns/agent-facts/v1",
        "id": agent_av["agent_id"],
        "agent_name": agent_av["agent_name"],
        "label": agent_av["label"],
        "description": agent_av["description"],
        "version": agent_av["version"],
        "provider": agent_av["provider"],
        "endpoints": agent_av["endpoints"],
        "capabilities": agent_av["capabilities"],
        "skills": agent_av["skills"],
        "metadata": {
            "x_av_attestation": {
                "kappa": agent_av["source_kappa"],
                "anchor_path": anchor_path,
                "anchor_hash": sha256_prefixed(jcs_bytes(anchor_core)),
                "chain_verdict": agent_av["chain_verdict"],
                "cone_state": agent_av["cone_state"],
                "signature_alg": agent_av["signature_alg"],
                "signature_status": agent_av["signature_status"],
                "status_list_index": agent_av["status_list_index"],
                "issued_at": agent_av["issued_at"],
                "expires_at": agent_av["expires_at"],
            }
        },
    }


def validate_against_schema(doc: dict, schema: dict) -> None:
    try:
        import jsonschema
        jsonschema.validate(instance=doc, schema=schema)
    except ImportError:
        # Strict fallback if jsonschema is not installed
        for req in schema["required"]:
            if req not in doc:
                raise ValueError(f"missing required field: {req}")
        allowed = set(schema["properties"].keys())
        extra = set(doc.keys()) - allowed
        if extra:
            raise ValueError(f"unknown top-level fields: {sorted(extra)}")


def main() -> int:
    anchor_bytes = AGENT_AV_PATH.read_bytes()
    agent_av = json.loads(anchor_bytes)
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
    doc = build_agentfacts(agent_av, "01_apps/.av/contracts/agent.av", anchor_bytes)
    validate_against_schema(doc, schema)
    canonical = jcs_bytes(doc)
    digest = sha256_prefixed(canonical)
    if "--write" in sys.argv:
        OUT_PATH.write_bytes(canonical + b"\n")
        print(f"WROTE {OUT_PATH} ({digest})")
        return 0
    if agent_av.get("agentfacts_hash") != digest:
        print(f"HASH MISMATCH: agent.av={agent_av.get('agentfacts_hash')} != emitted={digest}", file=sys.stderr)
        return 1
    print(f"EMIT AGENTFACTS PASS: {digest}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
