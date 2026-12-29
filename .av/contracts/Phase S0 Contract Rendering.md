<!-- s5-tensor: lambda=0.1011 irreducible=true transmission=local -->
# Phase S0 (Fresh) — Contract Rendering and Baseline Pipeline Audit

**Status:** Contract only. The S0 contract renders to the audit script, baseline file, CI job, and docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Supersedes:** the prior S0 expansion. This version accounts for the typewriter layer, the cone-as-family-of-instances, and the `.av`-native reframe.
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S0 is

S0 is a **contract**, not a plan. It says: *this repo has a pipeline; the pipeline's jobs are checks; every check has a cone-instance, a path, an assertion, and a status; the S0 contract renders to the files that measure this.*

Three things S0 has inherited that the prior version did not:

1. **The typewriter is the layer beneath S0.** S0 is its first contract. The plan S0–S8 is a set of contracts; the typewriter renders them. If the typewriter does not exist, S0's contract is the specification for the renderer that would produce S0's outputs.
2. **The cone is a family of instances**, not one object. Each pipeline job checks one (or more) instances: Lean4 verification, Kuramoto contraction, SQD exactness, cursor positioning, tensor dependency, canonical addressing, or attestation. A job's status is per-instance.
3. **`.av` is the source format.** Jobs read `.av/contracts/` and `.av/library/`, not `crates/` or `lean/`. Pre-restructure paths are classified as `legacy` and are S6's work list.

S0 does not fix, rename, or simplify. It measures. The temptation to fix while auditing is the failure mode: an audit that fixes cannot be checked, because the "before" state is gone.

---

## 2. The audit's six fields

Every job gets six fields. The fifth is new: the **cone-instance** classification.

| Field | Definition |
|---|---|
| `job` | `workflow.yml/job-name` (with matrix dims if applicable), `justfile/recipe-name`, external check name, or branch-protection rule target |
| `path_read` | The filesystem or service paths the job reads, resolved at run time; `(resolved: absent)` when resolution fails; `N/A` for service-only jobs (declared separately) |
| `assertion` | What the job checks, stated as "X is true" — not what its name says, not what its docs say |
| `instance` | Which cone-instance the assertion checks: `lean4` / `kuramoto` / `sqd` / `cursor` / `tensor` / `canonical` / `attestation` / `mixed` / `none` |
| `name_matches_assertion` | Boolean + `overclaim_note` when false |
| `status` + `blocker` / `skip_reason` / `fixable` | One of four statuses (below) |

**The `instance` field is load-bearing.** It is the connection between the pipeline and the architecture. A job that checks Lean4's verification cone is a different kind of check than a job that checks Kuramoto's contraction cone. Conflating them — naming a job `verify` when it only checks one instance — is the naming-pattern failure at the instance layer.

The `mixed` instance is for jobs that check more than one. The `none` instance is for jobs that check pipeline hygiene (whitespace, formatting) and don't check any cone.

---

## 3. The four statuses, cone-instance-aware

| Status | Runs? | Passes? | What it means | Required fields |
|---|---|---|---|---|
| `green` | Yes | Yes | Job ran; the instance's check passed | `overclaim_note` if `name_matches_assertion: false` |
| `red` | Yes | No | Job ran; the instance's check failed | `blocker`: what would fix it |
| `declared-skip` | No | — | By design | `skip_reason`: the design decision |
| `blocked` | No | — | Cannot run | `blocker`: the absent input or unmet dependency; `fixable`: yes/no/unknown |

"Pre-existing" is not a status. It is a `blocker` field on a `red` or `blocked` row. A red without a named blocker is a red that no one is tracking.

The instance-level consequence: a job that checks multiple instances and passes for one but fails for another is **not** `green`. It is `red` on the failing instance, with the passing instances noted in the `assertion` field. A job that checks Lean4 verification and SQD exactness is two checks; the row reflects the weaker of the two.

---

## 4. The path classification (S6's work list)

| Class | Examples | S6 impact |
|---|---|---|
| **`av_native`** | `.av/contracts/`, `.av/library/` | None — already in the target format |
| **`legacy-in-tree`** | `crates/`, `lean/`, `av.lock.schema.json`, `benches/`, `justfile` | Restructured to `.av/` paths |
| **`external-path`** | `/run/media/.../compliance-verification` | Relocated or parameterized; not restructured |
| **`service`** | GitHub API, Scorecard endpoint, `api.tinyurl.com` | Unchanged by restructure; dependency declared |

Every row's `path_read` is classified. A job with multiple paths gets the classification of its dominant input, with the others noted. The classification is the S6 work list: `legacy-in-tree` rows are what S6 restructures.

---

## 5. The pre-populated inventory

The audit will find more; this is the starting list from the conversation.

| `job` | `path_read` | `assertion` | `instance` | name↔assertion | status | blocker / skip | fixable |
|---|---|---|---|---|---|---|---|
| `cargo test -p sqd` | `crates/sqd/` | 2 tests pass | `sqd` | ✓ | `green` | — | — |
| `cargo test -p gate-decide` | `crates/gate-decide/` | 13 tests pass | `kuramoto` | ✓ | `green` | — | — |
| `cargo test -p phase7-federation` | `crates/phase7-federation/` | 29 tests pass | `mixed` | ✓ | `green` | — | — |
| `cargo test` (unified_coder) | `crates/` | 12 tests pass | `mixed` | ✓ | `red` | LexLean `v4.32.2` not installed | yes |
| `lean SQD.lean` | `lean/SQD.lean`, `lean-toolchain` | Compiles with 4 sorries | `lean4` | ✗ (name implies proves) | `red` | 4 sorries; proofs not established | yes |
| `cargo kani --workspace` | `crates/*/proofs.rs` | 7 harnesses prove | `sqd` + `kuramoto` | ✓ (inventory) | `blocked` | Local export didn't finish | yes |
| `cargo bench` | `benches/` | Benchmarks complete | `none` (perf) | ✓ | `declared-skip` | Runs under `test-full` | — |
| `surface_audit` (`pirtm-mcp`) | `pirtm-mcp/` | Composition shape + residual union | `cursor` | ✓ | `blocked` | Missing sibling crates | yes |
| `surface_audit` (`phase-mirror-mcp`) | `phase-mirror-mcp/` | Composition shape | `cursor` | ✓ | `red` | 2 pre-existing pin failures | yes |
| `audit-apps` | `/run/media/.../compliance-verification` | Template audit | `cursor` | ✓ | `blocked` | Path absent | yes |
| `verify-template` | same | Template verification | `cursor` | ✓ | `blocked` | Path absent | yes |
| `just test-fast` | `justfile` | 16 suites pass | `mixed` | ✓ | `green` | Profile skips Kani and perf | — |
| `just test-full` | `justfile` | All suites pass | `mixed` | — | **undefined** | If absent, this is an S0 finding | — |
| `cargo clippy` | `crates/` | No warnings | `none` | ✓ | `green` | — | — |
| Lean setup workflow | `.github/workflows/` | Lean installed | `none` | ✓ | `green` | — | — |
| PIRTM install workflow | `.github/workflows/` | `gate-decide` built at path | `none` | ✓ | `green` | — | — |
| OSCAL tests | `oscal/` | OSCAL schema valid | `canonical` | ✓ | `green` | — | — |
| `git diff --check` | tree | No whitespace errors | `none` | ✓ | `red` | Trailing whitespace in generated files | yes |
| **typewriter contract** | `.av/contracts/typewriter/` | Typewriter's `(contract, template) → file` renders deterministically | `cursor` | — | **undefined** | If absent, S0's contract is the spec | — |

Two rows are **undefined** in the current tree:
- `just test-full` — if it exists, it is the full profile; if not, the full profile is missing.
- `typewriter contract` — if the typewriter is not yet specified, S0's contract is its specification.

Both are findings, not failures. An `undefined` row means the audit has found something the pipeline does not have.

### Overclaim catalog, pre-populated

- **`lean SQD.lean`** — name implies proof; assertion is "compiles with 4 sorries"; the overclaim is "proves" vs. "compiles." Resolve: rename to `lean-check` with a separate `lean-prove` job, or make the job fail on sorries (visible red).
- **`surface_audit` (blocked)** — name implies audit; the job cannot run because the crate doesn't build. Resolve: unblock, or rename to `surface_audit_pending`.
- **Any job with `instance: mixed` whose name implies a single instance** — e.g., a job named `verify` that checks SQD exactness and Lean4 verification is two checks; the name says one.

---

## 6. The typewriter's own audit

S0's contract is the first contract the typewriter would render. Before the rendering happens, S0 must audit the typewriter itself:

| Question | If yes | If no |
|---|---|---|
| Does the typewriter exist as a specified component? | Audit its contract and renderer | S0's contract is its specification |
| Is its renderer deterministic? | Add to pre-populated inventory | Residual: renderer non-determinism |
| Does it have a contract for its own files (`typewriter.av`)? | Record it as the recursive demonstration | Residual: typewriter not self-hosting |
| Does it have an attestation for its renderings? | Add to `attestation` instance jobs | Residual: no trajectory record |

The typewriter's audit is a sub-table of S0. If the typewriter exists, its rows are part of the pipeline. If it does not, S0's contract names what needs to exist for S0 to render.

---

## 7. The audit's own trust model

**Completeness:** bounded to what the audit script enumerates. The script parses `.github/workflows/*.yml` and `justfile` directly; external checks are enumerated from a declared list; a branch protection rule for a job that no longer exists is flagged. The bounds are stated.

**Reproducibility:** the script is deterministic; same tree → same output. The output is content-addressed (`sha256:`), and the hash is recorded in the commit message and a companion file.

**Re-runnability:** the audit runs on every PR and diffs against the S0 baseline. New jobs appear as additions; removed jobs as removals; status changes as changes. The diff is posted as a PR comment.

**Who audits the auditor:** the script is checked in (`docs/ci-audit/audit.sh` or equivalent), versioned, reviewed, and tested against a sample (the current tree produces a known table; a deliberate change produces a known diff).

---

## 8. The output format

`docs/ci-audit/S0-BASELINE.md`:

```markdown
# S0 Baseline Pipeline Audit

Generated: <timestamp>
Tree: <commit sha>
Script: docs/ci-audit/audit.sh @ <version>
Hash: sha256:<content hash>

## Summary
- Jobs: N green / N red / N declared-skip / N blocked / N undefined
- Overclaims: N
- Cone-instance coverage: lean4=N, kuramoto=N, sqd=N, cursor=N, tensor=N, canonical=N, attestation=N, mixed=N, none=N

## Jobs

| job | path_read | assertion | instance | name_matches_assertion | status | blocker / skip / fixable |
|---|---|---|---|---|---|---|

## Overclaim catalog
- ...

## Blocker catalog
- `<blocker>`: affects `<jobs>`; instance: `<instance>`; fixable: `<yes/no/unknown>`

## Skip catalog
- `<skip_reason>`: affects `<jobs>`; profile: `<profile>`

## Undefined
- `<job>`: what is missing; what would define it

## Path classification
| job | path_class | S6 action |
|---|---|---|

## Typewriter audit
| Question | Answer | Residual |
|---|---|---|

## Out of scope
- ...

## Known gaps
- External checks enumerated from declared list
- Matrix instances recorded as rows
```

---

## 9. Failure modes specific to this S0

| Failure | Countermeasure |
|---|---|
| **Instance misclassification** — a job checking Lean4 recorded as `mixed` to avoid naming the red | The `instance` field is the primary classification; a job with a single instance is `mixed` only if it also checks pipeline hygiene, never to avoid naming the failing instance |
| **Path resolution assumed** — `path_read` is the YAML path, not the resolved path | Record `(resolved: absent)` when resolution fails |
| **Overclaim miss** — a job whose name overclaims recorded as `✓` | The overclaim catalog checklist, applied to every `true` |
| **One-time snapshot** | The audit runs on every PR and diffs against S0 |
| **Undefined treated as blocked** | `undefined` is a finding; `blocked` is a state. A job that doesn't exist is `undefined`, not `blocked` |
| **Typewriter presumed** | The typewriter audit is a real sub-table; if the typewriter does not exist, S0's contract is its specification |
| **Fix-while-auditing** | Measurement only; changes are S1+ |
| **"Is" vs. "should be"** | The audit measures what the pipeline *does*; "should be" is S1–S6's work |

---

## 10. What S0 establishes and does not establish

**Establishes:**
- A complete inventory of pipeline jobs with six fields per row.
- The cone-instance classification: which job checks which instance.
- The overclaim catalog: jobs whose names say more than their assertions.
- The blocker catalog with fixability: which blockers are S1 items and which are declared external dependencies.
- The skip catalog: which jobs are deliberately deferred and why.
- The path classification: S6's work list.
- The typewriter audit: whether the layer beneath S0 exists, and if not, its specification.
- A content-addressed baseline against which S1–S8 are diffed.

**Does not establish:**
- That the pipeline is a spec. It establishes what the pipeline *is*.
- That every job is correctly named. It identifies mismatches; S1 resolves them.
- That the typewriter exists. If it does not, S0's contract is its specification; S0 does not build it.
- That every residual is CI-visible. It enumerates the residuals it finds; S7 consolidates them.
- That the audit is complete. It is bounded by what the script enumerated; the bounds are declared.

---

## 11. Handoff to S1

Every S1 action traces to an S0 row:

| S0 row | S1 action |
|---|---|
| `green` | Add to branch protection |
| `red`, `fixable: yes` | Fix, or open S1 item with blocker |
| `red`, `fixable: no` | Declare as external dependency |
| `declared-skip` | Re-verify reason; carry into S1 profile |
| `blocked`, `fixable: yes` | Unblock |
| `blocked`, `fixable: no` | Declare as external dependency |
| `undefined` | Define, or declare as out of scope |
| `name_matches_assertion: false` | Rename job or strengthen assertion |

No S1 action exists without an S0 row it resolves.

---

## 12. Acceptance criteria

- **S0.1** — Every job in workflows, CI-invoked just recipes, external checks, and branch protection rules is enumerated with all six fields. Completeness is bounded by the workflow YAML parse and the declared external-check list; both bounds are stated.
- **S0.2** — Every status is exactly one of `green` / `red` / `declared-skip` / `blocked`; `undefined` is a fifth value reserved for jobs that don't exist. Every `red` has a `blocker`; every `declared-skip` a `skip_reason`; every `blocked` a `blocker` and a `fixable`.
- **S0.3** — Every `name_matches_assertion: false` appears in the overclaim catalog with what the name implies vs. what the assertion establishes.
- **S0.4** — Every row has a `path_class`; the S6 work list is the `legacy-in-tree` rows.
- **S0.5** — The typewriter audit is a real sub-table: if the typewriter exists, its rows are in the inventory; if not, S0's contract names its specification as the next contract to render.
- **S0.6** — The audit script is checked in, versioned, tested against a sample, and runs on every PR as a diff against the baseline.
- **S0.7** — The output is content-addressed (`sha256:`), recorded in the commit message and a companion file.

---

## 13. One sentence

> *S0 is a contract, not a plan — it renders to the audit script, the baseline file, the CI job, and the docs — and it measures every pipeline job with six fields (job, path_read, assertion, cone-instance, name_matches_assertion, status+blocker/skip/fixable), classifies each job's check by which cone-instance it exercises (lean4 / kuramoto / sqd / cursor / tensor / canonical / attestation / mixed / none), audits the typewriter as the layer beneath itself, and treats `undefined` as a distinct finding from `blocked` because a job that doesn't exist is not a job that can't run.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S0 measures. It does not simplify, does not rename, does not resolve blockers, does not build the typewriter, does not close residuals. Every subsequent phase reads its rows. The `NOT_EVALUATED` verdict is preserved because the pipeline audit is a state, not a verdict — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, not when the pipeline is measured.
