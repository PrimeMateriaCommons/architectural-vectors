#!/usr/bin/env python3
"""Tests for Phase 3 outbound AgentFacts emitter."""
import copy
import json
import pathlib
import sys

SCRIPTS_DIR = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(SCRIPTS_DIR))
from emit_agentfacts import (  # noqa: E402
    AGENT_AV_PATH,
    SCHEMA_PATH,
    build_agentfacts,
    jcs_bytes,
    sha256_prefixed,
    validate_against_schema,
)


def main() -> int:
    anchor_bytes = AGENT_AV_PATH.read_bytes()
    agent_av = json.loads(anchor_bytes)
    schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))

    doc1 = build_agentfacts(agent_av, "01_apps/.av/contracts/agent.av", anchor_bytes)
    doc2 = build_agentfacts(agent_av, "01_apps/.av/contracts/agent.av", anchor_bytes)
    validate_against_schema(doc1, schema)

    b1 = jcs_bytes(doc1)
    b2 = jcs_bytes(doc2)
    assert b1 == b2, "emitted JCS bytes not deterministic"
    assert sha256_prefixed(b1) == agent_av["agentfacts_hash"], "agentfacts_hash mismatch"

    negatives = 0
    for req in schema["required"]:
        bad = copy.deepcopy(doc1)
        bad.pop(req)
        try:
            validate_against_schema(bad, schema)
            print(f"FAIL: missing required {req} was not rejected", file=sys.stderr)
            return 1
        except Exception:
            negatives += 1

    bad_extra = copy.deepcopy(doc1)
    bad_extra["x_unknown_top_level"] = True
    try:
        validate_against_schema(bad_extra, schema)
        print("FAIL: unknown top-level field was not rejected", file=sys.stderr)
        return 1
    except Exception:
        negatives += 1

    print(f"EMIT AGENTFACTS TEST PASS: deterministic + hash-bound + {negatives} fail-closed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
