#!/usr/bin/env python3
"""Phase 6: Least-disclosure discovery & public/private projections."""
import json
import pathlib
import sys

SCRIPTS_DIR = pathlib.Path(__file__).resolve().parent
AV_DIR = SCRIPTS_DIR.parent
sys.path.insert(0, str(SCRIPTS_DIR))
from nanda_registry import NandaRegistry  # noqa: E402


def main() -> int:
    reg = NandaRegistry()
    agent_av = json.loads((AV_DIR / "contracts" / "agent.av").read_text(encoding="utf-8"))
    agent_doc = json.loads((AV_DIR / "contracts" / "agentfacts.json").read_text(encoding="utf-8"))
    reg.register_agent(agent_av, agent_doc)

    # Capability query must not leak endpoints or provider
    q = reg.query_capability("text")
    serialized = json.dumps(q)
    for forbidden in ('"endpoints"', '"provider"'):
        assert forbidden not in serialized, f"leaked {forbidden} in public query"

    # Authorized resolve returns full doc; unauthorized returns public view with same id
    full = reg.resolve(agent_av["agent_id"], authorized=True)
    pub = reg.resolve(agent_av["agent_id"], authorized=False)
    assert full["id"] == pub["id"] and "endpoints" in full and "endpoints" not in pub

    # Revocation visible in public view without disclosing private fields
    reg.revoke_agent(agent_av["agent_id"])
    pub_rev = reg.resolve(agent_av["agent_id"], authorized=False)
    assert pub_rev["x_av_attestation"]["revoked"] is True
    assert "endpoints" not in pub_rev and "provider" not in pub_rev

    print("LEAST DISCLOSURE PASS: public/private split + no forbidden keys + public revocation")
    return 0


if __name__ == "__main__":
    sys.exit(main())
