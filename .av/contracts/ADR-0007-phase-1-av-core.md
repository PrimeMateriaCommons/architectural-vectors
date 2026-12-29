<!-- s5-tensor: lambda=0.1000 irreducible=true transmission=local -->
# ADR-0007 — Phase 1: prime-av-parser, prime-av-lockfile, prime-av-transport, gate-decide

**Series:** `apps/.av/adr/` — package-scoped ADR series for the `.av` artifact family.
**Path:** `apps/.av/contracts/ADR-0007-phase-1-av-core.md`
**Scope:** Phase 1 of the ADR-0000 roadmap — the four core `.av` runtime components: `prime-av-parser`, `prime-av-lockfile`, `prime-av-transport`, `gate-decide`. All production code lives inside `apps/.av/library/` (crates) and `apps/.av/scripts/` (gates). No production code outside `.av/`.
**Status:** Proposed
**Date:** 2026-12-26
**Supersedes:** ADR-0000-AV Artifact Family & Roadmap.md (Phase 1 section only — local implementation claims now formalized as an ADR)
**Context docs:** `contracts/ADR-0000-AV Artifact Family & Roadmap.md`, `contracts/ADR-0001-s0-contract-rendering-as-production-adr.md`, `CONSTITUTION.md` (§Runtime Library table), `library/manifest.json`
**Frameworks applied:** SLSA L1–L2, Reproducible Builds, NIST SSDF, in-toto Statement v1, SPDX/CycloneDX, ML-DSA-87 (NIST FIPS 204)

---

## Context

ADR-0000 establishes the `.av` architecture: parser, pin, transport, gate, catalog. Phase 1 claims these four components are "Implemented locally; CI evidence pending." This ADR elevates those local implementation claims into production-grade, auditable ADRs that downstream phases (S1–S9) can depend on without re-litigating assumptions.

Per `CONSTITUTION.md`, the Runtime Library table binds each component to a source path:
- `prime-av-parser` → `crates/prime-av-parser`
- `prime-av-lockfile` → `crates/prime-av-lockfile`
- `prime-av-transport` → `crates/prime-av-transport`
- `gate-decide` → `crates/gate-decide`

All source-anchor bindings (`.md` ↔ `.av`) apply: `.av` declares `source_path` and `source_hash == sha256(canonical(.md))`.

## Decision

**D1. Component-to-source binding.** The four Phase 1 components are bound to their crate directories per `CONSTITUTION.md` §Runtime Library. `library/manifest.json` is the source-of-truth registry; any source-path change requires a manifest diff and a new `.av` anchor.

**D2. `gate-decide` exit-code contract.** `gate-decide` implements deterministic `ACCEPT` (exit 0) / `HALT` (exit 1). Exit codes 2 (usage error), 3, and 4 are reserved but not implemented per ADR-0069. No other exit codes may be emitted. `gate-decide` enforces fail-closed semantics: missing keys, invalid signatures, or non-contractive tensors (`||G||_1 >= 1`) halt execution.

**D3. `av.lock` vs. `manifest.json` separation.** `av.lock` binds `.av` inputs (`av.toml`) to immutable cryptographic digests. `manifest.json` binds toolchain/environment/artifacts. They are distinct artifacts (Master §4.1); one does not substitute for the other.

**D4. Catalog `"verified"` status.** Root `artifacts.av/catalog.av` may mark entries `"verified"` only after a consumer derives the mark (Master §8, ADR-0069). Manual marks are provisional.

**D5. Local-first signing.** Default signing and verification use ML-DSA-87 (NIST FIPS 204) and operate offline. No remote endpoints are default targets.

## Consequences

### Positive
- Every `.av` contract has a machine-checkable source-anchor bind.
- `gate-decide` provides a deterministic ACCEPT/HALT boundary for CI/CD.
- `av.lock` and `manifest.json` remain distinct, preventing pin conflation.

### Negative / Trade-offs
- Phase 1 remains "local only" until CI execution evidences the components (ADR-0008 addresses CI).
- `gate-decide` exit codes 3/4 reserved but unimplemented; callers must treat unknown codes as HALT.

## Verification & Acceptance Criteria

1. `cargo build --locked` succeeds for all four crates inside `apps/.av/library/` with `--network=none`.
2. `scripts/audit.sh` passes (40 manifest entries, 19 components, verdict schema pass).
3. `gate-decide` returns exit 0 for valid `.av` input, exit 1 for invalid/missing signature.
4. Source-anchor hashes in all `.av` files match `sha256(canonical(.md))` per `scripts/audit.sh`.

## The ADR's own residual register

- `pending[CI]`: CI execution evidence for Phase 1 components is pending (deferred to ADR-0008 Phase 2).
- `pending[cross-arch]`: Cross-arch determinism (amd64 vs arm64) — Master residual P1-8.
- `pending[schema]`: Independent `.av` schema conformance — Master §8 Layer 2 / residual Schema oracle.

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`.**
