<!-- s5-tensor: lambda=0.1000 irreducible=true transmission=local -->
# ADR-0009 — Phase 3: uor-addr content-addressing and kappa-registry publication

**Series:** `apps/.av/adr/` — package-scoped ADR series for the `.av` artifact family.
**Path:** `apps/.av/contracts/ADR-0009-phase-3-uor-kappa.md`
**Scope:** Phase 3 of the ADR-0000 roadmap — optional `uor-addr` content-addressing (`sha256:<64hex>`) and `kappa-registry` publication for all `.av` release artifacts. All production code inside `.av/`; no production code outside.
**Status:** Proposed
**Date:** 2026-12-26
**Supersedes:** ADR-0000-AV Artifact Family & Roadmap.md (Phase 3 section only)
**Context docs:** `contracts/ADR-0000-AV Artifact Family & Roadmap.md`, `contracts/ADR-0008-phase-2-catalog-ci.md`, `CONSTITUTION.md` (§Foundational Invariants, §Runtime Library), `kappa/` directory
**Frameworks applied:** Content-Addressable Storage, ML-DSA-87 (NIST FIPS 204), OCI Distribution, Reproducible Builds, SLSA

---

## Context

ADR-0000 Phase 3 is "Planned": optional `uor-addr` content-addressing (`sha256:<64hex>`) and `kappa-registry` publication for all `.av` release artifacts. A critical addressing note: the `uor-addr` κ-label is distinct from the Copy Machine `anchor_kappa` fixed-point stamp unless an ADR equates them (Master §4.1). This ADR establishes the `uor-addr` scheme without equating it to `anchor_kappa`.

## Decision

**D1. `uor-addr` scheme.** `.av` release artifacts are content-addressed as `sha256:<64hex>` where the hash is over canonicalized artifact bytes (RFC 8785 JCS JSON where applicable). The prefix `sha256:` is mandatory; bare hex without prefix is not a valid `uor-addr`.

**D2. `uor-addr` ≠ `anchor_kappa`.** The `uor-addr` κ-label for content addressing is distinct from the Copy Machine's `anchor_kappa` fixed-point stamp (Master §4.1). No ADR in this series equates them. Any future ADR claiming equivalence must explicitly override D2.

**D3. `kappa-registry` publication.** The `kappa/` directory at `.av` root is the local `kappa-registry`. Publication means registering a `uor-addr` → artifact mapping in `kappa/`. Registry entries are themselves `.av`-enveloped and signed with ML-DSA-87.

**D4. Optional adoption.** `uor-addr` / `kappa-registry` is optional per ADR-0000 Phase 3. `.av` artifacts without a `uor-addr` remain valid; they simply are not registered.

**D5. Local-first registry.** `kappa-registry` publication operates offline (ML-DSA-87 local signing, per CONSTITUTION §Foundational Invariants). No remote registry endpoint is a default target.

## Consequences

### Positive
- Content-addressed `.av` artifacts are immutable by construction.
- `kappa-registry` provides a verifiable index of release artifacts.
- Distinction from `anchor_kappa` prevents conflation of two separate addressing schemes.

### Negative / Trade-offs
- Optional adoption means not all `.av` artifacts are registry-indexed.
- Registry entries add signing overhead per release.

## Verification & Acceptance Criteria

1. `kappa/` directory exists at `.av` root.
2. Any registered `uor-addr` in `kappa/` resolves to an artifact whose `sha256` matches the registered hex.
3. Registry `.av` entries carry ML-DSA-87 signatures verifiable offline.
4. No `.av` contract in this series equates `uor-addr` with `anchor_kappa` without explicit override of D2.

## The ADR's own residual register

- `pending[equivalence]`: `uor-addr` vs `anchor_kappa` equivalence — open question in Master §4.1.
- `pending[cross-arch]`: Master residual P1-8.
- `pending[registry-consumer]`: No consumer yet derives `kappa-registry` entries for gate decisions.

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`.**
