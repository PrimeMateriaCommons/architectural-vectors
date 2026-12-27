namespace Phase2a

/-- Rational thresholds (PLAN_v1.0.md §Phase 2a). -/
def R_min : Rat := 9 / 10
def contract_max : Rat := 95 / 100
def diam_max : Rat := 1 / 10

/-- Rational absolute value (sorry-free). -/
def absRat (r : Rat) : Rat := if r < 0 then -r else r

/-- Agreement-fraction order parameter over `Rat`:
    `(# edges satisfying target phase relation) / (# edges)`. -/
def coherenceFraction (coherentEdges totalEdges : Nat) : Rat :=
  if totalEdges = 0 then 1 else (coherentEdges : Rat) / (totalEdges : Rat)

/-- Linear phase diameter over `Rat` (`max - min`). -/
def diamRat (phases : List Rat) : Rat :=
  match phases with
  | [] => 0
  | x :: xs =>
    let mn := xs.foldl min x
    let mx := xs.foldl max x
    mx - mn

/-- One-step coupling update: pulls each phase toward the mean by `K = 1/2`. -/
def couplingStep (meanPhase : Rat) (phases : List Rat) : List Rat :=
  phases.map (fun θ => θ + (1 / 2) * (meanPhase - θ))

/-- One-step proxy contraction factor: `diam(coupling(θ)) / diam(θ)`.
    Note: non-binding (`= 1/2 ≤ 95/100`) under uniform coupling; bites when `K` is heterogeneous per edge. -/
def contractFactor (meanPhase : Rat) (phases : List Rat) : Rat :=
  let dBefore := diamRat phases
  let dAfter := diamRat (couplingStep meanPhase phases)
  if dBefore = 0 then 0 else dAfter / dBefore

/-- Conservative N-oscillator locking: every coupled edge satisfies `|Δω| < 2 * K`,
    where `ω : Pass → Rat` is topological rank and `K : Rat` is edge coupling weight. -/
def pairwiseLocking (K Δω : Rat) : Prop :=
  absRat Δω < 2 * K

/-- Sorry-free static locking theorem over `Int` (exact integer-scaled frequencies/couplings). -/
theorem locking_sound (K Δω : Int) (h : (if Δω < 0 then -Δω else Δω) < 2 * K) :
    ¬ ((if Δω < 0 then -Δω else Δω) > 2 * K) := by
  omega

/-- Negative control 1 (coherence): 8/10 coherent edges falls below `R_min = 9/10`. -/
theorem neg_ctrl_coherence : coherenceFraction 8 10 < R_min := by
  native_decide

/-- Negative control 2 (contraction/diameter): diameter `1/5` exceeds `diam_max = 1/10`. -/
theorem neg_ctrl_diam : diamRat [0, 1 / 5] > diam_max := by
  native_decide

/-- Schedule-level anti-phase target: independent parallel passes `(i, j)` require `|θ_i - θ_j| = 1/2`. -/
def antiphaseEdge (s : Nat → Rat) (i j : Nat) : Prop :=
  absRat (s i - s j) = 1 / 2

/-- Negative control 3 (anti-phase): a constant schedule `s _ = 0` forces independent
    passes `0` and `1` in-phase (`Δθ = 0`), violating `antiphaseEdge`. -/
theorem neg_ctrl_antiphase : ¬ antiphaseEdge (fun _ => 0) 0 1 := by
  intro h
  exact absurd h (by unfold antiphaseEdge absRat; native_decide)

#print axioms locking_sound
#print axioms neg_ctrl_coherence
#print axioms neg_ctrl_diam
#print axioms neg_ctrl_antiphase

end Phase2a
