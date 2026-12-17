<!-- s5-tensor: lambda=0.0496 irreducible=true transmission=local -->
# Phase S9 — The Governance Agenda and Maintenance Cadence

**Status:** Contract. The S9 contract renders to the governance-procedure specifications, the maintenance-cadence workflow, the verdict-transition checklist, the authority-establishment checklist, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S8 (the sealed state and its `not_sealed` list; S9 is the phase after sealing, not a sealing phase).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S9 is, and what it is not

S8 declared "S8 is the last sealing phase." S9 is the phase after sealing — and it does **not** seal anything new. It has two parts, and they have different statuses:

| Part | What it is | Executable now? |
|---|---|---|
| **S9a — The governance agenda** | The *specification* of the procedures that would transition the sealed state to an authorized state, *conditional* on G1 existing | **No** — its procedures are conditional on a precondition that is `NOT_ESTABLISHED` |
| **S9b — The maintenance cadence** | The *recurring work* that keeps the sealed state sealed across releases — re-running S0–S8, re-signing the sealed-state attestation, re-diffing the registers | **Yes** — it is unconditional and executable now |

**S9 is not a new sealing phase.** If S9's contract contained a new joint to seal, that would be a finding: S8's inventory was incomplete. S9 does not add joints; it specifies the procedures for what happens *after* the seal is established and maintains the seal across releases.

**S9 does not change the verdict.** The `NOT_EVALUATED` verdict changes when a Phase 7 package is supplied and evaluated under G1. S9 specifies the *procedure* by which that would happen; it does not perform the procedure, because the precondition does not exist.

The distinction S9 makes explicit is **four layers**, not two:

| Layer | What it establishes | Where | Status |
|---|---|---|---|
| **Correct** | The artifact's properties hold | S0's verification instances | Per-artifact |
| **Sealed** | The joints sealing the artifact are attested | S8's sealed-state attestation | Per-release |
| **Authorized** | A governance party has approved the artifact's use | S9a's governance procedures | **`NOT_ESTABLISHED`** — requires G1 |
| **Used** | A consumer has chosen to use the artifact | The consumer's decision | The consumer's |

**Sealed is necessary but not sufficient for authorized; authorized is necessary but not sufficient for used.** A sealed artifact can be unauthorized; an authorized artifact can be sealed or unsealed (the seal is evidence, not authority); a used artifact can be any of the three (the consumer's decision is theirs). S9 specifies the *sealed → authorized* transition; the *authorized → used* transition is the consumer's.

---

## 2. Part S9a — The governance agenda

The governance agenda is the set of `pending[...]` residuals from S7's register, each with a *specified procedure* for how it would transition. The procedures are conditional: "if G1 exists, then X"; S9a specifies X; S9a does not make G1 exist.

### The G1 establishment checklist

The first procedure. What a governance party must declare to satisfy G1:

```
G1 is satisfied when all of the following are recorded in a signed,
transparency-logged attestation:

1. Named decision-maker
   - A legal or natural person, identified by a key fingerprint
   - The key is pinned in pinned-deps.toml
   - The key's rotation is a dependency change (same discipline as
     the maintainer's key)

2. Recorded review procedure
   - How decisions are made (consensus, majority, single-approver)
   - What the decision-making body reviews (which artifacts, which
     criteria)
   - What the timeline is (how long between submission and decision)
   - The procedure is a document, content-addressed, referenced from
     the G1 attestation

3. Recorded approval mechanism
   - How approvals are recorded (signed attestations, PR approvals,
     an external system)
   - How approvals are verified (the verification procedure)
   - How approvals are published (where the record lives, how a
     consumer finds it)

4. Recorded scope
   - Which artifacts the governance party is authorized to approve
   - Which decisions the governance party is authorized to make
   - Which questions the governance party is NOT authorized to answer

5. Recorded revocation procedure
   - How an approval is revoked (if the artifact is later found
     defective)
   - How a decision-maker is removed (if they are compromised)
   - How a governance body is dissolved (if the structure changes)
```

**The G1 attestation is an in-toto Statement v1**, signed (Sigstore keyless by default) and logged (Rekor by default), with `predicateType: https://av/governance/v1`. It references the four documents (procedure, approval mechanism, scope, revocation procedure) by content address.

**S9a specifies the checklist.** Whether anyone completes it is G1's question.

### The Phase 7 package supply procedure

The second procedure. What supplying a Phase 7 package looks like:

```
A Phase 7 package is supplied when:

1. A package exists
   - The package is in the format specified by the current-chain
     verification instructions
   - The package is content-addressed (sha256 of the canonical form)
   - The package's `body_digest` matches its canonical form

2. A G1 attestation exists
   - The G1 checklist is complete (see above)
   - The attestation is signed and logged

3. The evidence is supplied
   - The package's evidence items are present (the nine canonical
     labels from the current-chain instructions)
   - The evidence is content-addressed
   - The evidence is signed (S2) and logged (S2c)

4. The evaluation is performed
   - A party authorized by G1 runs the evaluation (the judge,
     per the current-chain instructions)
   - The judge's verdict is recorded
   - The verdict is attested (signed and logged)

5. The crossing is established
   - Every crossing requirement is met (the five items from the
     current-chain instructions: consumer verifier correctness,
     receipt soundness, license legality, revocation reach, actual
     consumer-side execution)
   - The crossing is recorded (signed and logged)
```

**S9a specifies the procedure.** The procedure cannot be performed until G1 exists; the procedure's specification exists as the checklist.

### The verdict-transition procedure

The third procedure. What changes when the verdict changes:

```
The chain verdict transitions from NOT_EVALUATED when:

1. The G1 checklist is complete (S9a procedure 1)
2. The Phase 7 package is supplied (S9a procedure 2)
3. The evaluation is performed and recorded (S9a procedure 2, step 4)
4. The crossing is established (S9a procedure 2, step 5)
5. The transition is recorded in a new sealed-state attestation:
   - The attestation's `preserved_declarations.chain_verdict` changes
     from NOT_EVALUATED to the new verdict
   - The attestation's `not_sealed` list removes the transitioned items
   - The attestation is signed (by both the maintainer's key and the
     G1 key) and logged
6. The residual register is updated (S7's register reflects the new
   states)
```

**The verdict-transition is a *sealed-state transition*, not a *seal of a new joint*.** The seal was already there; the verdict changes the *meaning* of the sealed state, not the sealed state itself.

**The preserved line:** the old `NOT_EVALUATED` line is preserved in the history — the new verdict is a *transition*, not a *replacement*. A consumer who saw the old seal can see the transition in the transparency log; the transition is a signed, logged event, not a quiet update.

### The license legality determination procedure

The fourth procedure. What a license legality determination looks like:

```
A license legality determination is recorded when:

1. The artifact's license is declared (the `license_declaration` from
   S8's sealed state)
2. The license is identified by its canonical name and version (PMC/Ξ
   v1.0, MIT, Apache-2.0, or a declared hybrid)
3. A qualified party (legal counsel, a license review board, or a
   named expert) reviews the license
4. The review's conclusion is recorded (legal, illegal, or
   undetermined) with its reasoning
5. The conclusion is signed and logged (S2's discipline)
6. The conclusion is referenced from the artifact's attestation
   (the sealed-state attestation's `predicate` includes a
   `license_legality` field)
```

**S9a specifies the procedure.** The determination requires a qualified party; the party is named in the G1 attestation's scope.

### The `pending[decision]` resolution procedure

The fifth procedure. What resolving a `pending[decision]` residual looks like:

```
A pending[decision] residual is resolved when:

1. The decision is made (union vs. intersection; holo vs. pholo;
   per-language tensor algorithm; etc.)
2. The decision is recorded (in an ADR, in the residual register, or
   in a dedicated decision log)
3. The decision is signed by the decision-maker (G1 or a party
   authorized by G1)
4. The residual's state transitions from pending[decision] to
   green (if a check exists), not-yet-in-scope (if a check is
   planned), or pending[governance] (if the decision requires G1
   to make it)
5. The transition is diffed in the residual register
```

### The `pending[external-system]` verification procedure

The sixth procedure. What verifying an external system looks like:

```
A pending[external-system] residual is resolved when:

1. The external system is identified (the ZK system, the consumer's
   implementation, the revocation protocol, the generation-level DDC)
2. The external system's soundness/correctness/existence is verified
   by a party authorized to verify it
3. The verification is recorded (signed and logged)
4. The artifact's attestation is updated (the sealed-state
   attestation's predicate includes a reference to the external
   system's verification)
5. The residual transitions from pending[external-system] to green
   (if the verification is a check) or to a new state (if the
   verification is a declaration)
```

**The `pending[external-system]` residuals are the ones the chain cannot close.** The chain can verify its own joints; it cannot verify Poseidon2's soundness, the consumer's code, or the revocation protocol's existence. S9a specifies *who* would verify them and *how* the verification is recorded; S9a does not verify them.

---

## 3. Part S9b — The maintenance cadence

S9a is conditional. S9b is unconditional and executable now.

### The recurring work

The sealed state is per-release. Every release requires:

| Step | What it does | Why |
|---|---|---|
| **Re-run S0** | The pipeline audit; new jobs, changed states, new blockers | The pipeline changes between releases |
| **Re-run S1** | The typewriter renders the current contracts | The contracts change |
| **Re-run S2** | The attestations are signed and logged | The artifacts change |
| **Re-run S3** | The reproducibility checks | The toolchain or inputs change |
| **Re-run S4** | The tree hash is recomputed and attested | The tree changes |
| **Re-run S5** | The tensor aggregates are recomputed | The tensor headers change |
| **Re-run S6** | The differential test (if the structure changed) | The restructure is complete, but new directories may be added |
| **Re-run S7** | The residual register is regenerated | New residuals, transitions |
| **Re-run S8** | The sealed-state attestation is rendered, signed, logged | The seal is per-release |

**The maintenance cadence is the S0–S8 loop.** Every release runs the loop; the sealed-state attestation is the loop's output; the attestation is signed and logged; the register is diffed; the transitions are recorded.

### The cadence's schedule

The maintenance cadence runs on:

| Trigger | What runs |
|---|---|
| **Every commit on `main`** | S0's audit, S4's tree hash, S7's register diff (the fast subset) |
| **Every PR** | S0's audit, S1's rendering checks, S2's attestation verification, S5's cone check (the PR subset) |
| **Every tag** | The full S0–S8 loop; the sealed-state attestation is produced |
| **Every quarter** | The dependency pin review; the G1 checklist review (if G1 exists); the residual register review |
| **Every year** | The full sealed-state audit: re-verify every attestation, re-check the cross-host matrix, re-review the not-sealed list |

**The cadence is a contract.** The schedule is declared; a missed run is a finding; the finding is recorded in the register.

### The cadence's failure modes

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Missed run** | A release happens without the full S0–S8 loop | The release-seal script requires the loop to have run; a release without the loop fails |
| **Stale register** | The register wasn't regenerated; it reflects an old state | The release-seal script regenerates the register; a stale register fails |
| **Stale sealed-state attestation** | The attestation exists but for an old tree hash | The release-seal script checks the subject matches the current tree hash |
| **Drifted pins** | A dependency changed without the pin being updated | The pin check is part of S0 and S2; a drift fails |
| **Signature expiration** | The maintainer's key expired; the old attestations are unverifiable | The key's rotation is a declared event; the old attestations remain verifiable against the old key (which is preserved) |
| **Log unavailability** | Rekor is down; the attestation can't be logged | The attestation is `pending-log`; the release fails until the log is available (fail-closed) |

---

## 4. The contract (S9a and S9b)

### S9a — Governance agenda contract

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "governance.agenda"
acceptance = [
  "every pending[governance] residual has a named procedure",
  "every pending[decision] residual has a named resolution procedure",
  "every pending[external-system] residual has a named verification procedure",
  "the G1 establishment checklist is complete",
  "the Phase 7 package supply procedure is specified",
  "the verdict-transition procedure is specified",
  "the procedures are conditional: they state what happens when the precondition exists, not that the precondition exists",
]

[typewriter.inputs]
s7_register = ".av/residuals/REGISTER.md"
g1_checklist = ".av/governance/G1-CHECKLIST.md"
s8_not_sealed = ".av/sealed-state/NOT-SEALED.md"

[typewriter.outputs.g1_procedure]
path = ".av/governance/G1-PROCEDURE.md"
template = ".av/governance/G1-PROCEDURE.md.tmpl"

[typewriter.outputs.phase7_procedure]
path = ".av/governance/PHASE7-SUPPLY.md"
template = ".av/governance/PHASE7-SUPPLY.md.tmpl"

[typewriter.outputs.verdict_transition_procedure]
path = ".av/governance/VERDICT-TRANSITION.md"
template = ".av/governance/VERDICT-TRANSITION.md.tmpl"

[typewriter.outputs.license_procedure]
path = ".av/governance/LICENSE-LEGALITY.md"
template = ".av/governance/LICENSE-LEGALITY.md.tmpl"

[typewriter.outputs.decision_procedure]
path = ".av/governance/DECISION-RESOLUTION.md"
template = ".av/governance/DECISION-RESOLUTION.md.tmpl"

[typewriter.outputs.external_procedure]
path = ".av/governance/EXTERNAL-VERIFICATION.md"
template = ".av/governance/EXTERNAL-VERIFICATION.md.tmpl"
```

### S9b — Maintenance cadence contract

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "maintenance.cadence"
acceptance = [
  "the schedule is declared for every trigger",
  "every trigger has a named job",
  "the release-seal script requires the full loop to have run",
  "the register is regenerated on every release",
  "the sealed-state attestation's subject matches the current tree hash",
]

[typewriter.inputs]
s8_contract = ".av/sealed-state/CONTRACT.md"

[typewriter.outputs.cadence_schedule]
path = ".av/maintenance/SCHEDULE.md"
template = ".av/maintenance/SCHEDULE.md.tmpl"

[typewriter.outputs.release_seal_script]
path = "scripts/maintenance/release-seal.sh"
template = "scripts/maintenance/release-seal.sh.tmpl"
mode = "0755"

[typewriter.outputs.ci_job]
path = ".github/workflows/s9-maintenance.yml"
template = ".github/workflows/s9-maintenance.yml.tmpl"
```

The procedures and the cadence are **rendered from contracts**, not hand-written. The typewriter's discipline (S1) applies to the governance agenda and the maintenance cadence, the same as it applied to the audit (S0) and the sealed-state attestation (S8).

---

## 5. The four-layer distinction, made operational

S9 makes the four layers from §1 operational:

| Layer | How S9 treats it | Where it lives |
|---|---|---|
| **Correct** | The verification instances' results (S0's states) | The artifact's attestation's `verification_instances` field |
| **Sealed** | The sealed-state attestation (S8) | The release tag's attestation |
| **Authorized** | The G1 attestation's scope + the artifact's approval record | The G1 attestation + the approval record |
| **Used** | The consumer's decision | The consumer's environment |

**A consumer of a sealed artifact asks four questions, not one:**

1. Is the artifact *correct*? (The verification instances say yes or no; the consumer decides if the verification is sufficient.)
2. Is the artifact *sealed*? (The sealed-state attestation says yes; the consumer verifies the seal.)
3. Is the artifact *authorized*? (The G1 attestation says the artifact is in the authorized scope; the consumer verifies the approval.)
4. Should I *use* it? (The consumer's decision, informed by 1–3.)

**S9's procedures establish the transition from 2 to 3.** The transition from 3 to 4 is the consumer's; the transition from 1 to 2 is the sealing plan's (S0–S8); the correctness (1) is the verification instances' (S0's states).

The four-layer distinction is the answer to the recurring "is the sealed state a verdict?" question: **sealed is not authorized is not used.** The seal is one layer; the authorization is another; the use is a third; the correctness is a fourth. S9 specifies the procedures that connect them.

---

## 6. Cone-instance classification

S9 is a **meta-phase**: it specifies procedures and cadence, not cone-instances. The classification:

| Instance | What S9 checks | Where |
|---|---|---|
| **`none`** | S9 is pipeline hygiene — it checks the procedure specifications and the maintenance schedule, not any cone-instance | S9a, S9b |

**No cone-instance applies to S9.** It is not verifying math; it is verifying the procedures' completeness and the cadence's execution. The `none` classification is the same as S0's `git diff --check` and S7's register audit.

S9 does *reference* the cone-instances via the procedures (the G1 checklist includes the verification instances; the Phase 7 procedure includes the judge's verdict; the verdict-transition procedure includes the sealed-state attestation). But S9 doesn't *check* those instances. The check is the procedures' completeness; the instances are what the procedures handle.

---

## 7. The residual register

S9's own residuals:

| Residual | What it is | Status |
|---|---|---|
| **S9a procedures are conditional** | The procedures specify what happens when G1 exists; they do not make G1 exist | Declared — the `pending[governance]` residuals remain pending |
| **The verdict does not transition** | S9 specifies the transition; it does not perform it | Declared — the `NOT_EVALUATED` line is preserved |
| **The G1 checklist's completeness** | The checklist is what G1 must satisfy; whether it is sufficient is a judgment | Declared — the checklist is the procedure, not the proof |
| **The Phase 7 procedure's completeness** | The procedure specifies the supply; whether it captures all requirements is a judgment | Declared — the procedure references the current-chain instructions |
| **The verdict-transition's recording** | The transition is recorded in a new sealed-state attestation; whether the recording is sufficient is a judgment | Declared — the attestation is signed by both keys |
| **The license procedure's authority** | The procedure specifies who can determine legality; whether the party is qualified is a judgment | Declared — the party is named in the G1 attestation's scope |
| **The decision procedure's authority** | The procedure specifies who can make decisions; whether the decision is correct is a judgment | Declared — the decision-maker is named in the G1 attestation's scope |
| **The external-system procedure's verification** | The procedure specifies who can verify an external system; whether the verification is sound is a judgment | Declared — the verifier is named in the G1 attestation's scope |
| **The maintenance cadence's schedule** | The schedule is declared; whether it is followed is the maintenance cadence's check | Declared — the release-seal script requires the loop |
| **The cadence's missed-run detection** | The release-seal script checks the loop ran; whether the check is complete is a judgment | Declared — the script is rendered from the contract |
| **The four-layer distinction** | S9 makes it operational; whether a consumer asks all four questions is the consumer's decision | Declared — the four layers are documented |
| **The `pending[governance]` residuals remain pending** | S9 specifies the procedures; the residuals close when G1 exists | Declared — the verdict is preserved |
| **The `pending[decision]` residuals remain pending** | S9 specifies the resolution procedure; the residuals close when the decision is made | Declared |
| **The `pending[external-system]` residuals remain pending** | S9 specifies the verification procedure; the residuals close when the external system is verified | Declared |
| **S9b is executable; S9a is conditional** | The maintenance cadence runs now; the governance procedures run when G1 exists | Declared — the distinction is in §1 |

The largest residual is **the verdict does not transition**. S9 specifies the transition; it does not perform it. The `NOT_EVALUATED` line is preserved; the transition requires G1 and a Phase 7 package; neither exists.

---

## 8. What S9 does not establish

| Claim | Why S9 doesn't establish it |
|---|---|
| That G1 exists | S9 specifies the checklist; the checklist is incomplete |
| That a Phase 7 package exists | S9 specifies the supply procedure; no package is supplied |
| That the verdict transitions | S9 specifies the transition; the transition requires G1 + package |
| That the license is legal | S9 specifies the determination procedure; no determination is made |
| That the `pending[decision]` residuals are resolved | S9 specifies the resolution procedure; the decisions are not made |
| That the `pending[external-system]` residuals are resolved | S9 specifies the verification procedure; the external systems are not verified |
| That the maintenance cadence is sufficient | It is declared; whether it catches every drift is a judgment |
| That the four-layer distinction is complete | It is documented; whether it captures every consumer's question is a judgment |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |

---

## 9. Acceptance criteria

**S9a — The governance agenda:**
- **S9a.1** — The G1 establishment checklist is complete (five sections: named decision-maker, review procedure, approval mechanism, scope, revocation procedure); it is rendered from the contract.
- **S9a.2** — The Phase 7 package supply procedure is complete (five steps: package exists, G1 attestation exists, evidence supplied, evaluation performed, crossing established); it is rendered from the contract.
- **S9a.3** — The verdict-transition procedure is complete (six steps, including the new sealed-state attestation signed by both keys); it is rendered from the contract.
- **S9a.4** — The license legality determination procedure is complete (six steps); it is rendered from the contract.
- **S9a.5** — The `pending[decision]` resolution procedure is complete (five steps); it is rendered from the contract.
- **S9a.6** — The `pending[external-system]` verification procedure is complete (five steps); it is rendered from the contract.
- **S9a.7** — Every procedure is explicitly conditional: "if G1 exists, then X"; the procedures do not claim G1 exists.
- **S9a.8** — The procedures are checked into `.av/governance/`; they are referenced from the residual register's `pending[...]` rows.

**S9b — The maintenance cadence:**
- **S9b.1** — The schedule is declared for every trigger (commit, PR, tag, quarter, year); each trigger has a named job.
- **S9b.2** — The release-seal script requires the full S0–S8 loop to have run before the sealed-state attestation is produced.
- **S9b.3** — The register is regenerated on every release; the sealed-state attestation's `residual_register.hash` matches the current register.
- **S9b.4** — The sealed-state attestation's `subject.digest` matches the current tree hash (S4); a mismatch fails the release.
- **S9b.5** — The cadence runs on every PR (the fast subset) and every tag (the full loop); a missed run is a finding.
- **S9b.6** — The cadence's failure modes are tested: a release without the loop fails; a stale register fails; a stale attestation fails; a drifted pin fails; a `pending-log` attestation fails.
- **S9b.7** — The maintenance cadence's residual register is published; every residual is declared.

**Cross-cutting:**
- **S9.1** — The four-layer distinction (correct, sealed, authorized, used) is documented; each layer's source is named.
- **S9.2** — The preserved `NOT_EVALUATED` line is in the S9 contract, the S9a procedures, and the S9b cadence docs, verbatim.
- **S9.3** — The S9 contract's own residual register is published; every residual is declared.

---

## 10. Failure modes specific to S9

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Procedures claim G1 exists** | A procedure says "G1 has approved X" without G1 existing | The procedures are explicitly conditional; a claim of G1's existence without the attestation fails |
| **Verdict transition by fiat** | The verdict changes without the G1 attestation + package | The verdict-transition procedure requires both; a verdict change without them is a finding |
| **License determination without authority** | A license is declared legal without a qualified party's review | The procedure requires the qualified party; a determination without one is a finding |
| **`pending[decision]` resolved without record** | A decision is made but not recorded | The procedure requires the signed record; a decision without one is a finding |
| **`pending[external-system]` resolved without verification** | An external system is declared verified without verification | The procedure requires the verification; a declaration without one is a finding |
| **Maintenance cadence missed** | A release happens without the full loop | The release-seal script requires the loop; a release without it fails |
| **Register stale** | The register reflects an old state | The release-seal script regenerates; a stale register fails |
| **Sealed-state attestation stale** | The attestation exists but for an old tree hash | The release-seal script checks the subject; a mismatch fails |
| **Four-layer conflation** | A consumer treats "sealed" as "authorized" | The four-layer distinction is documented; the docs say "sealed is not authorized" |
| **S9a treated as executed** | A reader sees the procedures and concludes G1 exists | The procedures are conditional; the `pending[governance]` residuals remain |
| **S9b as a burden** | The maintenance cadence is treated as optional | The release-seal script requires it; a release without it fails |
| **The verdict is "close enough"** | A consumer treats the sealed state as a verdict | The `NOT_EVALUATED` line is preserved in the contract, the procedures, the cadence docs, and the sealed-state attestation |

---

## 11. What comes after S9

S9 is the last phase in the plan. After S9, the work is:

| Work | Where it comes from | Status |
|---|---|---|
| **S9b maintenance** | The cadence runs on every release | Executable now |
| **S9a governance** | The procedures run when G1 exists | Conditional |
| **The `pending[governance]` residuals** | The G1 checklist is completed; the procedures are executed | G1 required |
| **The `pending[decision]` residuals** | The decisions are made; the resolution procedure is executed | Decision-maker required |
| **The `pending[external-system]` residuals** | The external systems are verified; the verification procedure is executed | External systems required |
| **The `not-yet-in-scope` residuals** | The implementation work (SQD sorries, pirtm-mcp unblocking, polyglot adapters) | Implementation required |

**The plan is complete with S9.** S0–S8 sealed the joints; S9 specifies the procedures for what happens after sealing and maintains the seal across releases. The verdict is preserved; the governance agenda is the `pending` rows; the maintenance cadence is the recurring work.

**The verdict changes when G1 exists and a Phase 7 package is supplied.** S9 specifies the procedure; the procedure's execution is the work that follows the plan.

---

## 12. One sentence

> *S9 is the post-sealing phase — two parts, S9a the governance agenda (the conditional procedures for the sealed → authorized transition: the G1 checklist, the Phase 7 supply procedure, the verdict-transition procedure, the license determination, the `pending[decision]` resolution, the `pending[external-system]` verification — all specified as "if G1 exists, then X," none claiming G1 exists) and S9b the maintenance cadence (the unconditional recurring work: re-running S0–S8 on every release, re-signing the sealed-state attestation, re-diffing the registers) — and it is the phase where the four-layer distinction (correct, sealed, authorized, used) is made operational, because the sealed state is necessary but not sufficient for authorization, the authorization is necessary but not sufficient for use, and the verdict transitions only when G1 exists and a Phase 7 package is supplied.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S9 specifies the procedures for the transition. It does not perform the transition. The verdict is preserved in the contract, the procedures, the cadence docs, and the sealed-state attestation. The governance agenda is the `pending` rows; the maintenance cadence is the recurring work; the transition requires G1 and a Phase 7 package, neither of which S9 supplies. The sealing plan is complete; the governance work is the plan's successor.
