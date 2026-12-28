#!/usr/bin/env python3
"""Test: validate AgentFacts .av documents against schemas/agentfacts-av.schema.json."""
import json, pathlib, sys

try:
    import jsonschema
except ImportError:
    print("SKIP: jsonschema not installed (install with pip install jsonschema)")
    sys.exit(0)

SCHEMA = pathlib.Path(__file__).resolve().parent.parent / "schemas" / "agentfacts-av.schema.json"
schema = json.loads(SCHEMA.read_text(encoding="utf-8"))

doc = {
    "id": "sha256:test-agent-1",
    "agent_name": "test-agent",
    "description": "schema validation test agent",
    "kind": "agentfacts",
    "capabilities": {"modalities": ["transmission"]},
    "metadata": {"x_av_attestation": {"signature_status": "active"}},
}

jsonschema.validate(doc, schema)
print("OK: AgentFacts schema validates against agentfacts-av.schema.json")
sys.exit(0)
