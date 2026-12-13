# `apps/.av` — Sovereign Attestation & Contract Chain

**Version:** `0.1.0-pre-release`  
**DAG Root:** `sha256:f416cf166ca42e94fa69aa0d793a05572a19381277e4223e42a635ff864d6c83`  
**Current-Chain Verdict:** `NOT_EVALUATED`

## Overview
`apps/.av` holds the S0–S9 contract definitions, typewriter templates, ML-DSA-87 signed attestations, `docker.av` OCI envelope, and `NodeRegistry.sol` federation contract.

## Key Artifacts
- `artifacts.av` / `artifacts.av.sig` — Signed release catalog anchoring S3–S9
- `docker.av` / `docker.av.sig` — Signed OCI envelope (`av-sovereign:0.1.0-pre-release`)
- `keys/ml-dsa-87-public.pem` — NIST FIPS 204 public key (private key held outside repo)
- `CONSTITUTION.md` & `LICENSE` — Generated from `contracts/*.av` via `scripts/generate-governance-docs.py`
