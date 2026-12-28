#!/usr/bin/env python3
"""Validate Phase 1 control-mapping-table.json against audit schema."""
import json
import sys

VALID_DISPOSITIONS = {"theorem", "oracle", "out_of_scope"}
REQUIRED_FIELDS = {"control_id", "profile", "disposition", "rationale", "reviewer_signoff"}


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: validate_mapping_table.py <path>", file=sys.stderr)
        return 2

    with open(sys.argv[1], encoding="utf-8") as f:
        data = json.load(f)

    controls = data.get("controls", [])
    if not controls:
        print("HALT: controls list is empty", file=sys.stderr)
        return 1

    max_ratio = float(data.get("oracle_budget_max_ratio", 0.10))
    oracle_count = 0

    for idx, c in enumerate(controls):
        missing = REQUIRED_FIELDS - set(c.keys())
        if missing:
            print(f"HALT: control[{idx}] missing fields: {sorted(missing)}", file=sys.stderr)
            return 1
        disp = c["disposition"]
        if disp not in VALID_DISPOSITIONS:
            print(f"HALT: control {c['control_id']} invalid disposition {disp!r}", file=sys.stderr)
            return 1
        if disp in {"oracle", "out_of_scope"}:
            if not c["reviewer_signoff"]:
                print(f"HALT: control {c['control_id']} ({disp}) requires non-null reviewer_signoff", file=sys.stderr)
                return 1
            if not c["rationale"]:
                print(f"HALT: control {c['control_id']} ({disp}) requires non-empty rationale", file=sys.stderr)
                return 1
        if disp == "oracle":
            oracle_count += 1

    ratio = oracle_count / len(controls)
    if data.get("draft", False) or not data.get("targeted_controls_enumerated", False) or len(controls) < 20:
        print(f"HALT: draft table ({len(controls)} controls), ratio check deferred", file=sys.stderr)
        return 1
    if ratio > max_ratio:
        print(f"HALT: oracle ratio {ratio:.2%} exceeds budget {max_ratio:.2%}", file=sys.stderr)
        return 1

    print(f"OK: mapping table valid ({len(controls)} controls, {oracle_count} oracles = {ratio:.2%})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
