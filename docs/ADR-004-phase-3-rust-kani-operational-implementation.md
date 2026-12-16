<!-- s5-tensor: lambda=0.122 irreducible=true -->
---
anchor_kappa: "docs/.av/ADR-004.av"
cone:
  axioms:
    - Classical.choice
    - propext
    - Quot.sound
  scope: "adr-docs"
  verdict: "NOT_EVALUATED"
---

# ADR-004: Phase 3 — Rust + Kani (Operational Implementation)

**Status:** Proposed  
**Source:** [Blue Team Mathlib Evaluation.md](./Blue%20Team%20Mathlib%20Evaluation.md) (Phase 3)  
**Date:** 2026-12-15

## Context

Formal proofs in Lean (Red and Blue) do not guarantee that the operational Rust fixed-point implementation (`crates/sqd`, with `SCALE = 1_000_000` and `i64` arithmetic) is free of overflow, panics, or boundary miscomputations. Bounded Model Checking (BMC) with Kani is needed to verify the Rust implementation over its declared bounded input domain, complementing the existing differential fuzzer.

## Decision

Add Kani proof harnesses in `crates/sqd/tests/kani_boundary.rs` using `#[kani::proof]` and `kani::assume` for the declared `i64` domain bounds, and record both the Kani verification results and the bounded-vs-unbounded asymmetry relative to Lean.

### Deliverables

- `crates/sqd/tests/kani_boundary.rs` containing four `#[kani::proof]` harnesses:
  - `proof_boundary_predicate_no_overflow` — boundary predicate `i64` arithmetic with `SCALE = 1_000_000` does not overflow on the declared range
  - `proof_boundary_predicate_correct` — predicate returns the same boolean as the spec for the bounded input domain
  - `proof_interval_ops_no_overflow` — interval arithmetic operations do not overflow
  - `proof_no_panic` — no `unwrap`/`expect`/panic on the declared input domain
- Kani output showing `SUCCESS` per proof with the unwind bound declared
- Explicit record of the declared bounded domain (e.g., `i64` in `[-2^40, 2^40]` scaled by `SCALE`) and the asymmetry between Lean (`∀`-general over `Rat`) and Kani (bounded `i64`)

## Completion Criteria

- [ ] `crates/sqd/tests/kani_boundary.rs` implements all four Kani proofs with `kani::assume` enforcing the declared domain bounds.
- [ ] All four Kani proofs report `SUCCESS` with their unwind bounds declared.
- [ ] The bounded input domain is explicitly stated and matches the declared range of valid inputs.
- [ ] Documentation explicitly records that Kani validates bounded `i64` inputs only, while unbounded empirical breadth is covered by the differential fuzzer (1M+ cases).
