#!/usr/bin/env python3
"""
Fail-closed unit test suite for contracts/verdict.av (ADR-0002 D8).
"""
import json
import os
import re
import sys

AV_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCHEMA_PATH = os.path.join(AV_DIR, "contracts", "verdict.av")


def load_schema() -> dict:
    with open(SCHEMA_PATH, "r", encoding="utf-8") as f:
        return json.load(f)


def validate_verdict(rec: dict, schema: dict) -> None:
    d8 = schema["d8_constraints"]
    closed_states = set(d8["closed_states"])
    param_map = d8["parameter_map"]
    valid_states = closed_states | set(param_map.keys())

    for req in ("claim_id", "claim_level", "claim_kappa", "theory_kappa", "cone_state", "method", "chain_verdict"):
        if req not in rec or not rec[req]:
            raise ValueError(f"missing required field: {req}")

    if rec["claim_level"] not in ("universal", "instance"):
        raise ValueError(f"invalid claim_level: {rec['claim_level']}")

    if d8.get("gov_prefix_requires_universal") and str(rec["claim_id"]).startswith("gov-"):
        if rec["claim_level"] != "universal":
            raise ValueError("gov-* claim must have claim_level='universal'")

    for kf in ("claim_kappa", "theory_kappa"):
        if not re.match(r"^sha256:[0-9a-f]{64}$", str(rec[kf])):
            raise ValueError(f"invalid {kf}: {rec[kf]}")

    cs = rec["cone_state"]
    if cs not in valid_states:
        raise ValueError(f"unknown cone_state: {cs}")

    if cs in closed_states:
        if "parameter" in rec:
            raise ValueError(f"closed state {cs} must not carry parameter")
        cone = rec.get("cone")
        if not isinstance(cone, list) or len(cone) == 0:
            raise ValueError(f"closed state {cs} requires non-empty cone")
        if cs == "closed_negation":
            if not isinstance(rec.get("witness"), dict) or not rec.get("negation_proof"):
                raise ValueError("closed_negation requires witness and negation_proof")
    else:
        if "cone" in rec:
            raise ValueError(f"non-closed state {cs} must not carry cone")
        if rec.get("parameter") != param_map[cs]:
            raise ValueError(f"state {cs} requires parameter={param_map[cs]}, got {rec.get('parameter')}")


def base_rec(**overrides) -> dict:
    r = {
        "claim_id": "kuramoto-001",
        "claim_level": "universal",
        "claim_kappa": "sha256:" + "1" * 64,
        "theory_kappa": "sha256:" + "a" * 64,
        "cone_state": "closed",
        "cone": ["propext"],
        "method": "lean4-kernel",
        "chain_verdict": "NOT_EVALUATED",
    }
    r.update(overrides)
    return r


def main() -> int:
    schema = load_schema()

    # Valid cases
    validate_verdict(base_rec(), schema)
    validate_verdict(
        base_rec(cone_state="closed_negation", witness={"K": "1"}, negation_proof="rfl"),
        schema,
    )
    for cs, param in schema["d8_constraints"]["parameter_map"].items():
        r = base_rec(cone_state=cs, parameter=param)
        del r["cone"]
        validate_verdict(r, schema)

    # Fail-closed negative cases
    bad_cases = [
        ("closed missing cone", {k: v for k, v in base_rec().items() if k != "cone"}),
        ("closed empty cone", base_rec(cone=[])),
        ("closed with parameter", base_rec(parameter="budget")),
        ("non-closed missing parameter", {k: v for k, v in base_rec(cone_state="unattempted").items() if k != "cone"}),
        ("non-closed wrong parameter", {k: v for k, v in base_rec(cone_state="unattempted", parameter="budget").items() if k != "cone"}),
        ("non-closed with cone", base_rec(cone_state="unattempted", parameter="workflow")),
        ("unknown cone_state", base_rec(cone_state="maybe")),
        ("gov-* instance rejected", base_rec(claim_id="gov-001", claim_level="instance")),
        ("closed_negation missing witness", base_rec(cone_state="closed_negation", negation_proof="rfl")),
    ]
    for label, rec in bad_cases:
        try:
            validate_verdict(rec, schema)
            raise AssertionError(f"Expected failure for: {label}")
        except ValueError:
            pass

    print(f"VERDICT SCHEMA PASS: 6 valid + {len(bad_cases)} fail-closed rejections verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
