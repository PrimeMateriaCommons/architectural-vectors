#!/usr/bin/env python3
"""Emit an AgentFacts .av document into kappa/ from a JSON agent description."""
import json, pathlib, hashlib, sys

def jcs(o): return json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
def sha(b): return "sha256:" + hashlib.sha256(b).hexdigest()

KAPPA = pathlib.Path(__file__).resolve().parent.parent / "kappa"
KAPPA.mkdir(exist_ok=True)

agent_id = sys.argv[1] if len(sys.argv) > 1 else "test-agent"
doc = {
    "id": agent_id,
    "agent_name": agent_id,
    "description": f"AgentFacts document for {agent_id}",
    "capabilities": {"modalities": ["transmission"]},
    "metadata": {"x_av_attestation": {"signature_status": "active"}},
}
raw = jcs(doc)
out = KAPPA / f"{agent_id}.av"
out.write_text(raw.decode("utf-8"), encoding="utf-8")
print(json.dumps({"agent_id": agent_id, "agentfacts_hash": sha(raw), "path": str(out)}, indent=2))
sys.exit(0)
