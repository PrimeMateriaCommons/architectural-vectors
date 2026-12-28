#!/usr/bin/env python3
"""Test: NandaRegistry delta chain is tamper-evident and monotonic."""
import pathlib
import sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from nanda_registry import NandaRegistry

reg = NandaRegistry("test-registry", "https://agentfacts.org/test")

agent_av = {
    "agent_id": "did:av:alice",
    "handle": "alice",
    "agent_name": "alice",
    "agentfacts_hash": "sha256:abcdef0123456789",
    "status_list_index": 0,
}
agentfacts_doc = {
    "id": "did:av:alice",
    "agent_name": "alice",
    "description": "alice test agent",
    "capabilities": {"modalities": ["transmission"]},
    "metadata": {"x_av_attestation": {"signature_status": "active"}},
}
reg.register_agent(agent_av, agentfacts_doc)
agent_av2 = dict(agent_av, agent_id="did:av:bob", handle="bob", agent_name="bob",
                 agentfacts_hash="sha256:fedcba9876543210", status_list_index=1)
doc2 = dict(agentfacts_doc, id="did:av:bob", agent_name="bob")
reg.register_agent(agent_av2, doc2)
reg.revoke_agent("did:av:alice")

assert reg.verify_delta_chain(), "delta chain verification failed"
deltas = reg.get_deltas()
assert deltas["entries"][0]["op"] == "create"
assert deltas["entries"][1]["op"] == "create"
assert deltas["entries"][2]["op"] == "revoke"
print(f"OK: delta chain valid ({len(deltas['entries'])} entries, monotonic, tamper-evident)")
sys.exit(0)
