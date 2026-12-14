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
2. **End-to-End Smoke Run:** Run the Kuramoto demo (proved locking, proved non-locking, refuted broken coupling) + offline ML-DSA-87 verification.
