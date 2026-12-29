# Implementation Plan: Tri-State Verdict & Two-Oscillator Kuramoto Verification

**Reference:** [ADR-0002-tri-state-verdict-and-kuramoto-verification.md](file:///home/multiplic/.gemini/antigravity-cli/brain/e3e2b204-9051-4f63-9178-1567c8375908/ADR-0002-tri-state-verdict-and-kuramoto-verification.md)

---

## Phase 1: Verdict Schema & Tri-State Core
**Goal:** Replace binary pass/fail with the tri-state verdict (`proved` | `refuted` | `unproven`) and explicit `unproven_reason` taxonomy.

1. **Define Verdict Schema (`verdict.av` / JSON Schema — new file, Phase 1 first task):**
   - `cone_state`: `"closed" | "closed_negation" | "invalid_object" | "open_under_budget" | "unattempted" | "unreachable"`
   - `cone` (required iff `cone_state` is `closed` or `closed_negation`): axiom set (`string[]`)
   - `parameter` (required iff `cone_state` is non-closed): `"proof_object" | "budget" | "workflow" | "fragment"`
   - `claim_level`: `"universal" | "instance"`
   - `claim_kappa`, `theory_kappa` (RFC 8785 JCS SHA-256)
   - `witness` + `negation_proof` (required iff `cone_state == "closed_negation"`)
2. **Enforce Claim-Level Split:**
   - Reject governance-layer theorems that are constant reflexivity (`rfl` on constants).
   - Allow $\kappa$-addressed constants only when `claim_level == "instance"`.
3. **Unit Tests:** Verify schema validation fails closed on missing `parameter` for non-closed `cone_state`, missing `cone` for closed states, missing `theory_kappa` on refutations, or universal-layer constant reflexivity.

---

## Phase 2: Exact-Rational Interval Enclosure Library
**Goal:** Provide kernel-checked rational interval enclosures $[l, u] \subset \mathbb{Q}$ for `sin`, `cos`, and `exp` with width $u - l \le \varepsilon$.

1. **Interval Type & Arithmetic:** Implement exact rational interval `[l, u]` with `l <= u` invariant.
2. **Transcendental Enclosures:** Implement Taylor-series / range-reduction enclosures for `sin(x)` and `cos(x)` with a proven remainder bound $\le \varepsilon$.
3. **Unit & Property Tests:** Verify enclosure soundness ($\sin(x) \in [l, u]$) and width bound ($u - l \le \varepsilon$) across $[0, 2\pi)$.

---

## Phase 3: Two-Oscillator Kuramoto Model & Demo
**Goal:** Deliver the end-to-end 1D phase-difference model ($\Delta\dot{\theta} = \Delta\omega - 2K\sin(\Delta\theta)$) exercising all three verdict outcomes.

1. **Proved Locking ($\forall$):** Formalize and kernel-check:
   $$\forall K, \Delta\omega,\ |\Delta\omega| < 2K \to \exists \theta^* \in [0, 2\pi),\ \Delta\dot{\theta}(\theta^*) = 0 \land \cos(\theta^*) > 0$$
2. **Proved Non-Locking ($\forall$):** Formalize and kernel-check the complementary case $|\Delta\omega| > 2K$.
3. **Refuted Boundary Coupling ($|\Delta\omega| = 2K$, $\exists$ witness):**
   - Target claim: $\forall K, \Delta\omega,\ |\Delta\omega| = 2K \to \exists \theta^*,\ \Delta\dot{\theta}(\theta^*) = 0 \land \cos(\theta^*) > 0$.
   - Supply concrete witness $(K_0, 2K_0, \pi/2)$ and negation proof $\cos(\pi/2) = 0 \to \neg(\cos(\pi/2) > 0)$.
   - Emit portable refutation JSON with `claim_kappa`, `theory_kappa`, `witness`, and `negation_proof`.
   - Independently re-check the refutation in a clean kernel invocation.
4. **Enforce `PROOF_DEFERRED` → `"unattempted"` (done — Rust/schema, this session):** Added `#[serde(skip_serializing_if = "Option::is_none")] pub parameter: Option<String>` and `#[serde(skip_serializing_if = "Option::is_none")] pub cone: Option<Vec<String>>` to `KuramotoVerdict` (both fields pre-existing as required/non-optional; `cone` was `Vec<String>`, made optional to satisfy `verdict.av`: non-closed states must not carry `cone`). `evaluate_kuramoto` now emits `cone_state: "unattempted"` with `parameter: "workflow"` and `cone: None` on the `|Δω| < 2K` (locking) and `|Δω| > 2K` (non-locking) branches; boundary `closed_negation` carries `parameter: None`, `cone: Some(["kuramoto.boundary_refutation", "interval.cos_pi_half_zero"])`, witness `±π/2`, `negation_proof` — unchanged. `test_kuramoto_trichotomy` asserts `unattempted` + `parameter: "workflow"` on the two deferred branches and `parameter: None` on both boundary branches; `test_kuramoto_boundary_negative` asserts `parameter: None`; new `test_kuramoto_serialization_shape` pins the JSON wire shape (unattempted → `"parameter":"workflow"`, no `"cone"` key; boundary → `"cone"` present, no `"parameter"` key). `test_kuramoto_witness_wire_format` unaffected (serializes `BoundaryWitness` directly). Red→green: test asserted `"closed"` pre-change, failed until emission landed, now passes 7/7 kuramoto (full av-sdk suite 18/18; audit green). Note: `scripts/test-verdict-schema.py` validates static fixtures against `verdict.av` (6 valid + 9 fail-closed rejections); live `KuramotoVerdict` emission shape is pinned by `test_kuramoto_serialization_shape` rather than by live schema validation — live-emission cross-validation against `verdict.av` remains deferred.
5. **Lean 4 kernel checks for locking/non-locking (scaffolded only; proofs `sorry`d — NOT executed):** Lean 4 project `library/kuramoto_lean/` created (lake, Lean 4.37.0). `KuramotoLean/Kuramoto.lean` formalizes `kuramoto_locking` (`|Δω| < 2K → ∃ θ, Δω - 2K·sin θ = 0 ∧ cos θ > 0`) and `kuramoto_non_locking` (`|Δω| > 2K → ¬∃ θ, Δω - 2K·sin θ = 0`) with both proofs `sorry`ed (`PROOF_DEFERRED`). Statements use `Rat` plus abstract `sin`/`cos` axioms — type-checking needs no mathlib. `lake build` completes successfully — both theorem statements type-check in the Lean 4 kernel; the two `sorry` warnings are the `PROOF_DEFERRED` markers. **This is statement type-checking only; neither proof is kernel-checked.** Item 5 proof-filling remains pending; the `EVALUATED` gate waits on it.

**`cone_state` mapping for `sorry`d proofs (schema decision, Item 5):** Lean elaborates `sorry` to `sorryAx`, an axiom placeholder — the kernel elaborates the term *using* that axiom; it is not kernel-checked proof. `#print axioms` is an inline Lean command that reports `[sorryAx]` — a detector, not a generator (it cannot synthesize the missing proof; re-entry does). It is not `closed` (not proved — `sorryAx` means incomplete); not `unattempted` per ADR-0002's literal definition ("no proof object submitted" — an object was submitted); not `invalid_object` (kernel did not reject it; it elaborated with a placeholder). Mapping adopted: `sorry`d proof → `cone_state: "unattempted"`, `parameter: "workflow"` — same as the Rust `PROOF_DEFERRED` layer. **Debt:** the `sorryAx`-in-cone audit rule (any `closed` verdict whose cone contains `sorryAx` must fail closed) is prose here; it is not yet implemented in `scripts/audit.sh` or tested. No current verdict carries a `sorryAx` cone — `evaluate_kuramoto` is Rust and does not ingest Lean output, and `kuramoto_lean/` is not invoked by the verdict layer. The mapping is a decision awaiting Lean→verdict wiring.

**Registration (Item 5):** `kuramoto_lean/` is intentionally **not** registered as a `library/manifest.json` component — it is a theorem-proof source feeding the verdict layer, not a runtime channel engine (no `bot_budget`, no sandbox boundary). **Audit boundary:** audit green covers Rust/schema/manifest/parity; the Lean scaffold is unaudited until registered or otherwise hashed. If it later ships proof objects at release, add a component entry with `source_hash` and `bot_budget: 0`.

**Methodology (detector vs generator):** `#print axioms` is a *reporter*, not a proof generator — it walks a checked proof object and lists its dependencies (e.g., `[sorryAx]`), but it cannot synthesize a missing proof. The detector for a `sorry`-d proof is `sorryAx` in the cone; the generator of the missing proof is re-entry — a proof attempt (human or search) on the goal state at the `sorry` point, then re-check. The system can schedule re-entry; it cannot replace it. The recursion is bounded by the admitted theory (Gödel: some statements are independent of any chosen base), not by zero axioms.

**Two honest paths to fill the proofs:**
- **Derive (preferred):** add a `sin` model (power series or exponential) on `Rat`; `sin_range`, `sin_surjective`, `sin_cos_pythagorean` become theorems proved from the model. Larger proof, smaller axiom base; the Kuramoto cone shrinks to the model's axioms.
- **Accept axioms:** declare `sin_range`/`sin_surjective`/`sin_cos_pythagorean` as axioms, listed in `theory_kappa` (D4: hash axiom names + types + `kernel_version`). Honest but explicit axiom base — the Kuramoto cone contains them. This is what `sorry` hid.

**Open residuals for proof-filling (Item 5 remains `PROOF_DEFERRED`):**
- Boundary negation: the current `cos(π/2) = 0 → ¬(cos(π/2) > 0)` is a single point; the universal needs `∀θ, sin θ = 1 → cos θ = 0` (from Pythagorean) — not yet written.
- `theory_kappa` (D4) must hash the axiomatization; currently hashes only the fixed header string — adding axioms must change `theory_kappa`.
- The two theorem proofs remain `sorry`d; removing `sorry` requires `π`/`Real` (not in Lean core, mathlib not installed locally) plus a `sin` model or accepted axioms.
- `sorryAx`-in-cone audit: any `closed` verdict whose cone contains `sorryAx` must fail closed (`sorry`-claim read as proved).
- Item 4 execution does not move the `EVALUATED` gate (proofs still `sorry`d).

---

## Phase 4: Three-Way Anchor & Release Signing
**Goal:** Wire $\kappa$ (what), proof/refutation (why), and ML-DSA-87 release signature (who) with OS-pinned key verification.

1. **Release Bundler:** Sign the release set of `(claim_kappa, theory_kappa, verdict)` entries offline using ML-DSA-87.
2. **OS-Pinned Verifier (`prime-server`):**
   - Pin the ML-DSA-87 public key in the OS trust store.
   - Verify Hologram app verdict bundles offline against the pinned key.
   - **Fail-Closed Policy:** Reject any unsigned $\kappa$-check at production/OS boundaries.

---

## Phase 5: CI & Audit Gate Integration
**Goal:** Ensure `scripts/audit.sh` and CI enforce the new invariants.

1. **Planted-Defect Gate:** Plant (a) an unsigned check, (b) a `refuted` verdict missing `theory_kappa`, (c) a non-closed `cone_state` missing `parameter`, and (d) a forged verdict claiming `proved` for a false statement; confirm all four are rejected.
2. **End-to-End Smoke Run:** Run the Kuramoto demo (locking [PROOF_DEFERRED], non-locking [PROOF_DEFERRED], refuted boundary coupling) + offline ML-DSA-87 verification.
