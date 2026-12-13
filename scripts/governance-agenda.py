#!/usr/bin/env python3
"""S9: Generate governance agenda and maintenance cadence record."""
import json, sys, hashlib
from pathlib import Path

def sha256_str(s):
    return hashlib.sha256(s.encode()).hexdigest()

def generate(out_path):
    agenda = {
        "schema": "av/governance-agenda/v1",
        "date": "2026-12-13",
        "cadence": {
            "every_commit": [
                "fast-gate (HG-01..HG-18)",
                "template-verify (8/8 suites)",
                "field-reference audit (14 contracts)",
                "S0 baseline job-name diff"
            ],
            "every_release": [
                "reproducibility rebuild check (S3)",
                "whole-repo Merkle root recompute (S4)",
                "prime attribution refresh (S5)",
                "residual register review (S7)"
            ],
            "residual_review": "Monthly or on any new residual declaration"
        },
        "residual_to_check": {
            "federation-sig": {"owner": "operator", "check": "asymmetric sig availability (ML-DSA-87)", "trigger": "federation integration milestone"},
            "prime-root-path": {"owner": "operator", "check": "PRIME_ROOT env var set in CI", "trigger": "every CI run"},
            "lean4-instance": {"owner": "operator", "check": "Lean toolchain available", "trigger": "on Lean toolchain install"},
            "sqd-instance": {"owner": "operator", "check": "SQD crate builds and tests pass", "trigger": "on SQD crate change"},
            "kuramoto-instance": {"owner": "operator", "check": "gate-decide crate builds and tests pass", "trigger": "on gate-decide change"}
        },
        "authority_gap": {
            "G1": "Governance owner — not established",
            "G2": "Witnessed Phase 6 — not witnessed",
            "G3": "Supplied Phase 7 package — not supplied"
        },
        "re_attestation_triggers": [
            "Any sealed subject digest changes",
            "Any new residual declaration",
            "Any template change",
            "Any contract version bump"
        ],
        "preserved_verdict": "NOT_EVALUATED"
    }
    Path(out_path).parent.mkdir(parents=True, exist_ok=True)
    Path(out_path).write_text(json.dumps(agenda, sort_keys=True, indent=2) + "\n")
    print(f"Wrote {out_path}")

if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("usage: governance-agenda.py <out.json>", file=sys.stderr)
        sys.exit(2)
    generate(sys.argv[1])
