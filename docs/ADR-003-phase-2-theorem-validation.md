<!-- s5-tensor: lambda=0.1304 irreducible=true -->
---
anchor_kappa: "docs/.av/ADR-003.av"
cone:
  axioms:
    - Classical.choice
    - propext
    - Quot.sound
  scope: "adr-docs"
  verdict: "NOT_EVALUATED"
---

# ADR-003: Phase 2 — Theorem Validation

**Status:** Proposed  
**Source:** [Blue Team Mathlib Evaluation.md](./Blue%20Team%20Mathlib%20Evaluation.md) (Phase 2)  
**Depends On:** [ADR-002](./ADR-002-phase-1-axiom-validation.md)  
**Date:** 2026-12-15

## Context

Validating axioms in isolation is not enough; the Blue team must also prove the same three core Kuramoto claims using `Real.sin` and `Real.cos` over `ℝ` and record the structural correspondence to the Red theorems over `Rat`. Because `sin : Rat → Rat` and `Real.sin : ℝ → ℝ` operate on different types, validation means showing that the Red theorems' interface is satisfied by the concrete `Real.sin` instance.

## Decision

Prove all three Kuramoto theorems in `KuramotoMathlib/Kuramoto.lean` using `Real.sin`/`Real.cos` with universal quantifiers (`∀`-general, not `rfl` on constants), record each theorem's axiom cone, and document the Red-to-Blue correspondence (including the `Rat → ℝ` type translation) in `KuramotoMathlib/Correspondence.lean`.

### Theorem Mapping

| Red theorem | Blue theorem |
|---|---|
| `kuramoto_locking`: `∀ K Δω : Rat, K > 0 → \|Δω\| < 2K → ∃ θ, Δω - 2K·sin θ = 0 ∧ cos θ > 0` | `∀ K Δω : ℝ, K > 0 → \|Δω\| < 2K → ∃ θ, Δω - 2K·Real.sin θ = 0 ∧ Real.cos θ > 0` |
| `kuramoto_non_locking`: same with `>` and `¬∃` | same with `Real.sin` |
| Boundary refutation: at `Δω = 2K`, `¬∃ θ, Δω - 2K·sin θ = 0 ∧ cos θ > 0` | same with `Real.sin` |

### Deliverables

- `KuramotoMathlib/Kuramoto.lean` — three Blue theorems, proved with no `sorry`
- `#print axioms` cone recorded per theorem (expected: Mathlib axioms only)
- `KuramotoMathlib/Correspondence.lean` — mapping from Red theorem name to Blue theorem name, structural equivalence notes, and `Rat → ℝ` type translation

## Completion Criteria

- [ ] All three Blue theorems (`kuramoto_locking`, `kuramoto_non_locking`, and boundary refutation) are proved in `KuramotoMathlib/Kuramoto.lean` with no `sorry`.
- [ ] Blue theorem statements are `∀`-general (not `rfl` on concrete constants).
- [ ] `#print axioms` for each theorem contains only Mathlib's standard axioms (no `sorryAx`).
- [ ] `KuramotoMathlib/Correspondence.lean` records the axiom-to-theorem mapping, theorem-to-theorem mapping, structural identity, and `Rat → ℝ` type translation.
