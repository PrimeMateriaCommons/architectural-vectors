<!-- s5-tensor: lambda=0.1000 irreducible=true transmission=local -->
# ADR-0001 — S0 Contract Rendering as Production-Grade ADR

**Series:** `apps/`-scoped series. The ΞNFORCEMENT series has its own ADR-0001 (release/activation); this is not a collision — the path is the scope declaration.
**Path:** `apps/.av/adr/` is package-scoped (Reading 1): `apps/` is a separate `.av/` package. S7's `SOURCES.toml` must include `apps/.av/adr/*.md#residuals`; if it does not, S7d's UNAUDITED check flags `apps/.av/adr/` as an unaudited residual source. This is a finding, not a defect.
**Scope:** This ADR documents the contract-rendering discipline; S0 is the concrete instance; S1–S9 are referenced, not duplicated. It is not S0-specific.
**Status:** Hand-written — the first artifact in the ADR category, written before the ADR-rendering contract exists. Residual: the ADR is hand-written; ADR-rendering is not yet established. It is not rendered from an S0 contract.
**Date:** 2026-12-11
**Supersedes:** prior S0 expansion
**Context docs:** `contracts/Phase S0 Contract Rendering.md`, `contracts/Repo Sealing Plan.md`
**Frameworks applied:** SLSA, in-toto, Sigstore, NIST SSDF, OpenSSF Scorecard, Reproducible Builds, SPDX/CycloneDX

---

## Context

The repo sealing plan (S0–S8) requires a baseline pipeline audit before any
phase can claim progress. S0 is specified as a *contract* — not a plan — that
renders to an audit script, a baseline file, a CI job, and docs. The question
this ADR answers: how does S0, as a contract, get elevated into a
production-grade, auditable, industry-aligned artifact that downstream phases
(S1–S8) can depend on without re-litigating its assumptions?

Industry best practice (SLSA L3 provenance, in-toto Statement v1, NIST SSDF
Prepare/Protect/Produce/Respond, Reproducible Builds, SPDX) demands that every
claim be either tested or declared, content-addressed, reproducible, and
preserving the `NOT_EVALUATED` verdict until a Phase 7 package is evaluated
under an authority.

## Decision

1. **Treat the S0 contract as the first ADR of the sealing program.** It is
   the spec the rendering satisfies; the rendering is the artifact.
2. **Adopt the six-field audit schema verbatim** (`job`, `path_read`,
   `assertion`, `instance`, `name_matches_assertion`, `status`+blocker/skip/fixable)
   as the canonical row shape for every downstream phase's evidence.
3. **Cone-instance classification is load-bearing.** Every job is tagged with
   exactly one of `lean4` / `kuramoto` / `sqd` / `cursor` / `tensor` /
   `canonical` / `attestation` / `mixed` / `none`. `mixed` is never used to
   avoid naming a failing instance.
4. **`undefined` is a first-class fifth status** (distinct from `blocked`),
   reserved for jobs that do not exist yet (`just test-full`, typewriter
   contract). It is a finding, not a failure.
5. **Path classification drives S6.** Every `path_read` is classed
   `av_native` / `legacy-in-tree` / `external-path` / `service`. The
   `legacy-in-tree` rows are S6's work list.
6. **Typewriter audit is a real sub-table.** If the typewriter does not exist,
   S0's contract is its specification; S0 does not build it.
7. **Content addressing.** Output `docs/ci-audit/S0-BASELINE.md` is hashed
   `sha256:` and recorded in the commit message plus a companion file.
8. **Re-runnability.** The audit runs on every PR and diffs against the
   baseline; the diff is posted as a PR comment.
9. **`NOT_EVALUATED` is preserved.** No phase advances the chain verdict.

## Consequences

- Every S1 action traces to an S0 row (handoff table in S0 §11). No S1
  action exists without an S0 row it resolves.
- Overclaims (e.g. `lean SQD.lean` named for proofs but only compiles with 4
  sorries) are catalogued, not silently fixed.
- Fix-while-auditing is forbidden; measurement only.
- Residuals are CI states, not docs files (plan invariant 5).

## Compliance mapping (industry frameworks)

| Framework | S0 usage |
|---|---|
| SLSA L1–L2 | Provenance of the audit script itself (versioned, checked in, tested against a sample) |
| in-toto | Attestation of renderings reserved for S2; S0 defines the subject (baseline file hash) |
| NIST SSDF (Prepare) | Enumerate jobs, paths, assertions before producing anything |
| OpenSSF Scorecard | Posture baseline deferred to S1; S0 supplies the job inventory Scorecard will read |
| Reproducible Builds | Deterministic script: same tree → same output, content-addressed |
| SPDX/CycloneDX | SBOM deferred to S1; S0 classifies external paths that feed it |

## Acceptance criteria (binary)

S0.1–S0.7 as defined in `contracts/Phase S0 Contract Rendering.md` §12.

## Out of scope

- Building the typewriter (S0 specifies; does not build).
- Fixing blockers (S1).
- Advancing `NOT_EVALUATED` (never).

## The ADR's own residual register

The ADR's existence does not close any residual. It documents the contract; it does not seal a joint. The `pending[governance]`, `pending[decision]`, and `pending[external-system]` residuals remain pending. The chain verdict remains `NOT_EVALUATED`.

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`.**