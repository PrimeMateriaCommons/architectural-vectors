#!/usr/bin/env python3
"""Phase 7: Cross-protocol bridge (/nanda/tools, A2A card) + av-mcp boundary gate."""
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

    # Real .kappa tool registers; missing .kappa is excluded
    assert reg.register_tool("project-kappa", agent_av["source_kappa"], "transmission") is True
    assert reg.register_tool("missing-anchor-tool", "sha256:" + "0" * 64, "transmission") is False
    tools = reg.get_tools()["tools"]
    assert len(tools) == 1 and tools[0]["x_av_attestation"]["kappa"] == agent_av["source_kappa"]

    # av-mcp boundary gate: local label refused with TRANSMISSION_NOT_AUTHORIZED
    try:
        reg.register_tool("local-only-tool", agent_av["source_kappa"], "local")
        raise AssertionError("local label should be refused")
    except RegistryError as e:
        assert e.status_code == 403 and "TRANSMISSION_NOT_AUTHORIZED" in e.detail

    # A2A Agent Card export
    card = reg.export_a2a_card(agent_av["agent_id"])
    assert card["skills"] == agent_doc["skills"]
    assert card["name"] == agent_doc["agent_name"]

    print("BRIDGE GATE PASS: real-kappa tools + missing-anchor excluded + A2A card + TRANSMISSION_NOT_AUTHORIZED")
    return 0


if __name__ == "__main__":
    sys.exit(main())
