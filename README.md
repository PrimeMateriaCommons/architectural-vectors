# `Architecural Vectors (.av)`
## Sovereign Attestation & Contract Chain

**Version:** `0.1.0-pre-release`  
**DAG Root:** `sha256:f416cf166ca42e94fa69aa0d793a05572a19381277e4223e42a635ff864d6c83`  
**Current-Chain Verdict:** `NOT_EVALUATED`

## Executive Summary
`Architecural Vectors (.av)` is the sealed S0–S9 contract, attestation, and governance repository for the Sovereign Stack. All 14 `.av` contracts are mechanically field-audited, the S3–S9 attestation chain is signed offline with `ML-DSA-87` (NIST FIPS 204, private key held outside the repository), and `docker.av` binds the `av-sovereign:0.1.0-pre-release` OCI image to the S8/S9 DAG root. The `NOT_EVALUATED` verdict is preserved pending external Phase 7 evaluation.

## Verified Test Results
- **S1d Per-Contract Field Audit:** `14/14` contracts `PASS` (`0` dropped fields)
- **Typewriter Fast-Gate (`pytest`):** `8/8` `PASS` (`test_typewriter.py`)
- **S3 Reproducible Builds:** Layer C (`cargo build --locked` host `av-cli`) `PASS`; Layer A (`rust:1.85-slim --network=none`) `PASS`; Layer B (Nix) residualized
- **S5 Cone Check (`s5-markdown-hook.py`):** `16/16` headers verified, `||G||_1 = 0.2022 < 1.0`, S5.5 & S5.6 negative controls rejected
- **ML-DSA-87 Offline Signatures:** `audit-attestation`, `s3`–`s9`, `artifacts.av`, and `docker.av` all verified (`Signature Verified Successfully`)
- **Anvil On-Chain Anchor (`NodeRegistry.sol`):** `cast call` confirmed `0xf416cf166ca42e94fa69aa0d793a05572a19381277e4223e42a635ff864d6c83`
