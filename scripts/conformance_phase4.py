#!/usr/bin/env python3
"""Phase 4 conformance: 5 NANDA endpoints, 4 identifier formats, 404/403, pagination."""
import json
import pathlib
import sys

SCRIPTS_DIR = pathlib.Path(__file__).resolve().parent
AV_DIR = SCRIPTS_DIR.parent
sys.path.insert(0, str(SCRIPTS_DIR))
from nanda_registry import NandaRegistry, RegistryError  # noqa: E402


def main() -> int:
    reg = NandaRegistry()
    agent_av = json.loads((AV_DIR / "contracts" / "agent.av").read_text(encoding="utf-8"))
    agent_doc = json.loads((AV_DIR / "contracts" / "agentfacts.json").read_text(encoding="utf-8"))
    reg.register_agent(agent_av, agent_doc)

    priv_av = dict(agent_av, agent_id="did:web:agentfacts.org:agents:av:private-agent", agent_name="private-agent", handle="@av:private/agent", agentfacts_hash="sha256:" + "d" * 64, private=True, status_list_index=1)
    priv_doc = dict(agent_doc, id=priv_av["agent_id"], agent_name="private-agent")
    reg.register_agent(priv_av, priv_doc)

    # 1. /nanda/index + pagination
    idx = reg.get_index(limit=10, offset=0)
    assert idx["total_count"] == 1 and len(idx["agents"]) == 1
    for bad_limit in (0, 501):
        try:
            reg.get_index(limit=bad_limit)
            raise AssertionError(f"limit={bad_limit} should fail")
        except RegistryError as e:
            assert e.status_code == 422

    # 2. /nanda/resolve across 4 identifier formats + 404 + 403
    for ident in (agent_av["agent_id"], agent_av["handle"], agent_av["agentfacts_hash"], agent_av["agent_name"]):
        res = reg.resolve(ident)
        assert res["id"] == agent_av["agent_id"]
    for bad, code in (("did:web:unknown", 404), (priv_av["agent_id"], 403)):
        try:
            reg.resolve(bad)
            raise AssertionError(f"expected {code} for {bad}")
        except RegistryError as e:
            assert e.status_code == code

    # 3. /nanda/deltas?since=
    d0 = reg.get_deltas(since=0)
    assert len(d0["entries"]) == 2
    d1 = reg.get_deltas(since=1)
    assert len(d1["entries"]) == 1 and d1["entries"][0]["seq"] == 2

    # 4. /nanda/tools
    assert "tools" in reg.get_tools()

    # 5. /.well-known/nanda.json
    wk = reg.well_known()
    assert wk["registry_id"] and wk["resolve_url"].endswith("/nanda/resolve")

    print("CONFORMANCE PHASE 4 PASS: 5/5 endpoints, 4/4 id formats, 404/403, pagination, deltas")
    return 0


if __name__ == "__main__":
    sys.exit(main())
