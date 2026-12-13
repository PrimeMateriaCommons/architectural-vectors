#!/usr/bin/env python3
"""Deterministically generate CONSTITUTION.md and LICENSE from apps/.av contracts and catalog."""
import glob
import json
import os

AV_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def load_contracts():
    contracts = []
    for p in sorted(glob.glob(os.path.join(AV_DIR, "contracts", "*.av"))):
        data = json.load(open(p, encoding="utf-8"))
        contracts.append({
            "id": data.get("contract_id", os.path.basename(p)[:-3]),
            "phase": data.get("phase", ""),
            "status": data.get("status", ""),
            "description": data.get("description", ""),
        })
    return contracts


def generate_constitution(contracts, catalog):
    dag_root = catalog.get("dag_ref", {}).get("dag_root", "UNSET")
    verdict = catalog.get("verdict", "NOT_EVALUATED")
    lines = [
        "# The Ξ-Constitution — Sovereign Contract Architecture",
        "",
        f"**Version:** {catalog.get('version', '0.1.0-pre-release')}  ",
        f"**DAG Root:** `{dag_root}`  ",
        f"**Current-Chain Verdict:** `{verdict}`",
        "",
        "## Foundational Invariants",
        "1. **Local-First & Zero Remote Endpoints:** Default signing (`ML-DSA-87`, NIST FIPS 204) and verification operate offline.",
        "2. **Fail-Closed Operation:** Missing keys, invalid signatures, non-contractive tensors (`||G||_1 >= 1`), or unstable Q-SQD bounds (`SILENCE_QUANTUM_NOISE`) halt execution.",
        "3. **Verdict Discipline:** `NOT_EVALUATED` is preserved until a Phase 7 package is supplied and externally evaluated.",
        "",
        "## Active Contract Structure (`contracts/*.av`)",
        "",
        "| Contract ID | Phase | Description |",
        "|---|---|---|",
    ]
    for c in contracts:
        lines.append(f"| `{c['id']}` | {c['phase']} | {c['description']} |")
    lines.append("")
    return "\n".join(lines)


def generate_license(catalog):
    return f"""THE PRIME MATERIA OPEN SOURCE & NO-THIRD-PARTY-SERVICE LICENSE
Version: {catalog.get('version', '0.1.0-pre-release')}
Steward: Prime Materia Commons & Citizen Gardens

1. Open Source Grant
Permission is hereby granted, free of charge, to any person obtaining a copy of
this software, contracts, and associated documentation files (the "Software"),
to use, copy, modify, merge, and distribute the Software for local, research,
personal, or internal organizational execution, subject to the conditions below.

2. Third-Party Hosted Service Restriction (No SaaS / Managed Offering)
Third parties are expressly barred from offering the Software, or any
substantial portion or hosted derivative of it, as a commercial or public
hosted service, Software-as-a-Service (SaaS), managed API, or cloud platform
to external users without a separate written agreement with the Steward.

3. Attribution & Integrity
- Retain this license notice and the Ξ-Constitution in all distributions.
- Preserve the `NOT_EVALUATED` verdict and residual register disclosures;
  do not misrepresent un-evaluated artifacts as externally certified.

4. Disclaimer
THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED.
"""


def main():
    contracts = load_contracts()
    catalog = json.load(open(os.path.join(AV_DIR, "artifacts.av"), encoding="utf-8"))
    open(os.path.join(AV_DIR, "CONSTITUTION.md"), "w", encoding="utf-8").write(
        generate_constitution(contracts, catalog)
    )
    open(os.path.join(AV_DIR, "LICENSE"), "w", encoding="utf-8").write(
        generate_license(catalog)
    )
    print(f"Generated CONSTITUTION.md ({len(contracts)} contracts) and LICENSE")


if __name__ == "__main__":
    main()
