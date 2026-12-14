# `.av` Consumer & Verification User Guide

**Current-Chain Verdict:** `NOT_EVALUATED`

---

## 1. What `NOT_EVALUATED` Means

`NOT_EVALUATED` is **not** a claim the system makes about itself. A system cannot be the authority on its own evaluation—if it said *"we have evaluated this"* or *"we have not evaluated this,"* you would still be trusting the system's self-assessment.

Instead, `NOT_EVALUATED` is a prompt addressed **to you, the consumer**:

> *"You have not evaluated this yet. The evidence is here; the procedure is documented; the verification is yours."*

---

## 2. System vs. Consumer Boundary

| System Produces (Evidence) | Consumer Produces (Judgment) |
|---|---|
| Attestations (`attestations/*.json` + `.sig`), cone checks, sealed state, pinned baselines, `cone_state` records | The verdict: *Is this sufficient for my use? Is this authorized? Do I accept this?* |

- **The system warns without judging.** Saying *"there is no attestation"* is a fact about the evidence; saying *"this artifact is untrustworthy"* is a judgment that depends on your criteria, which the system does not know.
- **Different consumers can reach different verdicts** from the same evidence (e.g., adding a specific dependency pin, license, or governance requirement).
- **Phase 7 / G1 packages** are not things the system is waiting on to judge itself—they are what you, the consumer, need in hand to perform your own evaluation.

---

## 3. How to Perform Your Evaluation

1. **Verify repository structure and source-anchor bindings (fail-closed):**
   ```bash
   ./scripts/audit.sh
   ```
   Confirms all `contracts/manifest.json` and `library/manifest.json` entries resolve, and any declared `source_path`/`source_hash` (`.av` → `.md`) or `anchor`/`anchor_kappa` (`.md` → `.av`) bindings match canonical bytes.

2. **Verify offline ML-DSA-87 signatures:**
   Check `attestations/*.sig`, `artifacts.av.sig`, and `docker.av.sig` against the OS-pinned public key at `keys/ml-dsa-87-public.pem`. Reject any unsigned check at production boundaries.

3. **Inspect claim verdicts (`cone_state`):**
   - `closed` / `closed_negation`: terminal, kernel-checked with an explicit `cone` (`#print axioms`) and `theory_kappa` (Lean 4 kernel version + sorted axioms/definitions).
   - `open_under_budget` / `invalid_object` / `unattempted` / `unreachable`: non-terminal, paired with the `parameter` (`budget`, `proof_object`, `workflow`, `fragment`) required to trigger a transition.

Once you have run these checks against your own criteria, **you** render the verdict.
