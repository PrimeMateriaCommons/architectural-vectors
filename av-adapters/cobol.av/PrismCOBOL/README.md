# PrismEX COBOL (`PrismCOBOL`)

## Executive Summary
`PrismCOBOL` bridges mission-critical mainframe and legacy enterprise infrastructure into the **PrismEX** universal workspace, enabling zero-trust policy enforcement and CSL auditability under the Ξ-Constitution.

## Current State & Architecture

1. **Governance Engine (`src/prism_governance.cbl`)**: Core COBOL program enforcing deterministic verdicts (`ENFORCED_AND_SAFE`, approval intents).
2. **Build Automation (`Makefile`)**: Automated compilation pipeline via GNUCobol (`cobc`) with fallback static semantic verification.
3. **Formal Verification (`tex-lean.toml`, `src/Governance.lex.tex`)**: Closed-lexicon Lean 4 schema binding and semantic module definitions.
4. **Containerization (`Dockerfile`)**: Production-grade Alpine container recipe for isolated execution and deployment.
5. **Universal Workspace Integration**: Registered and cataloged in the root `PrismEX.toml` workspace.

## Building and Verification

```bash
make clean && make
```
