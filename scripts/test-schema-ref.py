#!/usr/bin/env python3
"""Template → Contract schema_ref check.

Verifies every contract in contracts/*.av either:
  (a) carries a schema_ref field that resolves to a known schema and matches
      its own schema field (for av/* templates), or
  (b) for prism-format contracts that instantiate inline, carries a schema
      field as self-reference (no separate schema_ref required).

Fail-closed: missing schema field, schema_ref without matching schema,
or unknown schema_ref → exit 1.
"""
import json
import os
import sys

AV_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CONTRACTS_DIR = os.path.join(AV_DIR, "contracts")

# Known schema_ref values for av/* templates that carry schema_ref.
KNOWN_SCHEMA_REFS = {
    "av/app/v1",
    "av/contract/v1",
    "av/docker/v1",
    "av/governance-owner/v1",
    "av/typewriter/v1",
}

PRISM_SCHEMAS = {
    "prism/av-contract/1",
    "prism/av-document/1",
    "prism/av-kappa/1",
    "prism/av-tex/1",
    "prism/av-container/1",
    "prism/av-bytecode/1",
    "av/agentfacts/1",
    "av/agent/1",
}


def load_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def main():
    if not os.path.isdir(CONTRACTS_DIR):
        print(f"AUDIT FAIL: contracts dir missing: {CONTRACTS_DIR}", file=sys.stderr)
        return 1

    bad = 0
    total = 0
    for entry in sorted(os.listdir(CONTRACTS_DIR)):
        if not entry.endswith(".av"):
            continue
        total += 1
        path = os.path.join(CONTRACTS_DIR, entry)
        try:
            doc = load_json(path)
        except Exception as e:
            print(f"AUDIT FAIL: {entry} not valid JSON: {e}", file=sys.stderr)
            bad += 1
            continue
        if not isinstance(doc, dict):
            print(f"AUDIT FAIL: {entry} is not an object", file=sys.stderr)
            bad += 1
            continue

        contract_id = doc.get("contract_id", entry)
        schema = doc.get("schema")
        schema_ref = doc.get("schema_ref")

        # Every contract must declare its schema (self-reference for prism).
        if schema is None:
            print(f"AUDIT FAIL: {entry} missing schema field", file=sys.stderr)
            bad += 1
            continue

        # schema must be a non-empty string
        if not isinstance(schema, str) or not schema:
            print(f"AUDIT FAIL: {entry} schema is not a non-empty string", file=sys.stderr)
            bad += 1
            continue

        # prism schemas are self-referencing — no schema_ref required.
        if schema in PRISM_SCHEMAS:
            continue

        # av/* templates must carry schema_ref matching schema.
        if schema_ref is None:
            print(f"AUDIT FAIL: {entry} (schema={schema!r}) missing schema_ref", file=sys.stderr)
            bad += 1
            continue

        if not isinstance(schema_ref, str) or not schema_ref:
            print(f"AUDIT FAIL: {entry} schema_ref is not a non-empty string", file=sys.stderr)
            bad += 1
            continue

        if schema_ref not in KNOWN_SCHEMA_REFS:
            print(f"AUDIT FAIL: {entry} unknown schema_ref={schema_ref!r}", file=sys.stderr)
            bad += 1
            continue

        if schema_ref != schema:
            print(f"AUDIT FAIL: {entry} schema={schema!r} != schema_ref={schema_ref!r}", file=sys.stderr)
            bad += 1
            continue

    if bad:
        print(f"SCHEMA REF FAIL: {bad} contract(s) out of {total} missing or invalid schema_ref", file=sys.stderr)
        return 1

    print(f"SCHEMA REF PASS: {total}/{total} contracts carry valid schema_ref or prism self-reference.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
