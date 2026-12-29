# `.av` Artifact Family & Roadmap

**Claim class:** Roadmap. Subordinate to `AV_COPY_MACHINE_BLUEPRINT.md` (Master). Implementation claims below are local unless a CI run is cited. Cross-arch determinism is not established here; see Master residual **P1-8**. **Current-chain verdict: `NOT_EVALUATED`.**

## Overview

The `.av` (Artifact Verification) format is the canonical envelope for PIRTM specifications, verification verdicts, and release provenance. It is the anchor format consumed by the Copy Machine (Master §1, §4).

## Architecture

1. **Parse (`prime-av-parser`)**: Validates `.av` JSON/TOML structure against `prism/av/1`.
2. **Pin (`prime-av-lockfile` / `av.lock`)**: Binds `.av` inputs (`av.toml`) to immutable cryptographic digests. (`av.lock` is distinct from the Copy Machine `manifest.json`; see Master §4.1.)
3. **Transport (`prime-av-transport`)**: Verifies integrity across build and CI/CD boundaries.
4. **Gate (`gate-decide`)**: Enforces deterministic `ACCEPT` / `HALT` rules (ADR-0064). `0 = ACCEPT`, `1 = HALT`, `2 = usage error`; codes `3/4` reserved, not implemented (ADR-0069).
5. **Catalog (`artifacts.av/catalog.av`)**: Indexes all PIRTM sub-folders and releases.

## Roadmap

- **Phase 1 (Implemented locally; CI evidence pending)**: `prime-av-parser`, `prime-av-lockfile`, `prime-av-transport`, and `gate-decide` (ADR-0064) implemented and tested locally; `gate-decide-adr-0064.av` emitted. `gate-decide` implements ACCEPT/HALT (exit 0/1); exit codes 3/4 are reserved and not implemented (ADR-0069). Catalog `"verified"` status is a manual mark until a consumer derives it (Master §8, ADR-0069).
- **Phase 2 (Active)**: Root `artifacts.av/catalog.av` indexing all PIRTM sub-folders; LexLean 1.2 + `run-tests.sh` CI/CD harnesses **present** in `complex-k`, `complex-k-v2`, `prime-kuramoto`, and `spectral-operator`. “Present” does not mean executed: GitHub Actions execution is not yet evidenced (Master §8 Layer 1).
- **Phase 3 (Planned)**: Optional `uor-addr` content-addressing (`sha256:<64hex>`) and `kappa-registry` publication for all `.av` release artifacts. **Addressing note:** the `uor-addr` κ-label is distinct from the Copy Machine `anchor_kappa` fixed-point stamp unless an ADR equates them (Master §4.1).
- **Milestone 1.5 (`docker.av` Toolchain Distribution)**: `publish = false` toolchain crates (`prime-av-parser`, `gate-decide`) distributed as a Docker/OCI image wrapped in a `docker.av` `.av` envelope (`prism/av/1`). Addressed by 魏-label (`sha256:<64hex>`) of canonicalized OCI manifest; proven by `.holo` SLSA proof. Install via `pirtm install --toolchain` pulls by digest pin (`@sha256:<hex>`), not mutable tag. Governing ADR: ADR-0158. **Addressing note:** the 魏-label is the `uor-addr` κ-label for the image; it is distinct from `anchor_kappa` unless an ADR equates them.

## Relation to the Master

- The `.av` envelope is the Copy Machine's **anchor** format (Master §1, §4).
- `av.lock` is the Copy Machine's `.av` input pin; `manifest.json` is the toolchain/env/artifact pin. Distinct artifacts (Master §4.1).
- `gate-decide` and `audit.sh` are distinct gates; the Master records both (Master §6).
- The Rust execution phases (formerly `RUST_AV_PRODUCTION_GRADE_PLAN.md` phases 1–3) are inside the Master (§3, §8), not a peer plan.

## Does not establish

- Chain verdict (`NOT_EVALUATED` preserved).
- Cross-arch determinism (amd64 vs arm64) — Master residual **P1-8**.
- Independent `.av` schema conformance — Master §8 Layer 2 / residual **Schema oracle**.
- That “Active” means executed — it means present in repo; CI evidence is pending.
- That `anchor_kappa` = `uor-addr` κ-label — open question in Master §4.1.