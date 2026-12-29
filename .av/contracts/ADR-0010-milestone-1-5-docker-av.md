<!-- s5-tensor: lambda=0.1000 irreducible=true transmission=local -->
# ADR-0010 — Milestone 1.5: docker.av Toolchain Distribution

**Series:** `apps/.av/adr/` — package-scoped ADR series for the `.av` artifact family.
**Path:** `apps/.av/contracts/ADR-0010-milestone-1-5-docker-av.md`
**Scope:** Milestone 1.5 of the ADR-0000 roadmap — `publish = false` toolchain crates (`prime-av-parser`, `gate-decide`) distributed as a Docker/OCI image wrapped in a `docker.av` `.av` envelope. Addressed by 魏-label (`sha256:<64hex>`) of canonicalized OCI manifest; proven by SLSA proof. Install via `pirtm install --toolchain` pulls by digest pin (`@sha256:<hex>`), not mutable tag. Governing ADR for this milestone per ADR-0000: ADR-0158. All production code inside `.av/`; no production code outside.
**Status:** Proposed
**Date:** 2026-12-26
**Supersedes:** ADR-0000-AV Artifact Family & Roadmap.md (Milestone 1.5 section only)
**Context docs:** `contracts/ADR-0000-AV Artifact Family & Roadmap.md`, `contracts/ADR-0007-phase-1-av-core.md`, `Dockerfile`, `Dockerfile.av`, `docker.av`, `CONSTITUTION.md` (§av-sovereign OCI distribution)
**Frameworks applied:** OCI Distribution, Docker/OCI image, SLSA provenance, Reproducible Builds, ML-DSA-87 (NIST FIPS 204)

---

## Context

ADR-0000 Milestone 1.5 specifies a `docker.av` toolchain distribution: `publish = false` crates (`prime-av-parser`, `gate-decide`) packaged as a Docker/OCI image wrapped in a `docker.av` `.av` envelope. The image is addressed by 魏-label (`sha256:<64hex>`) of canonicalized OCI manifest, proven by SLSA proof. Installation via `pirtm install --toolchain` pulls by digest pin (`@sha256:<hex>`), not mutable tag.

## Decision

**D1. `publish = false` default.** Toolchain crates (`prime-av-parser`, `gate-decide`) are not published to public registries. Distribution is via `docker.av`-wrapped OCI image only, pulled by digest pin.

**D2. `docker.av` envelope.** The Docker/OCI image is wrapped in a `docker.av` `.av` envelope conforming to `prime/av/1`. The envelope binds `source_path` → Dockerfile/Dockerfile.av and `source_hash == sha256(canonical(.md))` per `CONSTITUTION.md` §Source-Anchor Binding.

**D3. 魏-label addressing.** The image is addressed by 魏-label = `sha256:<64hex>` of canonicalized OCI manifest. This is the `uor-addr` κ-label for the image (per ADR-0009 D1/D2). It is distinct from `anchor_kappa` unless an ADR equates them (ADR-0009 D2 preserved).

**D4. SLSA proof.** Provenance is proven by SLSA proof, bound to the image digest. SLSA provenance covers build environment, inputs, and output digest.

**D5. Digest-pin install.** `pirtm install --toolchain` pulls by `@sha256:<hex>` digest pin, never by mutable tag. Tag-based pulls are rejected by `gate-decide` (fail-closed).

**D6. Offline-first.** Distribution and verification operate offline (ML-DSA-87 local signing, per CONSTITUTION §Foundational Invariants). No remote registry endpoint is a default target.

## Consequences

### Positive
- Immutable distribution via content-addressed OCI image.
- SLSA provenance provides verifiable build attestation.
- Digest-pin install prevents supply-chain tag mutation attacks.

### Negative / Trade-offs
- `publish = false` limits external adoption; internal/CI-only distribution.
- SLSA proof generation adds build pipeline complexity.

## Verification & Acceptance Criteria

1. `docker.av` exists at `.av` root and conforms to `prime/av/1`.
2. `docker.av` declares `source_path` and `source_hash == sha256(canonical(.md))` for Dockerfile/Dockerfile.av.
3. `scripts/audit.sh` validates `docker.av` source-anchor binding (no hash mismatch).
4. `pirtm install --toolchain` accepts `@sha256:<hex>` digest pin and rejects mutable tags.
5. SLSA proof verifies against the image digest.

## The ADR's own residual register

- `pending[ADR-0158]`: Governing ADR for this milestone per ADR-0000 — ADR-0158 not yet written.
- `pending[cross-arch]`: Master residual P1-8 (amd64 vs arm64 determinism).
- `pending[registry-consumer]`: No consumer derives `docker.av` entries for gate decisions.

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`.**
