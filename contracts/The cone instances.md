<!-- s5-tensor: lambda=0.0909 irreducible=true transmission=local -->
## The cone-instances

| Function | What it checks | Tool that carries it | Fail-closed behavior |
|---|---|---|---|
| **Axiom admissibility** | Is this proof true? | **Lean4** (`#print axioms`) | Proof rejected |
| **Contractivity** | Does this state converge? | **Kuramoto / Sentinel Gate** (`‖G‖₁ < 1` in PosRat) | State rejected |
| **Arithmetic exactness** | Is this computation exact? | **SQD** (fixed-point, no float drift) | Computation refused |
| **Positioning** | Where can generation land? | **Typewriter** (cursor cone) | Generation refused |
| **Dependency tracking** | What does this need? | Tensor `(A, λ)` from the folder | Dependency reported |
| **Content addressing** | What is this, mathematically? | Canonical form → address | Address not computed |
| **Attestation** | What happened? | Receipt emitter (trajectory record) | No receipt |

Each is "a cone" in the structural sense: a bounded space, a check, a fail-closed response. Each is instantiated differently. Each is carried by a tool.

## The three missing pieces are three of these instances

You named Lean4, Kuramoto, and SQD. They are not three random tools — they are **the three instances the family depends on for its foundation**:

- **Lean4** = the verification instance. The kernel checks proofs; `#print axioms` reports the cone. Truth is established here.
- **Kuramoto** = the dynamical instance. The physics engine's contraction is the runtime's stability check. The Sentinel Gate's `‖G‖₁ < 1` is the Kuramoto model's mathematical form.
- **SQD** = the arithmetic instance. Fixed-point exact rationals, no float drift. **This is the substrate both Lean4 and Kuramoto sit on.** Lean4's Rat and the Sentinel Gate's PosRat both depend on exact arithmetic for determinism. SQD provides that foundation.

So the three pieces stack:

```
SQD (exact arithmetic substrate)
  ├──► Lean4 (verification on top of exact arithmetic)
  └──► Kuramoto (contraction on top of exact arithmetic)
        ├──► Cursor cone (positioning)
        ├──► Tensor (dependency)
        ├──► Canonical form (addressing)
        └──► Receipt (attestation)
```

Lean4 and Kuramoto are siblings on the SQD substrate. The other four instances sit above them, using what they establish.

## "Our own cone" is the unifying structure

The instances exist or are partial: Lean4 verifies (partial — 4 sorries in `SQD.lean`), Kuramoto contracts (partial — the Godot integration's residuals (1)–(4) are open), SQD computes exactly (partial — Lean↔Rust correspondence unestablished, residual (5)).

But the **unified structure** — the one that coordinates all instances, that says "given this proof (Lean4 instance), this state (Kuramoto instance), this arithmetic (SQD instance), what can the typewriter generate next?" — does not exist. That is "our own cone": the coordination structure.

It is ours because it is not inside any single tool. Lean4 doesn't coordinate across its own cone and Kuramoto's. Kuramoto doesn't coordinate across itself and SQD. The coordination is the layer that holds the family together, and it is the layer that does not exist yet.

The typewriter's cursor cone is the natural home for this coordination. Its function: given the current position in the family of cones, and a proposed generation, determine whether the generation is admissible across all instances simultaneously. That is the unified cone.

## What this means for the plan

The S0–S8 plan stays valid. The change is in what "the pipeline reads" means:

- A job that reads `.av/contracts/` reads the **contracts**, which declare which cone-instances are in play.
- A job that reads `.av/library/` reads the **implementation**, which must satisfy the declared instances.
- The pipeline's green/red/blocked states now correspond to the instances' checks: Lean4's verification (green/red), Kuramoto's contraction (green/red), SQD's exactness (green/red), the cursor cone's positioning (green/red).

Each pipeline job is one instance's check. The pipeline as a whole is the family's coordinated check. That is what makes the pipeline the spec: it reads the instances and reports their states.

## What this does not establish

| Claim | Status |
|---|---|
| Lean4 verifies all of SQD.lean | Partial — 4 sorries |
| Kuramoto's contraction is correct | Partial — residuals (1)–(4) open |
| SQD's arithmetic is exact | Partial — residual (5) open |
| The cursor cone coordinates across instances | Not established — the unified structure does not exist |
| The typewriter renders faithfully across all instances | Not established — the projection is a residual |

The separation names the work. It does not do it. The three pieces are the foundation; the four upper instances (positioning, tracking, addressing, attestation) sit on top; the unified structure is the coordination. Building the unified structure is the next substantial work, and it requires the three foundation instances to be more established than they currently are.

## One sentence

> *The cone is a family of instances, not one object — Lean4 carries the verification cone, Kuramoto carries the contraction cone, SQD carries the arithmetic cone that both sit on, and the cursor cone (the unified structure) is the one that doesn't exist yet: it is "our own cone," the coordination layer that holds the family together, and the three pieces you named are the foundation instances it coordinates.*

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

The family is partially built: Lean4's verification cone is partial (4 sorries), Kuramoto's contraction cone is partial (Godot residuals open), SQD's arithmetic cone is partial (residual 5 open). The unified structure — the coordination layer — does not exist. The verdict is unchanged. The separation is the correct frame; the instances are the work.
