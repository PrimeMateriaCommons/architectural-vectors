<!-- s5-tensor: lambda=0.0573 irreducible=true transmission=local -->
# Phase S7 — Residual Register Consolidation and CI-State Mapping

**Status:** Contract. The S7 contract renders to the residual inventory script, the CI-state mapping, the consolidated register, the register audit test, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S0 (the pipeline audit; the not-established list), S1–S6 (every phase produces residuals; S7 consolidates them), S6 (the restructured tree is where the register lives).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S7 is

S1–S6 established checks and declared residuals. The residuals live in scattered files: `RESIDUALS.md` in individual crates, `frontier.toml` in the polyglot directories, ADR-declared residuals in their "Consequences" sections, the not-established list in the README, the blocker/skip fields in S0's baseline. **A residual that lives only in a docs file is invisible to CI.** S7 makes every residual visible as a CI state, or declares it as not-check-shaped.

S7 does not close a single residual. It does not fix a single blocker. It does not resolve a single not-established item. **It makes the residual register an artifact the pipeline enforces, not a document the pipeline ignores.**

The distinction S7 makes precise:

| Before S7 | After S7 |
|---|---|
| A residual is declared in `RESIDUALS.md` | The residual has a row in the consolidated register with a CI state |
| A residual is "known" by the team | The residual is referenced from `README.md` and diffed per release |
| A residual has no visibility on CI | A CI job checks the register's completeness and accuracy |
| A residual's status is prose | A residual's status is one of six values (see §3) |

The consolidation's rule: **every residual appears in the register; every register entry has a source; every register entry's state is verifiable.**

---

## 2. The residual taxonomy — check-shaped vs. non-check-shaped

Not every residual is a check. The prior phases conflated these; S7 separates them.

**Check-shaped residuals** can become CI jobs. Examples:
- `sqd` Lean↔Rust correspondence — a test would check it
- `crates/sqd/` test count — a CI job runs the tests
- `compute_digest` RFC 8785 conformance — a test against JCS vectors
- `docs/adr/` tensor headers — the S5 hook checks them
- `pirtm-mcp` surface_audit — the job exists, blocked on sibling crates

**Non-check-shaped residuals** cannot become CI jobs because their resolution depends on something outside the repo. Examples:
- The chain verdict is `NOT_EVALUATED` — requires a Phase 7 package and an authority
- G1 governance owner — requires a governance act
- License legality — requires a legal determination
- Receipt soundness — requires the ZK system's soundness, which is not verifiable by the chain
- Consumer verifier correctness — requires the consumer's implementation
- Generation-level DDC — requires a Phase 6 witness that does not exist
- Revocation reach — requires a revocation protocol that does not exist

**The distinction matters.** A check-shaped residual that is not a CI job is invisible; a non-check-shaped residual that is forced into a CI job is a false claim (the job would pass or fail based on something that isn't the residual). S7 maps check-shaped residuals to CI states and declares non-check-shaped residuals as such.

---

## 3. The six states

Every residual is exactly one of six states:

| State | Meaning | Required fields | Is it a check? |
|---|---|---|---|
| **`green`** | The check exists and passes | Enforcing job | Yes |
| **`red`** | The check exists and fails | Enforcing job, blocker | Yes |
| **`declared-skip`** | The check exists but is deliberately deferred | Enforcing job, skip_reason | Yes |
| **`blocked`** | The check cannot run because an input is absent | Enforcing job, blocker, fixable | Yes |
| **`not-yet-in-scope`** | No check exists yet; planned | Named next-action | Yes (planned) |
| **`pending`** | The residual is not check-shaped; resolution requires something outside the repo | `resolution_source` (what would close it) | No |

**The first five are check-shaped** — they map to a CI job (existing, deferred, or planned). **The sixth is non-check-shaped** — no CI job can enforce it because its resolution depends on authority, a legal determination, or an external system.

The sixth state has three sub-values:

| `resolution_source` | What would close it | Example |
|---|---|---|
| **`governance`** | A named authority (G1) | Chain verdict `NOT_EVALUATED`; governance authorization |
| **`decision`** | A design decision the team makes | Composition rule (union/intersection); `holo`/`pholo` container decision |
| **`external-system`** | A system outside the repo | Receipt soundness (the ZK system); consumer verifier correctness (the consumer's code) |

A `pending` residual is not a failure. It is an honest declaration that the residual cannot be closed by CI, and naming *what* would close it. The chain verdict is `pending[governance]`; the composition rule is `pending[decision]`; receipt soundness is `pending[external-system]`.

---

## 4. The contract (S7a)

The consolidated register is rendered by the typewriter, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "residuals.register"
acceptance = [
  "every residual source in the tree is enumerated",
  "every enumerated residual has a register row",
  "every register row's state is verifiable (green/red/declared-skip/blocked → job exists; not-yet-in-scope → next-action named; pending → resolution_source named)",
  "no register row is fabricated (every row traces to a source)",
  "the register audit test passes",
]

[typewriter.inputs]
residual_sources = [
  "**/RESIDUALS.md",
  "**/frontier.toml",
  "docs/adr/*.md#residuals",
  "README.md#not-established",
  ".av/residuals/SOURCES.toml",   # explicit list of sources not auto-enumerable
]

[typewriter.outputs.register]
path = ".av/residuals/REGISTER.md"
template = ".av/residuals/REGISTER.md.tmpl"

[typewriter.outputs.inventory_script]
path = "scripts/residuals/inventory.sh"
template = "scripts/residuals/inventory.sh.tmpl"
mode = "0755"

[typewriter.outputs.audit_test]
path = "scripts/residuals/audit.sh"
template = "scripts/residuals/audit.sh.tmpl"
mode = "0755"

[typewriter.outputs.ci_job]
path = ".github/workflows/s7-residuals.yml"
template = ".github/workflows/s7-residuals.yml.tmpl"
```

The inventory script, audit test, and register are **rendered from the contract**. The register is not hand-written; it is generated from the sources. The audit test checks that the generated register is complete and accurate.

---

## 5. The sources (S7b)

Every place a residual can be declared. The inventory script enumerates each:

| Source | Format | What it contains |
|---|---|---|
| `**/RESIDUALS.md` | Markdown table | Per-crate or per-directory residuals |
| `**/frontier.toml` | TOML | Polyglot translation coverage (modeled / declared / refused) |
| `docs/adr/*.md#residuals` | ADR section | Design residuals from architectural decisions |
| `README.md#not-established` | Markdown | The chain's not-established list |
| `docs/ci-audit/S0-BASELINE.md#blocker-catalog` | Markdown table | S0's blocked jobs |
| `docs/ci-audit/S0-BASELINE.md#skip-catalog` | Markdown table | S0's declared skips |
| `docs/ci-audit/S0-BASELINE.md#undefined` | Markdown table | S0's undefined jobs |
| `.av/residuals/SOURCES.toml` | TOML | Explicit list of sources not auto-enumerable (e.g., inline comments marking residuals) |

**The auto-enumeration is bounded.** The inventory script parses the listed sources; a residual declared in a source not in the list is not enumerated. The `SOURCES.toml` is where non-auto-enumerable sources are declared. The bound is stated: "the register enumerates what the sources contain; a source not in `SOURCES.toml` is not audited."

**The `SOURCES.toml` is itself a residual.** If a residual is declared somewhere the inventory script doesn't look, it's invisible. The mitigation: the audit test flags any `RESIDUALS.md`, `frontier.toml`, or `docs/adr/` file that is *not* in the source list — a file that looks like a residual source but isn't audited is a finding.

---

## 6. The register (S7c)

The consolidated register format:

```markdown
# Residual Register

Generated: <timestamp>
Tree: <commit sha>
Script: scripts/residuals/inventory.sh @ <version>
Hash: sha256:<content hash>

## Summary
- Total residuals: N
- green: N
- red: N
- declared-skip: N
- blocked: N
- not-yet-in-scope: N
- pending[governance]: N
- pending[decision]: N
- pending[external-system]: N
- Sources enumerated: N
- Sources declared but not found: N
- Sources found but not declared: N

## Check-shaped residuals

| residual_id | description | source | state | enforcing_job | blocker / skip_reason | fixable |
|---|---|---|---|---|---|---|
| `sqd-lean-rust-correspondence` | Lean↔Rust agreement for sqd | `crates/sqd/RESIDUALS.md#5` | `not-yet-in-scope` | (none) | next-action: implement Lean-executing differential test | — |
| `compute-digest-astral-rejection` | astral keys rejected by schema | `docs/ci-audit/S0-BASELINE.md#blocker` | `blocked` | `test-schema-astral` | no jsonschema available | yes |
| ... | | | | | | |

## Non-check-shaped residuals (pending)

| residual_id | description | source | state | resolution_source | named_resolver |
|---|---|---|---|---|---|
| `chain-verdict` | The chain verdict is NOT_EVALUATED | `README.md#not-established` | `pending[governance]` | G1 (named owner + approval process) | not established |
| `g1-governance-owner` | No authorized actor exists | `README.md#not-established` | `pending[governance]` | governance act | not established |
| `license-legality` | No license legality claim | `README.md#not-established` | `pending[governance]` | legal determination | not established |
| `receipt-soundness` | No receipt soundness claim | `README.md#not-established` | `pending[external-system]` | Poseidon2 / ZK system soundness | external |
| `consumer-verifier-correctness` | No consumer verifier correctness claim | `README.md#not-established` | `pending[external-system]` | the consumer's implementation | external |
| `composition-rule` | Union vs. intersection not chosen | `docs/adr/ADR-NNNN#residuals` | `pending[decision]` | T5 design decision | pending |
| `holo-vs-pholo` | Container decision not made | `docs/adr/ADR-NNNN#residuals` | `pending[decision]` | P0.4 design decision | pending |
| ... | | | | | |

## The preserved not-established list

- No crossing
- No witnessed Phase 6
- No governance authorization
- No license legality claim
- No receipt soundness claim
- No consumer verifier correctness claim
- No generation-level DDC
- No revocation reach

## The preserved line

> Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.

## Sources

- `crates/sqd/RESIDUALS.md` (3 entries)
- `crates/gate-decide/RESIDUALS.md` (2 entries)
- `docs/adr/ADR-0054.md#residuals` (1 entry)
- `README.md#not-established` (8 entries)
- `docs/ci-audit/S0-BASELINE.md#blocker-catalog` (5 entries)
- ...
```

The register has **three sections**:
1. **Check-shaped** — residuals that map to a CI job (green / red / declared-skip / blocked / not-yet-in-scope)
2. **Non-check-shaped** — residuals that cannot map to CI (pending[governance] / pending[decision] / pending[external-system])
3. **The preserved not-established list and the preserved line** — the chain's canonical declarations, reproduced verbatim

The third section is what makes the register the chain's single source of truth. The `NOT_EVALUATED` line and the not-established list are in the register, referenced from `README.md`, and diffed per release.

---

## 7. The register audit (S7d)

The audit test checks the register's completeness and accuracy:

```
1. Completeness:
   a. Enumerate every source (from §5)
   b. Parse each for residual entries
   c. Cross-check against the register: every parsed residual has a register row
   d. Flag any residual that appears in the source but not the register (MISSED)
   e. Flag any register row that has no source (FABRICATED)
   f. Flag any source file that looks like a residual source but is not in SOURCES.toml (UNAUDITED)

2. Accuracy:
   a. For each `green` / `red` / `declared-skip` / `blocked` row:
      - Verify the enforcing job exists in the pipeline
      - Verify the job's current state matches the register's state
   b. For each `not-yet-in-scope` row:
      - Verify the next-action is named
   c. For each `pending[...]` row:
      - Verify the resolution_source is one of governance / decision / external-system
      - Verify the named_resolver is named (even if "not established")

3. The chain declarations:
   a. The not-established list matches `README.md#not-established` byte-identically
   b. The preserved line matches `README.md` byte-identically
```

**What the audit establishes:** the register is complete (no missed residuals, no fabricated ones, no unaudited sources) and accurate (every state matches the job's actual state).

**What it does not establish:** that the residuals are correct, or that the states are the right states. It checks the register's *consistency*, not its *judgment*.

**The audit's own trust model:** the inventory script and audit script are rendered from the contract; they are checked in; they are tested against a sample; the register they produce is content-addressed. The audit script's completeness is bounded by its source enumeration; the bound is in `SOURCES.toml`; a source not in `SOURCES.toml` is flagged by the UNAUDITED check.

---

## 8. CI-state mapping (S7e)

Every check-shaped residual maps to a CI state. The mapping:

| Register state | CI representation |
|---|---|
| `green` | The enforcing job is `green` in S0's audit |
| `red` | The enforcing job is `red` in S0's audit |
| `declared-skip` | The enforcing job is `declared-skip` in S0's audit |
| `blocked` | The enforcing job is `blocked` in S0's audit |
| `not-yet-in-scope` | No enforcing job exists; the next-action is named |

**The register's states and S0's states are the same states.** A `green` residual is a `green` job. A `blocked` residual is a `blocked` job. The register doesn't introduce new states; it maps every residual to the S0 state taxonomy.

**The register's contribution:** the residuals are now *linked to jobs*, not just declared. A developer reading the register sees: "this residual is `green` because job X passes" or "this residual is `blocked` because job Y can't run, blocker Z."

**The `not-yet-in-scope` rows are S1–S6's work list.** Every `not-yet-in-scope` residual is a check that should exist but doesn't. The next-action names what would create it. S1–S6's acceptance criteria are the closing of `not-yet-in-scope` rows.

---

## 9. The non-check-shaped residuals (S7f)

The `pending[...]` rows are the register's honesty about what CI cannot check.

**`pending[governance]`** — the resolution requires an authority:
- The chain verdict `NOT_EVALUATED` (requires G1)
- G1 governance owner (requires the governance act that names the owner)
- License legality (requires a legal determination)
- Governance authorization (requires the named approval process)

**`pending[decision]`** — the resolution requires a design decision:
- Composition rule (union / intersection / parameterized)
- `holo` / `pholo` container decision
- T3's sub-parts definition per language
- S5's per-language tensor computation algorithm (the mechanism is established; the algorithm is per-language)

**`pending[external-system]`** — the resolution requires a system outside the repo:
- Receipt soundness (Poseidon2 / ZK system soundness)
- Consumer verifier correctness (the consumer's implementation)
- Generation-level DDC (requires a Phase 6 witness)
- Revocation reach (requires a revocation protocol)
- `uor-conformance` cross-language vectors (requires the conformance suite to exist)

**A `pending` row is not a failure.** It is a declaration that the residual's resolution is outside CI's reach, with the named source of resolution. The register's job is to make the residual visible and the resolution source named, not to close it.

**The `pending` rows are the governance agenda.** Every `pending[governance]` row is an item that requires G1. When G1 is established, those rows transition to `pending[decision]` (G1 makes the decision) or `green` (G1's decision is implemented and a check is added). The register is the *list of what governance is for*.

---

## 10. The preserved declarations

The register carries two declarations verbatim from `README.md`:

**The not-established list:**
```
No crossing.
No witnessed Phase 6.
No governance authorization.
No license legality claim.
No receipt soundness claim.
No consumer verifier correctness claim.
No generation-level DDC.
No revocation reach.
No PIRTM→LexLean generation pipeline as executable code.
```

**The preserved line:**
```
Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.
```

The audit test (S7d step 3) verifies that these two declarations are byte-identical to their source in `README.md`. A divergence is a finding — the register and the README must not disagree.

**Why byte-identical:** the not-established list and the preserved line are the chain's canonical declarations. If the register says one thing and the README says another, a reader cannot tell which is authoritative. The byte-identical check makes the register the single source, with the README as a reference to it (or vice versa; the direction is declared).

---

## 11. Incremental application

S7 is applied incrementally as S1–S6 complete:

| Stage | Scope | What it consolidates |
|---|---|---|
| **S7-1** | Sources enumeration | `SOURCES.toml` lists every residual source in the current tree |
| **S7-2** | First consolidation | The register has one row per enumerated residual; the audit test passes on completeness |
| **S7-3** | CI-state mapping | Every check-shaped residual has a state (green/red/declared-skip/blocked/not-yet-in-scope) |
| **S7-4** | Non-check-shaped classification | Every pending residual has a `resolution_source` and a `named_resolver` |
| **S7-5** | Preserved declarations | The not-established list and the preserved line are byte-identical to the README |
| **S7-6** | CI job | The audit test runs in CI on every PR; the register diff is posted |
| **S7-7** | Per-release diff | The register is diffed per release; transitions are recorded |

**Each stage is its own S7 run.** The contract's `scope` field changes; the run is content-addressed; the register accumulates. A stage that fails is marked `blocked` with the blocker named.

---

## 12. Cone-instance classification

S7 is a **meta-phase**: it checks the pipeline's residual register, not a cone-instance. The classification:

| Instance | What S7 checks | Where |
|---|---|---|
| **`none`** | S7 is pipeline hygiene — it checks the register's completeness and accuracy, not any cone-instance | S7d |

**No cone-instance applies to S7.** It is not verifying math; it is verifying the register's correspondence to the math's state. The `none` classification is the same as S0's `git diff --check` — a structural check, not a cone check.

S7 does *reference* the cone-instances via the register rows (a residual about Lean4's cone is a `lean4` residual; a residual about contractivity is a `kuramoto` residual), but S7 doesn't *check* those instances. The check is the register's completeness; the instances are what the register enumerates.

---

## 13. The residual register (S7's own)

| Residual | What it is | Status |
|---|---|---|
| **Source enumeration bound** | The register enumerates what `SOURCES.toml` declares; a source not in `SOURCES.toml` is flagged as UNAUDITED, but the flag depends on the audit's source-listing completeness | Declared — the audit's UNAUDITED check is the mitigation |
| **Register as declaration** | The register makes residuals visible; it does not close them | Declared — closing is S1–S6's work |
| **State accuracy** | The register's states match S0's job states; a job that changes state between S0 and S7 is a mismatch | Declared — the audit test (S7d step 2a) catches mismatches |
| **Non-check-shaped residuals** | The `pending` rows are honest declarations, but they are not checks | Declared — the resolution source is named |
| **Preserved declarations** | The not-established list and the preserved line are byte-identical to README | Verified by S7d step 3 |
| **The register's own trust model** | The inventory script and audit script are rendered from the contract; they are checked in and tested | Declared — same discipline as S0's audit script |
| **Cross-cutting residuals** | Residuals that span directories (e.g., "the chain verdict") | `pending[governance]` — the resolution is a governance act |
| **Register size** | The register grows with every residual; a large register is a symptom of many residuals, not a defect | Declared — the size is what it is |
| **Transition tracking** | A residual that transitions from `not-yet-in-scope` to `green` is recorded in the register's diff | Declared — the register is diffed per release |
| **Byte-identical preservation** | The not-established list and the preserved line must not drift | Verified by S7d step 3; a drift is a finding |
| **The register is `pending[decision]` for some design choices** | The composition rule, `holo`/`pholo` decision, etc. | Declared — the decision is named, not made by S7 |

The register's own residuals are declared, not hidden. The largest residual is **source enumeration bound** — the register is complete to what `SOURCES.toml` declares, and the audit's UNAUDITED flag is the mitigation.

---

## 14. What S7 does not establish

| Claim | Why S7 doesn't establish it |
|---|---|
| That the residuals are *correct* | The register makes residuals visible; the residuals themselves are not verified by S7 |
| That the states are the *right* states | The audit checks that the register's state matches the job's state; whether the state is the right judgment is S0's work |
| That the `pending` residuals are *closable* | The resolution source is named; whether it will close them is a governance or external decision |
| That the register is *complete* | It is complete to `SOURCES.toml`; the UNAUDITED flag catches sources not in `SOURCES.toml`, but the audit's source-listing itself is bounded |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |
| That the register replaces the docs files | The register is the *consolidation*; the docs files remain as the sources. The register points at them, it doesn't replace them |
| That the `pending` residuals will ever close | The register names what would close them; whether that happens is a governance or external decision |

---

## 15. Acceptance criteria

- **S7.1** — The residual register contract exists as an `.av` schema; the `residuals.register` contract validates against it.
- **S7.2** — The inventory script and audit script are rendered from the contract; the renderings are byte-identical on two runs.
- **S7.3** — Every residual source in the tree is enumerated; the `SOURCES.toml` lists every source not auto-enumerable.
- **S7.4** — The consolidated register exists at `.av/residuals/REGISTER.md`; every enumerated residual has a row.
- **S7.5** — Every check-shaped residual has a state (green/red/declared-skip/blocked/not-yet-in-scope); every state maps to an S0 job or a named next-action.
- **S7.6** — Every non-check-shaped residual has a `pending[...]` state, a `resolution_source`, and a `named_resolver`.
- **S7.7** — The not-established list and the preserved line are byte-identical to `README.md`; the audit test verifies this.
- **S7.8** — The audit test passes: no MISSED, no FABRICATED, no UNAUDITED (or all are declared as findings).
- **S7.9** — The CI job runs the audit on every PR; the register diff is posted.
- **S7.10** — The register is diffed per release; transitions (not-yet-in-scope → green, blocked → red, pending[decision] → green) are recorded.
- **S7.11** — The register's own residual register is published; every residual is declared.

---

## 16. Failure modes specific to S7

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **MISSED residual** | A residual in a source but not in the register | S7d step 1d |
| **FABRICATED row** | A register row with no source | S7d step 1e |
| **UNAUDITED source** | A file that looks like a residual source but isn't in `SOURCES.toml` | S7d step 1f |
| **State mismatch** | The register says `green` but the job is `red` | S7d step 2a |
| **`not-yet-in-scope` without next-action** | A residual with no plan to close it | S7d step 2b |
| **`pending` without resolution_source** | A residual that's neither check-shaped nor has a named resolver | S7d step 2c |
| **Preserved declarations drift** | The not-established list in the register differs from README | S7d step 3 |
| **Register size explosion** | The register is 10,000 rows because every micro-residual is listed | The source enumeration can aggregate related residuals; the aggregation is declared |
| **Register as a dumping ground** | Everything becomes a residual; nothing is a fix | The `not-yet-in-scope` → `green` transition is the check; a register that never transitions is a register that's not closing anything |
| **Source enumeration incomplete** | `SOURCES.toml` misses a source | The UNAUDITED flag; a source file that looks like a residual source is flagged |
| **Register staleness** | The register doesn't update when a residual closes | The CI job runs on every PR; the register diff catches staleness |
| **Preserved line drift** | The `NOT_EVALUATED` line in the register differs from README | The byte-identical check |
| **Audit script bugs** | The audit misses a MISSED or FABRICATED | The audit script is tested against a sample; a known-bad register fails the test |

---

## 17. Handoff to S8

S7's outputs feed S8 (the sealed state):

| S7 output | S8 use |
|---|---|
| The consolidated register | S8's sealed-state attestation references it; the sealed state's boundary is the register |
| The check-shaped residual states | S8's "every joint that can be sealed is sealed; every residual is declared" claim |
| The `pending` residuals | S8's "what is not sealed" is the `pending` list |
| The preserved declarations | S8's sealed-state attestation carries the `NOT_EVALUATED` line and the not-established list verbatim |
| The transition log | S8's seal-closure record references the transitions since the last release |

The transition: S7 makes the residuals visible; S8 attests the sealed state with the register as its boundary. S8's claim is: "the sealed joints are sealed; the residual register is the complete list of what is not; the `pending` residuals are the governance and external-system boundaries."

---

## 18. One sentence

> *S7 is the consolidation phase — every residual in the tree is enumerated, mapped to one of six states (green / red / declared-skip / blocked / not-yet-in-scope for check-shaped residuals; pending[governance/decision/external-system] for non-check-shaped ones), consolidated into a single register rendered by the typewriter, audited for completeness and accuracy (no MISSED, no FABRICATED, no UNAUDITED), with the not-established list and the `NOT_EVALUATED` line preserved byte-identically — so that every residual is visible as a CI state or a named pending resolution, the register becomes the chain's single source of what is and is not established, and the `pending` rows become the governance agenda.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S7 establishes that every residual is visible. It does not close a single residual. The `pending[governance]` rows remain pending until G1 exists; the `pending[external-system]` rows remain pending until the external systems exist; the `pending[decision]` rows remain pending until the design decision is made. The chain verdict is unchanged because making residuals visible is not the same as resolving them — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, and no register, however complete, supplies that authority.
