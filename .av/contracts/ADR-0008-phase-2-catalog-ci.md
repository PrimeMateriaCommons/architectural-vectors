<!-- s5-tensor: lambda=0.1000 irreducible=true transmission=local -->
# ADR-0008 — Phase 2: Root catalog.av, CI/CD harnesses, and present-vs-executed distinction

**Series:** `apps/.av/adr/` — package-scoped ADR series for the `.av` artifact family.
**Path:** `apps/.av/contracts/ADR-0008-phase-2-catalog-ci.md`
**Scope:** Phase 2 of the ADR-0000 roadmap — root `artifacts.av/catalog.av` indexing all PIRTM sub-folders; `tex` + `lean` + `rust` + `kappa` CI/CD harnesses present in `complex-k`, `complex-k-v2`, `prime-kuramoto`, and `spectral-operator`. All production code inside `.av/`; no production code outside.
**Status:** Proposed
**Date:** 2026-12-26
**Supersedes:** ADR-0000-AV Artifact Family & Roadmap.md (Phase 2 section only)
**Context docs:** `contracts/ADR-0000-AV Artifact Family & Roadmap.md`, `contracts/ADR-0007-phase-1-av-core.md`, `contracts/artifacts.av`, `CONSTITUTION.md` (§Source-Anchor Binding)
**Frameworks applied:** SLSA L1–L3, Reproducible Builds, NIST SSDF, SPDX/CycloneDX, ML-DSA-87 (NIST FIPS 204)

---

## Context

ADR-0000 Phase 2 is "Active": root `artifacts.av/catalog.av` indexes all PIRTM sub-folders; CI/CD harnesses (`tex` + `lean` + `rust` + `kappa`) are present in four sub-projects. Critically, "Present does not mean executed: GitHub Actions execution is not yet evidenced (Master §8 Layer 1)." This ADR formalizes that distinction and makes the catalog the production anchor for Phase 2 evidence.

## Decision

**D1. Catalog as production anchor.** `artifacts.av/catalog.av` (at `.av` root) is the canonical index of all PIRTM sub-folders and releases. Its source-anchor binding per `CONSTITUTION.md` §Source-Anchor Binding is mandatory: `.av` declares `source_path` and `source_hash == sha256(canonical(.md))`.

**D2. Present ≠ executed.** CI harnesses (`tex` + `lean` + `rust` + `kappa`) present in `complex-k`, `complex-k-v2`, `prime-kuramoto`, and `spectral-operator` are repository artifacts, not evidence of execution. No ADR may claim CI execution without a referenced CI run ID.

**D3. CI harness binding.** `lean` harnesses are bound to their `lakefile.lean` / `lakefile.toml` via content-addressed `.av` envelopes. `run-tests.sh` scripts are bound via `source_path` / `source_hash` in `.av` contracts. Any change to a harness invalidates its anchor.

**D4. Fail-closed CI gate.** CI execution results feed `gate-decide` (ADR-0007 D2). CI evidence that does not produce a signed `gate-decide` ACCEPT/HALT verdict is not production evidence.

## Consequences

### Positive
- Catalog provides a single source-of-truth index for all PIRTM sub-folders.
- Present/executed distinction prevents false claims of CI coverage.
- Source-anchor binding makes every harness change detectable.

### Negative / Trade-offs
- Catalog `"verified"` status remains manual until a consumer derives it (ADR-0007 D4).
- CI execution evidence is genuinely absent; no workaround within Phase 2.

## Verification & Acceptance Criteria

1. `artifacts.av/catalog.av` exists at `.av` root and indexes all sub-folders.
2. Each indexed entry carries `source_path` and `source_hash` per `CONSTITUTION.md` §Source-Anchor Binding.
3. `scripts/audit.sh` validates catalog entries (no missing `source`/`anchor` targets, no hash mismatches).
4. CI harness presence documented per sub-folder; no claim of execution without a CI run ID.

## The ADR's own residual register

- `pending[CI]`: GitHub Actions execution not yet evidenced (Master §8 Layer 1).
- `pending[catalog-verified]`: `"verified"` status manual until consumer-derived (ADR-0007 D4).
- `pending[cross-arch]`: Master residual P1-8.

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`.**
