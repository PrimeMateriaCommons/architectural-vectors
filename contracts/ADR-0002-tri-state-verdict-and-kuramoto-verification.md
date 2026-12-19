# ADR-0002: Tri-State Verdict, Three-Way Anchor, and Two-Oscillator Kuramoto Verification

- **Status:** Proposed
- **Date:** 2026-12-14
- **Deciders:** Sovereign Stack / `.av` Architecture
- **Supersedes / Extends:** [ADR-0001-s0-contract-rendering-as-production-adr.md](file:///run/media/multiplic/AGI/prismagi/mount/PIRTM/prime-forge/apps/.av/contracts/ADR-0001-s0-contract-rendering-as-production-adr.md)
- **Verdict Posture:** `NOT_EVALUATED` (preserved until Phase 7 external evaluation)

---

## 1. Context and Problem Statement

The current verification pipeline conflates two distinct failure modes and two distinct cryptographic primitives:
1. **"Failed to prove" vs. "Proved false":** A failed proof search is treated identically to a refutation, collapsing timeouts, kernel rejections, unattempted proofs, and known-infeasible claims into a single opaque failure.
2. **"Content-addressed" vs. "Attributed":** SHA-256 digests (content addressing) are treated as substitutes for cryptographic signatures (attribution).

To establish a concrete, tractable, production-grade baseline, we target a **two-oscillator Kuramoto model** (which reduces to a 1D phase-difference system $\Delta\dot{\theta} = \Delta\omega - 2K\sin(\Delta\theta)$) as the first end-to-end verification target demonstrating proved locking, proved non-locking, and kernel-checked refutation.

**Framing (What / Where / How / Where-it-runs):** *What* is `claim_kappa` + `theory_kappa` (and, in a later ADR, per-function cross-cut); *Where* is `theory_kappa` (the domain, axioms, and kernel); *How* is `cone_state`; *Where-it-runs* is `library/` (the runtime channel inventory, orthogonal to the three). Domain theorems (e.g., Kuramoto invariants) live in the verdict/claim layer, whereas packaged runtime engines (e.g., `godot-kuramoto.av`, `pirtm.av`) live in `library/`, both bound to the same `theory_kappa`.

---

## 2. Decision Drivers

- **Fail-Closed Semantics:** Every non-proved outcome must carry an explicit, machine-readable reason and remediation path.
- **Offline Verifiability:** Hologram apps must verify verdicts offline without network or on-chain availability.
- **Claim-Level Separation:** Universal governance theorems ($\forall$) must not be conflated with $\kappa$-addressed instance attestations.
- **Cross-System Interoperability:** Refutation witnesses must be portable and independently checkable by any conforming kernel.
- **Continuous Check Velocity:** Checks must run continuously without requiring per-check re-signing, while release-consumed verdicts remain strictly attributed.

---

## 2a. Notation (Disambiguation)

| Symbol | Referent | Layer |
|---|---|---|
| `κ-label` | Content address (`sha256:<64hex>`) | Transport / `.av` |
| `claim_kappa`, `theory_kappa` | Canonical JCS SHA-256 of (claim, theory+Lean4 kernel) | Verdict / D3–D4 |
| `κ_eff(ω)` | Complex frequency-dependent coupling (prospectus) | Domain model |
| **Cone (trust base)** | The Lean 4 kernel (`LexLean` validator) | Checker |
| **Cone (`cone` / `cone_state`)** | Finite axiom dependency set (`#print axioms`) | Verdict / D8 |

---

## 3. Decisions (Closing the 7 Specification Gaps)

### D1. Cone-State Verdict Taxonomy (Replaces `outcome` + `unproven_reason`)
Verdicts use a single `cone_state` field (`closed | closed_negation | invalid_object | open_under_budget | unattempted | unreachable`). `closed` and `closed_negation` are terminal within a `(claim, theory)` pair; the four non-closed states are non-terminal under parameter change:

| `cone_state` | `parameter` | Legacy `unproven_reason` | Meaning | Remediation |
|---|---|---|---|---|
| `closed` | — | — (proved) | Kernel checked; finite axiom `cone` | Terminal (proved) |
| `closed_negation` | — | — (refuted) | Negation has a closed `cone` + witness | Terminal (refuted) |
| `open_under_budget` | `budget` | `timeout` | Search did not terminate within budget | Increase budget or restate claim |
| `invalid_object` | `proof_object` | `rejected` | Kernel rejected the supplied proof object | Fix the proof object |
| `unattempted` | `workflow` | `not_attempted` | Author has not supplied a proof | Write and submit a proof |
| `unreachable` | `fragment` | `known_infeasible` | Decidability known, exceeds capacity | Change claim or restrict domain |

### D2. Universal Claims ($\forall$) vs. Instance Claims ($\kappa$-Addressed Constants)
- **Governance Layer:** Must be $\forall$-general theorems (e.g., $\forall o,\ \text{contractive}(o) \to \rho(o) < 1$). Reflexivity on constants is rejected as a governance theorem.
- **Instance Layer:** Concrete facts (byte-sequence hashes, calibration timestamps, `5 = 5 := rfl`) are $\kappa$-addressed constants and are valid as instance attestations without generalization. Universal ($\forall$) claims in the instance layer are rejected.
- **Cryptographic Split:** SHA-256 / BLAKE3 is **content addressing**; ML-DSA-87 (NIST FIPS 204) is **attribution**. They are never interchangeable.

### D3. Canonical Counterexample Format
For any universal claim $\forall x \in S,\ P(x)$, a `refuted` verdict **MUST** emit a portable witness record. `witness` is a theory-defined JSON object whose schema is resolved via `theory_kappa` (shown below for the two-oscillator Kuramoto instance), and `negation_proof` is a canonical UTF-8 Lean proof term (or serialized proof-term bytes) checkable against `theory_kappa`:
```json
{
  "cone_state": "closed_negation",
  "cone": ["<axiom_1>", "..."],
  "claim_kappa": "sha256:...",
  "theory_kappa": "sha256:...",
  "witness": { "K": "...", "delta_omega": "...", "delta_theta": "..." },
  "negation_proof": "<canonical Lean proof term of ¬P(witness)>"
}
```
Any conforming kernel can independently verify $\neg P(x_0)$ against `theory_kappa`.

### D4. $\kappa$-Label Theory Binding for Refutations
A refutation holds *only* within a specific theory. Both `claim_kappa` and `theory_kappa` **MUST** use canonical, permutation-invariant serialization (RFC 8785 JCS JSON): `claim_kappa` hashes the normalized claim AST/statement string; `theory_kappa` hashes `{ "axioms": sorted([...]), "definitions": sorted([...]), "kernel_version": "<semver+binary-sha256>" }`, preventing cross-theory equivocation or ordering-dependent hashes.

> **Conditional `theory_kappa` rule:** `theory_kappa` hashes (`.lex.tex` + `lean-toolchain` + `lexlean-0.4.4`); append the Mathlib commit when the theory admits Mathlib axioms; append the language-pack segments (`language_pack`, `pack_path`, `pack_semantics_digest`, `pack_content_hash`) and NADA segments (`nada_content_hash`) when the theory uses a language pack.

### D5. ML-DSA-87 Public Key Pinning for Offline Hologram Apps
For offline verification, the ML-DSA-87 public key is **pinned in the OS (`prime-server`)** at `keys/ml-dsa-87-public.pem` — the same root of trust used for S2–S9 release attestations — with the app carrying its signed verdict bundle. (App-pinned keys are rejected as Trust-On-First-Use; on-chain keys are rejected as incompatible with offline verification.)

### D6. Bound Semantics for Exact-Rational Library
The exact-rational library provides **rational interval enclosures** $[l, u] \subset \mathbb{Q}$ for transcendental functions (`sin`, `cos`, `exp`) together with a kernel-checked proof that $u - l \le \varepsilon$ for the target precision $\varepsilon > 0$. $\varepsilon$ is part of the claim statement (so changing $\varepsilon$ changes `claim_kappa`). This directly supports Kuramoto phase evolution $\Delta\dot{\theta} = \Delta\omega - 2K\sin(\Delta\theta)$.

### D7. Signing at Release & Unsigned-Check Acceptance Policy
- **Signing Placement:** ML-DSA-87 signatures are applied **at release**, binding the **canonical verdict record** (all fields: `cone_state`, `cone`, `parameter`, `claim_kappa`, `theory_kappa`, and any `witness`/`negation_proof`) so no field can be downgraded.
- **Policy:** Continuous/local checks produce unsigned, content-addressed ($\kappa$) results for developer feedback. **Production/OS consumers (`prime-server`, release gates) MUST reject unsigned checks**; only checks included in a signed release bundle are actionable.

### D8. Cone-State Verdict Machine
| Field | Values | Required |
|---|---|---|
| `cone_state` | `closed \| closed_negation \| invalid_object \| open_under_budget \| unattempted \| unreachable` | always |
| `cone` | axiom set (string array) | for `closed` / `closed_negation` |
| `parameter` | `proof_object \| budget \| workflow \| fragment` | for the four non-closed states |

- **Each unproven state is relative to a parameter, not intrinsic to the claim:** `open_under_budget` is `(claim, budget)`; `invalid_object` is `(claim, proof_object)`; `unattempted` is `(claim, workflow)`; `unreachable` is `(claim, fragment)`.
- **Method and tier are sibling axes, not folded into `cone_state`:** Lean kernel, Kani, Circom, and parity harness are properties of the checker, not of the claim's cone; they sit alongside `cone_state`. For non-closed states, `method` names the *intended* verifier; for closed states, it names the *actual* verifier.
- **Pending theory tokens:** Literal tokens such as `lean4-pending` in `theory_kappa` make `theory_kappa` computable immediately; when the Lean model lands, `theory_kappa` updates to reflect the new theory.
- **Composite rule for tier-decomposed documents:** `cone_state` of a tier-decomposed document is the minimum (weakest) state across its non-A-tier claims under the total order below (A-tier ansatzes are excluded because a definition is not a claim; `closed` and `closed_negation` are equivalent terminal states at the composite level):

| `cone_state` | Rank | Join (`min`) with anything below |
|---|---|---|
| `unattempted` | 0 | `unattempted` |
| `open_under_budget` | 1 | `unattempted` |
| `invalid_object` | 2 | `unattempted`, `open_under_budget` |
| `unreachable` | 3 | `unattempted`, `open_under_budget`, `invalid_object` |
| `closed` / `closed_negation` | 4 | the lower-ranked state |

- **S-tier policy:** S-tier (literature-proved) claims enter the composite as `unattempted` until a kernel-checked proof object exists in this system.
- **Deferred:** `cross_cut` (per-function cones), `proof_depth`, and fractal `how` are deferred to a later ADR extending D8.

- **`.av` Validation Scope & Diagnostic Mapping:**
  - *Contract `.av`s* produce full `cone_state` verdicts (`closed`, `closed_negation`, or non-closed); *library `.av`s* (runtime engines) produce `unattempted` unless a formal claim is attached; *manifest/transport `.av`s* are schema-validated only.
  - **Phase 1 deliverable:** Implement the **LexLean diagnostic → `cone_state` wrapper** mapping Lean 4 / LexLean failure codes to `invalid_object`, `open_under_budget`, `unattempted`, `unreachable`, and `#print axioms` → `cone`.
  - *Note:* `verify_pweh_root` (execution-trace content-addressing in `pqc.rs`) is a separate trust path from the Lean 4 kernel and remains tracked independently.

---

## 4. Consequences

### Positive
- Eliminates silent/ambiguous failures in `unproven` verdicts.
- Enables offline, zero-network verification of Hologram apps via OS-pinned ML-DSA-87 keys.
- Establishes a concrete, minimal mathematical demo (2-oscillator Kuramoto) exercising all three verdict states.

### Negative / Trade-offs
- Requires maintaining `theory_kappa` alongside `claim_kappa` in all refutation artifacts.
- Unsigned local checks cannot be promoted to production without a signed release pass.

---

## 5. Verification & Acceptance Criteria

**Executed this session (Phase 3 Item 4):** `PROOF_DEFERRED → "unattempted"` emission in the Rust `evaluate_kuramoto` trichotomy model with `parameter: "workflow"` on the two deferred branches and `parameter: None` on the boundary; `test_kuramoto_trichotomy` updated to assert the new values (red→green); full av-sdk suite 18/18; `scripts/audit.sh` green (40 manifest entries, 19 components, verdict schema pass).

- *Deferral mapping:* `PROOF_DEFERRED ⊆ NOT_EVALUATED` (maps to D8 `cone_state: "unattempted"`, `parameter: "workflow"`; implemented in the Rust trichotomy model — `evaluate_kuramoto` now emits `"unattempted"` + `parameter: "workflow"` on the `|Δω| < 2K` and `|Δω| > 2K` branches, boundary `closed_negation` carries `parameter: None`, verified red→green in `test_kuramoto_trichotomy` — see `implementation-plan-kuramoto-tri-state.md` Phase 3 Item 4). Lean 4 kernel checks for locking/non-locking remain `PROOF_DEFERRED` and unexecuted.

1. **Locking (`PROOF_DEFERRED` — target: Lean 4 Kuramoto model):** Kernel proves $\forall K, \Delta\omega,\ |\Delta\omega| < 2K \to \exists \theta^* \in [0, 2\pi),\ \Delta\dot{\theta}(\theta^*) = 0 \land \cos(\theta^*) > 0$. **Not executed** — Rust emission now reports `unattempted`/`workflow` pending the Lean 4 proof; see Phase 3 Item 5.
2. **Non-Locking (`PROOF_DEFERRED` — target: Lean 4 Kuramoto model):** Kernel proves $\forall K, \Delta\omega,\ |\Delta\omega| > 2K \to \neg \exists \theta^*,\ \Delta\dot{\theta}(\theta^*) = 0$. **Not executed** — Rust emission now reports `unattempted`/`workflow` pending the Lean 4 proof; see Phase 3 Item 5.
3. **Refuted Boundary Coupling ($|\Delta\omega| = 2K$, linearized strict-stability criterion (defined as $\cos(\theta^*) > 0$, i.e., hyperbolic linear stability), definitional at $\pm\pi/2 := \pm\arccos(0)$; witness well-formedness is guaranteed by `BoundaryWitness`, sign-symmetry by `test_kuramoto_witness_branch_relation`, and near-boundary derivation from `sign(\Delta\omega)` is not required):** For the boundary claim $\forall K, \Delta\omega,\ |\Delta\omega| = 2K \to \exists \theta^*,\ \Delta\dot{\theta}(\theta^*) = 0 \land \cos(\theta^*) > 0$, given witness $(K_0, 2K_0, \pi/2)$, kernel emits a `refuted` verdict with `claim_kappa`, `theory_kappa`, and negation proof $\cos(\pi/2) = 0 \to \neg(\cos(\pi/2) > 0)$.
4. **Non-Closed Cone States:** Automated tests exercise all four non-closed `cone_state` values (`open_under_budget`, `invalid_object`, `unattempted`, `unreachable`) and their `parameter` bindings (`budget`, `proof_object`, `workflow`, `fragment`) and confirm fail-closed handling.
5. **Unsigned Rejection:** `prime-server` / release gate rejects an unsigned $\kappa$-check and accepts a release-signed bundle verified against the OS-pinned ML-DSA-87 public key.

## D8 Amendment (Empty Cone)
`cone` is required for `closed` and `closed_negation`: non-empty when the kernel proof uses axioms (`#print axioms` output), and empty (`[]`) when the verification is a no-axiom kernel proof (`\noaxioms`) or a `schema-validation` check; `parameter` remains absent for closed states.
