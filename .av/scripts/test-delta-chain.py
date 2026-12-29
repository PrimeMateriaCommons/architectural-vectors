#!/usr/bin/env python3
"""Phase 5: Signed delta chain, revocation latency <= 1s, dual-key rotation."""
import copy
import json
import pathlib
import sys
import time

SCRIPTS_DIR = pathlib.Path(__file__).resolve().parent
AV_DIR = SCRIPTS_DIR.parent
sys.path.insert(0, str(SCRIPTS_DIR))
from nanda_registry import NandaRegistry  # noqa: E402


def main() -> int:
    reg = NandaRegistry()
    agent_av = json.loads((AV_DIR / "contracts" / "agent.av").read_text(encoding="utf-8"))
    agent_doc = json.loads((AV_DIR / "contracts" / "agentfacts.json").read_text(encoding="utf-8"))
    reg.register_agent(agent_av, agent_doc)
    assert reg.verify_delta_chain()

    # Revocation latency <= 1s
    t0 = time.monotonic()
    reg.revoke_agent(agent_av["agent_id"])
    pub = reg.resolve(agent_av["agent_id"], authorized=False)
    dt = time.monotonic() - t0
    assert pub["x_av_attestation"]["revoked"] is True
    assert reg.status_list[agent_av["status_list_index"]] == 1
    assert dt <= 1.0, f"revocation latency {dt:.3f}s > 1.0s"

    # Key rotation grace window
    reg.rotate_key("key-2", grace_seconds=60.0)
    reg.register_agent(
        dict(agent_av, agent_id="did:web:agentfacts.org:agents:av:agent-2", agent_name="agent-2", handle="@av:a/2", agentfacts_hash="sha256:" + "e" * 64, status_list_index=2),
        dict(agent_doc, id="did:web:agentfacts.org:agents:av:agent-2"),
    )
    assert reg.verify_delta_chain()

    # 6 negative cases
    negatives = 0
    # 1. Tamper op
    bad1 = copy.deepcopy(reg.deltas)
    bad1[0]["op"] = "delete"
    try:
        reg.verify_delta_chain(bad1)
        return 1
    except ValueError:
        negatives += 1

    # 2. Tamper prev_entry_hash
    bad2 = copy.deepcopy(reg.deltas)
    bad2[1]["prev_entry_hash"] = "sha256:" + "f" * 64
    try:
        reg.verify_delta_chain(bad2)
        return 1
    except ValueError:
        negatives += 1

    # 3. Non-monotonic seq
    bad3 = copy.deepcopy(reg.deltas)
    bad3[1]["seq"] = 99
    try:
        reg.verify_delta_chain(bad3)
        return 1
    except ValueError:
        negatives += 1

    # 4. Unknown key_id
    bad4 = copy.deepcopy(reg.deltas)
    bad4[0]["signature"] = "ml-dsa-87-sim:key-999:deadbeef"
    try:
        reg.verify_delta_chain(bad4)
        return 1
    except ValueError:
        negatives += 1

    # 5. Retired key past grace window
    try:
        reg.verify_delta_chain(reg.deltas, now=time.time() + 120.0)
        return 1
    except ValueError:
        negatives += 1

    # 6. Out-of-range status_list_index
    reg.agents[agent_av["agent_id"]]["av"]["status_list_index"] = 9999
    try:
        reg.revoke_agent(agent_av["agent_id"])
        return 1
    except ValueError:
        negatives += 1

    print(f"DELTA CHAIN PASS: signed chain + revoke ({dt*1000:.2f}ms <= 1000ms) + rotation + {negatives} fail-closed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
