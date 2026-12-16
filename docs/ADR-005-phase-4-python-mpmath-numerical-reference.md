<!-- s5-tensor: lambda=0.1316 irreducible=true -->
---
anchor_kappa: "docs/.av/ADR-005.av"
cone:
  axioms:
    - Classical.choice
    - propext
    - Quot.sound
  scope: "adr-docs"
  verdict: "NOT_EVALUATED"
---

# ADR-005: Phase 4 — Python + mpmath (Numerical Reference)

**Status:** Proposed  
**Source:** [Blue Team Mathlib Evaluation.md](./Blue%20Team%20Mathlib%20Evaluation.md) (Phase 4)  
**Date:** 2026-12-15

## Context

Both Lean (formal) and Rust (fixed-point) can agree with each other yet still suffer from precision or evaluation issues at extreme values. An arbitrary-precision numerical reference in Python using `mpmath` provides independent numerical evidence (a third verification kind) to evaluate the same claims on the same inputs.

## Decision

Build `reference/kuramoto-python/` using `mpmath` configured at `mp.dps = 50` (50 decimal digits of precision, well above Lean/Rust fixed-point) to evaluate `Δω - 2K * sin(θ*)` and the sign of `cos(θ*)` across all test inputs, and classify any disagreement with Lean or Rust.

### Deliverables

- `reference/kuramoto-python/` — `mpmath`-based numerical evaluation package
- Test harness running all corpus inputs `(K, Δω)` at `mp.dps = 50`, evaluating `Δω - 2K * sin(θ*)` and checking the sign of `cos(θ*)`, and recording results

## Completion Criteria

- [ ] `reference/kuramoto-python/` runs with `mp.dps = 50` on all test inputs.
- [ ] For every test input, `mpmath` computes the same signs as Lean and Rust, OR any disagreement is explicitly classified into one of:
  - (a) `mpmath` precision issue,
  - (b) Rust fixed-point precision issue, or
  - (c) real bug in the theorem.
- [ ] Documentation explicitly notes that `mpmath` provides numerical evidence (capable of falsification, not universal proof).
