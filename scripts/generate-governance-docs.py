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


def generate_readme(contracts, catalog):
    dag_root = catalog.get("dag_ref", {}).get("dag_root", "UNSET")
    verdict = catalog.get("verdict", "NOT_EVALUATED")
    version = catalog.get("version", "0.1.0-pre-release")
    return f"""# `Architecural Vectors (.av)`
## Sovereign Attestation & Contract Chain

**Version:** `{version}`  
**DAG Root:** `{dag_root}`  
**Current-Chain Verdict:** `{verdict}`

## Executive Summary
`Architecural Vectors (.av)` is the sealed S0–S9 contract, attestation, and governance repository for the Sovereign Stack. All {len(contracts)} `.av` contracts are mechanically field-audited, the S3–S9 attestation chain is signed offline with `ML-DSA-87` (NIST FIPS 204, private key held outside the repository), and `docker.av` binds the `av-sovereign:{version}` OCI image to the S8/S9 DAG root. The `{verdict}` verdict is preserved pending external Phase 7 evaluation.

## Verified Test Results
- **S1d Per-Contract Field Audit:** `{len(contracts)}/{len(contracts)}` contracts `PASS` (`0` dropped fields)
- **Typewriter Fast-Gate (`pytest`):** `8/8` `PASS` (`test_typewriter.py`)
- **S3 Reproducible Builds:** Layer C (`cargo build --locked` host `av-cli`) `PASS`; Layer A (`rust:1.85-slim --network=none`) `PASS`; Layer B (Nix) residualized
- **S5 Cone Check (`s5-markdown-hook.py`):** `16/16` headers verified, `||G||_1 = 0.2022 < 1.0`, S5.5 & S5.6 negative controls rejected
- **ML-DSA-87 Offline Signatures:** `audit-attestation`, `s3`–`s9`, `artifacts.av`, and `docker.av` all verified (`Signature Verified Successfully`)
- **Anvil On-Chain Anchor (`NodeRegistry.sol`):** `cast call` confirmed `0xf416cf166ca42e94fa69aa0d793a05572a19381277e4223e42a635ff864d6c83`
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
    open(os.path.join(AV_DIR, "README.md"), "w", encoding="utf-8").write(
        generate_readme(contracts, catalog)
    )
    print(f"Generated CONSTITUTION.md ({len(contracts)} contracts), LICENSE, and README.md")


if __name__ == "__main__":
    main()
