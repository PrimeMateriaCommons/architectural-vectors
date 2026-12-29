# The Ξ-Constitution — Sovereign Contract Architecture

**Version:** 0.1.0-pre-release  
**DAG Root:** `sha256:f416cf166ca42e94fa69aa0d793a05572a19381277e4223e42a635ff864d6c83`  
**Current-Chain Verdict:** `NOT_EVALUATED`

## Foundational Invariants
1. **Local-First & Zero Remote Endpoints:** Default signing (`ML-DSA-87`, NIST FIPS 204) and verification operate offline.
2. **Fail-Closed Operation:** Missing keys, invalid signatures, non-contractive tensors (`||G||_1 >= 1`), or unstable Q-SQD bounds (`SILENCE_QUANTUM_NOISE`) halt execution.
3. **Verdict Discipline:** `NOT_EVALUATED` is preserved until a Phase 7 package is supplied and externally evaluated.

## Active Contract Structure (`contracts/*.av`)

| Contract ID | Phase | Description |
|---|---|---|
| `S0-baseline-pipeline-audit` | S0 | S0 is a contract, not a plan. It says: this repo has a pipeline; the pipeline's jobs are checks; every check has a cone-instance, a path, an assertion, and a status; the S0 contract renders to the files that measure this. |
| `attestation` | S2 | Signed attestation chain: rendering attestation (typewriter receipts) and build attestation (SLSA provenance with verification instances). |
| `branch-protection` | S1 | Branch protection rules: required checks, signed commits, linear history, reviews. |
| `commit-signing` | S1 | Signed commits required on main: GPG/SSH signing, verification in CI. |
| `dependency-pinning` | S1 | Every external dependency pinned; pin change requires lockfile diff. |
| `governance` | S9 | Governance agenda and maintenance cadence: procedure specs, cadence workflow, verdict-transition checklist. |
| `merkle-attestation` | S4 | Whole-repository Merkle attestation: tree hash, tree attestation, CI job. |
| `prime-attribution` | S5 | Prime attribution and cone check: tensor headers, telemetry, folder aggregate, cone-check CI. |
| `reproducible-builds` | S3 | Reproducible builds: deterministic output, rebuild verification, non-reproducibility register. |
| `residual-register` | S7 | Residual register consolidation and CI-state mapping. |
| `restructure` | S6 | Restructure and differential preservation: target pipeline, migration script, differential test. |
| `sbom` | S1 | SPDX or CycloneDX SBOM produced per release. |
| `scorecard` | S1 | Scorecard runs; score diffed per release. |
| `sealed-state` | S8 | Sealed state and preserved verdict: sealed-state attestation, sealed-joints inventory, release-seal script. |

## Runtime Library (`library/*.av`)

Runtime payload channels served by `prime-server` and subject to CSL/ALP gates (declared in `library/manifest.json`, distinct from governance contracts):

| Component | Type | Source Path |
|---|---|---|
| `pirtm` | `core-pirtm` | `crates/pirtm` |
| `pirtm-attr` | `prime-attribution` | `crates/pirtm-attr` |
| `prime-core` | `core-runtime` | `crates/prime-core` |
| `prime-cone-seal` | `cone-sealing` | `crates/prime-cone-seal` |
| `prime-cert-checker` | `cert-verification` | `crates/prime-cert-checker` |
| `prime-av-parser` | `parser` | `crates/prime-av-parser` |
| `prime-av-lockfile` | `lockfile` | `crates/prime-av-lockfile` |
| `prime-av-transport` | `transport` | `crates/prime-av-transport` |
| `gate-decide` | `csl-alp-gate` | `crates/gate-decide` |
| `sqd` | `quantum-boundary` | `crates/sqd` |
| `drift` | `telemetry` | `crates/drift` |
| `sieve` | `prime-sieve` | `crates/sieve` |
| `rustc_codegen_pirtm` | `codegen` | `crates/rustc_codegen_pirtm` |
| `uorust-cone-bridge` | `cone-bridge` | `crates/uorust-cone-bridge` |
| `phase7-federation` | `federation` | `crates/prime-federation` |
| `prime-verdict` | `verdict` | `crates/prime-verdict` |
| `prime-server` | `runtime-gateway` | `apps/prime-server` |
| `phase-mirror` | `app` | `apps/phase-mirror` |
| `av-sovereign` | `oci-distribution` | `apps/.av/docker.av` |

## Source-Anchor Binding (`.md` ↔ `.av`)

In `contracts/`, human-readable `.md` specs are the **source layer** and `.av` contracts are the **compiled anchor layer**:

- **Scope:** Required for `contracts/*.av`; optional for `library/*.av` (runtime channels).
- **Canonical `.md` bytes:** No UTF-8 BOM, LF-normalized (`\r\n` → `\n`), trailing whitespace stripped per line, single trailing `\n`.
- **Forward bind (`.av` → `.md`):** `.av` declares `source_path` and `source_hash == sha256(canonical(.md))`.
- **Reverse bind (`.md` → `.av`):** `.md` header declares `anchor` and `anchor_kappa == sha256(.av)`.
- **Audit enforcement (`scripts/audit.sh`):** Fails closed on any missing `source`/`anchor` target or hash mismatch (`stale bind`); warns on unanchored specs in progress.

- **Source types (`spec` vs `doc`):** `spec` = formal phase specifications (S0–S9); `doc` = ADR narrative/decision records. A contract may anchor to either `spec` or `doc`; the type names what the source is, not whether the source is valid.
