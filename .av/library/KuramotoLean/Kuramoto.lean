/- Kuramoto two-oscillator phase-difference model formalization.

Theorem statements for locking and non-locking. Proofs are `sorry`ed
(`PROOF_DEFERRED` — target: Lean 4 kernel check). The real-analysis content
(`cos`, `sin`, `π`) is axiomatized here because Lean core does not include
trigonometric functions (they live in mathlib `Real.cos`/`Real.sin`/`Real.pi`,
which is not installed in this environment).

Reference: ADR-0002 §3 Decisions D1–D8; `implementation-plan-kuramoto-tri-state.md`
Phase 3 Items 1–2 and 5. -/

/-- Abstract trigonometric functions on `Rat`. Axiomatized so the statements
type-check; the real analysis (values at `π/2`, bounds, IVT) is deferred. -/
axiom sin : Rat → Rat
axiom cos : Rat → Rat

/-- Range axiom: `sin θ` stays within [-1, 1]. Needed for non-locking: if |Δω| > 2K
then Δω/(2K) is outside the range of sin, so no θ satisfies Δθ̇(θ) = 0. -/
axiom sin_bounds (θ : Rat) : -1 ≤ sin θ ∧ sin θ ≤ 1

/-- Surjectivity axiom: every value in [-1, 1] is attained by sin. Needed for locking:
if |Δω| < 2K then Δω/(2K) ∈ (-1, 1), so ∃θ, sin θ = Δω/(2K). -/
axiom sin_surjective (y : Rat) (hy_low : -1 ≤ y) (hy_high : y ≤ 1) : ∃ (θ : Rat), sin θ = y

/-- Pythagorean identity: sin²θ + cos²θ = 1. Needed for boundary: sin θ = ±1 → cos θ = 0,
which gives the universal negation cos θ ≯ 0 at the critical points. -/
axiom sin_cos_pythagorean (θ : Rat) : sin θ * sin θ + cos θ * cos θ = 1

/-- Absolute value on `Rat` (core does not provide `Rat.abs`). -/
def abs_rat (r : Rat) : Rat := if r < 0 then -r else r

/-- Locking (`PROOF_DEFERRED`):
  ∀ K Δω, |Δω| < 2K → ∃ θ*, Δθ̇(θ*) = 0 ∧ cos(θ*) > 0,
  where Δθ̇(θ) = Δω - 2K·sin(θ). -/
theorem kuramoto_locking (K Δω : Rat) (h : abs_rat Δω < 2 * K) :
    ∃ (θ : Rat), Δω - 2 * K * sin θ = 0 ∧ cos θ > 0 := by sorry

/-- Non-locking (`PROOF_DEFERRED`):
  ∀ K Δω, |Δω| > 2K → ¬ ∃ θ*, Δθ̇(θ*) = 0,
  where Δθ̇(θ) = Δω - 2K·sin(θ). -/
theorem kuramoto_non_locking (K Δω : Rat) (h : abs_rat Δω > 2 * K) :
    ¬ ∃ (θ : Rat), Δω - 2 * K * sin θ = 0 := by sorry
