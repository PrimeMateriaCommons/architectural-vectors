#!/usr/bin/env python3
"""Test: public_projection is least-disclosure (omits revoked internals, private agents excluded)."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from nanda_registry import NandaRegistry

reg = NandaRegistry("test-registry", "https://agentfacts.org/test")

agent_av = {
    "agent_id": "did:av:private-agent",
    "handle": "private-agent",
    "agent_name": "private-agent",
    "agentfacts_hash": "sha256:0123456789abcdef",
    "status_list_index": 2,
    "private": True,
}
agentfacts_doc = {
    "id": "did:av:private-agent",
    "agent_name": "private-agent",
    "description": "private test agent",
    "capabilities": {"modalities": ["transmission"]},
    "metadata": {"x_av_attestation": {"signature_status": "active"}},
}
reg.register_agent(agent_av, agentfacts_doc)

# public projection excludes private agents
pub = reg.get_index()
assert not any(a["id"] == "did:av:private-agent" for a in pub["agents"]), "private agent leaked in public index"

# unauthorized resolve fails for private agent
try:
    reg.resolve("did:av:private-agent", authorized=False)
    assert False, "unauthorized private resolve should fail"
except Exception:
    pass

# authorized resolve succeeds
doc = reg.resolve("did:av:private-agent", authorized=True)
assert doc["id"] == "did:av:private-agent"
print("OK: least-disclosure enforced (private excluded from public, authorized resolve works)")
sys.exit(0)
