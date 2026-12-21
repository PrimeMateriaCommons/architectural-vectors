#!/usr/bin/env python3
"""Policy → Procedure test-coverage check.

Walks every contract in contracts/*.av, collects each entry in its
conditional_rules map, and asserts each rule has a named test in
test-manifest.json. Exit 1 if any conditional rule is uncovered.

This is the policy-side check: every conditional rule in a contract
(the policy, declared as conditional_rules) must have a named test
(the procedure, listed in test-manifest.json) that exercises it.
Fail-closed: uncovered rule → exit 1.
"""
import json
import os
import re
import sys

AV_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
CONTRACTS_DIR = os.path.join(AV_DIR, "contracts")
MANIFEST_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "test-manifest.json")


def load_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def main():
    if not os.path.isdir(CONTRACTS_DIR):
        print(f"AUDIT FAIL: contracts dir missing: {CONTRACTS_DIR}", file=sys.stderr)
        return 1
    if not os.path.isfile(MANIFEST_PATH):
        print(f"AUDIT FAIL: test-manifest.json missing: {MANIFEST_PATH}", file=sys.stderr)
        return 1

    try:
        manifest = load_json(MANIFEST_PATH)
    except Exception as e:
        print(f"AUDIT FAIL: test-manifest.json not valid JSON: {e}", file=sys.stderr)
        return 1

    mappings = manifest.get("mappings", [])
    if not isinstance(mappings, list):
        print("AUDIT FAIL: test-manifest.json 'mappings' is not a list", file=sys.stderr)
        return 1

    # Index mappings by (contract, conditional_rule).
    covered = set()
    for m in mappings:
        if not isinstance(m, dict):
            print("AUDIT FAIL: test-manifest.json mapping entry is not an object", file=sys.stderr)
            return 1
        contract = m.get("contract")
        rule = m.get("conditional_rule")
        test = m.get("test")
        if not contract or not rule or not test:
            print(f"AUDIT FAIL: test-manifest.json mapping missing contract/conditional_rule/test: {m}", file=sys.stderr)
            return 1
        covered.add((contract, rule))

    bad = 0
    total_rules = 0
    for entry in sorted(os.listdir(CONTRACTS_DIR)):
        if not entry.endswith(".av"):
            continue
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
        rules = doc.get("conditional_rules", {})
        if not isinstance(rules, dict):
            print(f"AUDIT FAIL: {entry} conditional_rules is not an object", file=sys.stderr)
            bad += 1
            continue
        for rule_name in rules:
            total_rules += 1
            if (contract_id, rule_name) not in covered:
                print(f"AUDIT FAIL: uncovered conditional rule {contract_id}:{rule_name}", file=sys.stderr)
                bad += 1

    if bad:
        print(f"TEST COVERAGE FAIL: {bad} uncovered conditional rule(s) out of {total_rules}", file=sys.stderr)
        return 1

    print(f"TEST COVERAGE PASS: {total_rules}/{total_rules} conditional rules covered by named tests.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
