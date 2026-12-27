#!/usr/bin/env python3
"""Validate emitted .av/proposition.av against schemas/tex-printaxiom-av.schema.json."""
import json
import re
import sys

def main() -> int:
    if len(sys.argv) != 3:
        print("Usage: phase0-schema-check.py <schema.json> <proposition.av>", file=sys.stderr)
        return 2

    with open(sys.argv[1], encoding="utf-8") as f:
        schema = json.load(f)
    with open(sys.argv[2], encoding="utf-8") as f:
        props = json.load(f)

    pat = re.compile(schema["properties"]["axioms"]["items"]["pattern"])
    for ax in props.get("axioms", []):
        if not pat.match(ax):
            print(f"HALT: axiom {ax!r} fails schema pattern", file=sys.stderr)
            return 1

    if not props.get("axiom_id") or not props.get("statement"):
        print("HALT: missing axiom_id or statement in proposition.av", file=sys.stderr)
        return 1

    print(f"OK: {sys.argv[2]} validates against {sys.argv[1]} (v{schema['version']})")
    return 0

if __name__ == "__main__":
    sys.exit(main())
