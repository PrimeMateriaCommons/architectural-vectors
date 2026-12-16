<!-- s5-tensor: lambda=0.1132 irreducible=true -->
---
anchor_kappa: "docs/.av/ADR-006.av"
cone:
  axioms:
    - Classical.choice
    - propext
    - Quot.sound
  scope: "adr-docs"
  verdict: "NOT_EVALUATED"
---

# ADR-006: Phase 5 — The Triangulation Harness

**Status:** Proposed  
**Source:** [Blue Team Mathlib Evaluation.md](./Blue%20Team%20Mathlib%20Evaluation.md) (Phase 5)  
**Depends On:** [ADR-003](./ADR-003-phase-2-theorem-validation.md), [ADR-004](./ADR-004-phase-3-rust-kani-operational-implementation.md), [ADR-005](./ADR-005-phase-4-python-mpmath-numerical-reference.md)  
**Date:** 2026-12-15

## Context

The four systems—Lean Red (zero-mathlib), Lean Blue (Mathlib), Rust + Kani, and Python + mpmath—must be exercised on a shared test corpus that stresses boundary conditions (`Δω = 2K`), near-boundary margins (`ε`), large/small magnitudes, and invalid preconditions (`K ≤ 0`). Disagreements are expected at system limits and must be systematically caught and classified.

## Decision

Create a triangulation harness in `reference/triangulation/` that executes all four systems on the shared test corpus, records the comparison matrix, and classifies every disagreement using the referee rules.

### Shared Test Corpus

- Trivial locked (`K = 1, Δω = 0`) → locking
- Locked interior (`K = 1, Δω = 1`) → locking
- Near-boundary locked (`K = 1, Δω = 2 - ε`) → locking
- Boundary (`K = 1, Δω = 2`) → boundary refutation (`¬∃θ*, cos > 0`)
- Near-boundary non-locked (`K = 1, Δω = 2 + ε`) → non-locking
- Far non-locked (`K = 1, Δω = 3`) → non-locking
- `K = 0` (`K = 0, Δω = 1`) → invalid (precondition `K > 0` fails)
- Negative `K` (`K = -1, Δω = 1`) → invalid (precondition fails)
- Large values (`K = 10^6, Δω = 10^6`) → locking (if `Δω < 2K`)
- Small `K` (`K = 10^-6, Δω = 10^-6`) → locking (if `Δω < 2K`)

*(System-specific `ε`: `10^-100` for exact Lean, `10^-6` for Rust fixed-point, `10^-50` for mpmath.)*

### Deliverables

- `reference/triangulation/test_matrix.py` — harness running all four systems on the corpus
- `reference/triangulation/results.json` — comparison matrix output
- `reference/triangulation/classification.md` — every disagreement classified with the referee's verdict (numerical precision, implementation bug, proof error, or axiom unsoundness)

## Completion Criteria

- [ ] `reference/triangulation/test_matrix.py` runs all 10 test corpus cases through all four systems (Lean Red, Lean Blue, Rust + Kani, Python + mpmath).
- [ ] `reference/triangulation/results.json` captures the full comparison matrix.
- [ ] Every disagreement in `reference/triangulation/classification.md` is classified as one of: numerical precision, implementation bug, proof error, or axiom unsoundness.
- [ ] Zero disagreements are left unclassified.
