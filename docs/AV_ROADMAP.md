# `.av` Artifact Family & Roadmap

## Overview

The `.av` (Artifact Verification) format is the canonical envelope for PIRTM specifications, verification verdicts, and release provenance.

## Architecture

1. **Parse (`prime-av-parser`)**: Validates `.av` JSON/TOML structure against `prime/av/1`.
2. **Pin (`prime-av-lockfile` / `av.lock`)**: Binds `.av` inputs (`av.toml`) to immutable cryptographic digests.
3. **Transport (`prime-av-transport`)**: Verifies integrity across build and CI/CD boundaries.
4. **Gate (`gate-decide`)**: Enforces deterministic `ACCEPT` / `HALT` rules (ADR-0064).
5. **Catalog (`artifacts.av/catalog.av`)**: Indexes all PIRTM sub-folders and releases.

## Roadmap

- **Phase 1 (Implemented locally; CI evidence pending)**: `prime-av-parser` (4 tests), `prime-av-lockfile` (4 tests), `prime-av-transport` (4 tests), and `gate-decide` (6 tests) implemented under `apps/.av/crates/`; `record.sh` at `scripts/record.sh`; `gate-decide-adr-0064.av` emitted. All builds pass offline. `gate-decide` implements ACCEPT/HALT (exit 0/1); exit codes 3/4 are reserved and not implemented (ADR-0069). Catalog `"verified"` status is a manual mark until a consumer derives it (Master §8, ADR-0069). Local tests pass; CI evidence and cross-arch evidence are pending (Master §3.1, P1-8). `gate-decide` is fail-closed on non-contractive tensors and unstable Q-SQD bounds. Workspace `Cargo.toml` lists all four crates; `.av` component files and `manifest.json` paths are already correct. All builds pass with `--offline`.
- **Phase 2 (Active)**: Root `artifacts.av/catalog.av` indexing all PIRTM sub-folders; `tex` + `lean` + `rust` + `kappa` CI/CD harnesses present in `complex-k`, `complex-k-v2`, `prime-kuramoto`, and `spectral-operator`. "Present" does not mean executed: GitHub Actions execution is not yet evidenced (Master §8 Layer 1).
- **Phase 3 (Implemented locally)**: `uor-addr` content-addressing (`sha256:<64hex>`) via `av-sync` which calls the κ producer (`project_kappa.py`) and writes content-addressed entries into `kappa/`; `kappa-registry` publication for `.av` release artifacts. CI evidence pending (P1-8).
- **Milestone 1.5 (`docker.av` Toolchain Distribution)**: `publish = false` toolchain crates (`prime-av-parser`, `gate-decide`) distributed as a Docker/OCI image wrapped in a `docker.av` `.av` envelope. Addressed by κ-label (`sha256:<64hex>`) of canonicalized OCI manifest; proven by SLSA proof. Install via `pirtm install --toolchain` pulls by digest pin (`@sha256:<hex>`), not mutable tag. Governing ADR: ADR-0158.

## Relation to the Master

- The `.av` envelope is the Copy Machine's **anchor** format (Master §1, §4).
- `av.lock` is the Copy Machine's `.av` input pin; `manifest.json` is the toolchain/env/artifact pin. Distinct artifacts (Master §4.1).
- `gate-decide` and `audit.sh` are distinct gates; the Master records both (Master §6).
- The Rust execution phases (formerly `RUST_AV_PRODUCTION_GRADE_PLAN.md` phases 1–3) are inside the Master (§3, §8), not a peer plan.
- Production code for the `.av` family lives under `apps/.av/`; `record.sh` is at `scripts/record.sh` (Master §3.1).
- `uor-addr` κ-label is distinct from `anchor_kappa` — **resolved by ADR-0009 D2** (was an open question in earlier drafts of Master §4.1).
- `holo_hash` is the SLSA proof hash (ADR-0069), distinct from both.
- ADR hygiene: no `prism`, `lexlean`, `prismpm`, or `.holo` references in any ADR.
- REA pass on `apps/.av`: endpoint reconciliation complete (19 classified; 7 of 8 named routes source-confirmed served; `/avmail/auth/verify` client-only). Results sit next to the `.av` tree (Master §3.2).

## Does not establish

- Chain verdict (`NOT_EVALUATED` preserved).
- Cross-arch determinism (amd64 vs arm64) — Master residual **P1-8**.
- Independent `.av` schema conformance — Master §8 Layer 2 / residual **Schema oracle**.
- That "Active" means executed — it means present in repo; CI evidence is pending.
- That local tests passing means CI is green — CI evidence is pending (Master §3.1).
- That the ADR-0005 completion is cross-arch evidence — P1-8 remains open.

**Preserved line:**

> **Current-chain verdict: `NOT_EVALUATED`.**


---

## Open items (boundary)

- **P1-8** — arm64 cross-arch CI run; determinism evidence not established (Master §10).
- **ADR-0010 / Milestone 1.5** — implemented locally: `docker.av` envelope + OCI manifest 魏-label written; registry push and digest binding open (P1-9).
- **ADR-0002** — substantially implemented; wiring not evidenced (Master §3.1).

**Current-chain verdict: `NOT_EVALUATED`.**
