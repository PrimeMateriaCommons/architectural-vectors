<!-- s5-tensor: lambda=0.125 irreducible=true -->
---
anchor_kappa: "docs/.av/ADR-001.av"
cone:
  axioms:
    - Classical.choice
    - propext
    - Quot.sound
  scope: "adr-docs"
  verdict: "NOT_EVALUATED"
---

# ADR-001: Phase 0 — Reference Project Scaffold

**Status:** Proposed  
**Source:** [Blue Team Mathlib Evaluation.md](./Blue%20Team%20Mathlib%20Evaluation.md) (Phase 0)  
**Date:** 2026-12-15

## Context

The Blue-Team Mathlib Evaluation Model independently validates the zero-mathlib Kuramoto theory's axioms by building a reference implementation in Lean 4 + Mathlib. Before any axiom or theorem validation can occur, a reproducible, pinned Mathlib project must exist so that the Trusted Computing Base (TCB) and dependency provenance are explicit.

## Decision

Scaffold `reference/kuramoto-mathlib/` as a standalone Lean 4 project with a pinned Mathlib dependency (never `latest`), matching `lean-toolchain`, and an explicit TCB declaration in its `README.md`.

### Deliverables

- `reference/kuramoto-mathlib/` — Lean 4 project with `lakefile.lean` and Mathlib dependency at a pinned commit
- `reference/kuramoto-mathlib/lakefile.lean` — pins the exact Mathlib commit (the pin is the provenance)
- `reference/kuramoto-mathlib/lean-toolchain` — Lean version matching Mathlib's requirement
- `reference/kuramoto-mathlib/README.md` — declares the theory's TCB: Lean version, Mathlib commit, and Mathlib's axioms (`Classical.choice`, `propext`, `Quot.sound`)

## Completion Criteria

- [ ] `reference/kuramoto-mathlib/` exists with `lakefile.lean`, `lean-toolchain`, and `README.md`.
- [ ] `lakefile.lean` pins a specific Mathlib commit hash (not `latest` or an unpinned branch).
- [ ] `README.md` explicitly records the Lean version, pinned Mathlib commit, and Mathlib's standard axioms (`Classical.choice`, `propext`, `Quot.sound`).
- [ ] `lake exe cache get` populates the Mathlib cache without error.
- [ ] `lake build` succeeds cleanly.
- [ ] A smoke theorem using `Real.sin` compiles in the project without `sorry`.
