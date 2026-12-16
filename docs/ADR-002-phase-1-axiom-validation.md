<!-- s5-tensor: lambda=0.1277 irreducible=true -->
---
anchor_kappa: "docs/.av/ADR-002.av"
cone:
  axioms:
    - Classical.choice
    - propext
    - Quot.sound
  scope: "adr-docs"
  verdict: "NOT_EVALUATED"
---

# ADR-002: Phase 1 — Axiom Validation (Blue Team Core)

**Status:** Proposed  
**Source:** [Blue Team Mathlib Evaluation.md](./Blue%20Team%20Mathlib%20Evaluation.md) (Phase 1)  
**Depends On:** [ADR-001](./ADR-001-phase-0-reference-project-scaffold.md)  
**Date:** 2026-12-15

## Context

The zero-mathlib Kuramoto theory (Red team, `KuramotoLean/Kuramoto.lean`) declares axioms about `sin`, `cos`, and `pi`. If any of those axioms are unsatisfiable in real analysis, the Red theory is unsound. The Blue team must validate each Red axiom by proving its corresponding theorem from Mathlib's `Real.sin`, `Real.cos`, and `Real.pi`.

## Decision

Implement one Blue theorem per Red axiom in `KuramotoMathlib/Axioms.lean`, maintain an explicit mapping in `KuramotoMathlib/AxiomMap.lean`, and record each theorem's axiom cone via `#print axioms`. Explicitly support "axiom refuted" as a first-class outcome if Mathlib does not satisfy a Red axiom.

### Axiom Mapping

| Red axiom | Blue theorem | Mathlib source |
|---|---|---|
| `sin_range : ∀ x, -1 ≤ sin x ∧ sin x ≤ 1` | `Real.abs_sin_le_one` | `Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic` |
| `sin_surjective : ∀ y, -1 ≤ y ∧ y ≤ 1 → ∃ x, sin x = y` | IVT over `[-π/2, π/2]` from `Real.continuous_sin` | `Mathlib.Topology.Order.IntermediateValue` |
| `sin_sq_cos_sq : ∀ x, sin x ^ 2 + cos x ^ 2 = 1` | `Real.sin_sq_add_cos_sq` | `Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic` |
| `pi_exists` (if declared) | `Real.pi` properties | `Real.pi_pos`, `Real.sin_pi` |

### Deliverables

- `KuramotoMathlib/Axioms.lean` — one theorem per Red axiom, proved from Mathlib
- `KuramotoMathlib/AxiomMap.lean` — table mapping each Red axiom name to its Blue theorem name and Mathlib source path
- `#print axioms` output recorded for every Blue theorem (expected cone: subset of `Classical.choice`, `propext`, `Quot.sound`)

## Completion Criteria

- [ ] Every Red axiom in `KuramotoLean/Kuramoto.lean` has a corresponding Blue theorem in `KuramotoMathlib/Axioms.lean`, proved with no `sorry`.
- [ ] `KuramotoMathlib/AxiomMap.lean` maps every Red axiom name to its Blue theorem name and Mathlib source path.
- [ ] `#print axioms` is recorded for every Blue theorem, and each cone is a subset of Mathlib's declared axioms (`Classical.choice`, `propext`, `Quot.sound`) with no unexpected axioms or `sorryAx`.
- [ ] Any Red axiom that has no Blue counterpart (cannot be satisfied by `Real.sin`/`Real.cos`/`Real.pi`) is explicitly recorded as **axiom refuted**, flagging the Red theory for revision.
