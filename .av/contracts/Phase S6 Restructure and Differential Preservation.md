<!-- s5-tensor: lambda=0.0497 irreducible=true transmission=local -->
# Phase S6 — The `.av/` Restructure and Differential Preservation

**Status:** Contract. The S6 contract renders to the target pipeline YAML, the migration script, the differential test, the updated S4/S5 re-runs, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S0's path classification (`legacy-in-tree` is S6's work list), S1 (typewriter renders the target pipeline), S4 (tree hash changes after restructure; S4 re-runs), S5 (tensor headers preserved across the move; aggregates recomputed).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S6 is

S1–S5 changed files *within* the current structure. S6 changes the structure itself. It is the first phase where the tree layout is a claim that must be verified — and the verification is a **differential test**: the restructure preserved the state, or it didn't, and the difference is declared.

The method is pipeline-first, not design-first. The temptation is to design the `.av/` layout and then update the pipeline to read it. That produces the same sprawl the restructure is meant to eliminate. The correct direction is: **design the target pipeline; the target pipeline's paths are the target structure; the diff between current and target pipeline is the work list.**

S6 is also the phase where the earlier phases must survive a move. S4's tree hash changes because `git ls-files` output changes. S5's tensor aggregates change because files move between directories. The differential test is what distinguishes "the restructure preserved the state" from "the restructure broke S4 and S5."

---

## 2. The restructure's three classes of work

Not everything moves. S0's path classification divides the work:

| Class | Examples | S6 action |
|---|---|---|
| **`legacy-in-tree`** | `crates/`, `lean/`, `av.lock.schema.json`, `benches/`, `justfile` | Restructured into `.av/library/` and `.av/contracts/` |
| **`av_native`** | `.av/contracts/`, `.av/library/` (once they exist) | Stay |
| **`external-path`** | `/run/media/.../compliance-verification` | Parameterized by path, not restructured |
| **`service`** | GitHub API, Scorecard, `api.tinyurl.com` | Unchanged |

Cross-cutting directories (`docs/adr/`, `docs/ci-audit/`, `docs/reproducibility/`, `docs/tensor/`, `docs/residuals/`, `scripts/`) stay at repo level — they are forge-level, not per-package. The `.av/` restructure applies to the *implementation* and its *contracts*, not to the cross-cutting documentation.

**The `.av/` layout, once restructured:**

```
.av/
├── README.md              # cone declaration, governance authority (template T1 pattern)
├── LICENSE
├── LICENSE-Ξ
├── .av.lock               # manifest hash, cone root hash, artifact digest
├── contracts/             # OSCAL-shaped verification obligations
│   ├── catalog.toml       # admitted axioms + their meanings
│   ├── profile.toml       # this package's cone
│   ├── plan.toml          # acceptance criteria (SAP)
│   ├── results/           # per-obligation attestations (SAR)
│   └── evidence/          # content-addressed references
├── library/               # implementation
│   ├── manifest.toml      # package manifest (pirtm.toml-equivalent)
│   ├── src/               # .pirtm, .rs, .lean sources (whichever the package uses)
│   └── tests/             # acceptance vectors
└── build/                 # generated artifacts (gitignored)
```

Seven top-level entries, three directories. That is the Rust footprint. OSCAL's assessment hierarchy is in `contracts/` — in TOML/MD, not OSCAL XML (the "simplicity" constraint from the earlier turn).

---

## 3. The contract (S6a)

The target pipeline is rendered by the typewriter, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "pipeline.target"
acceptance = [
  "every target job reads a path inside .av/",
  "every legacy-in-tree path is either moved or declared external",
  "the differential test confirms the residual register is byte-identical (or differences declared)",
  "the test counts match the S0 baseline (or differences are declared)",
  "S4's tree hash is recomputed and attested after restructure",
  "S5's cone check passes on the new layout",
]

[typewriter.inputs]
current_pipeline = ".github/workflows/*.yml"
s0_baseline = "docs/ci-audit/S0-BASELINE.md"
legacy_in_tree = "docs/ci-audit/S0-BASELINE.md#path-classification"

[typewriter.outputs.target_pipeline]
paths = [".github/workflows/*.yml"]
template = ".github/workflows/target.yml.tmpl"

[typewriter.outputs.migration_script]
path = "scripts/migration/restructure.sh"
template = "scripts/migration/restructure.sh.tmpl"
mode = "0755"

[typewriter.outputs.differential_test]
path = "scripts/migration/differential-test.sh"
template = "scripts/migration/differential-test.sh.tmpl"
mode = "0755"

[typewriter.outputs.docs]
path = "docs/migration/README.md"
template = "docs/migration/README.md.tmpl"
```

The migration script and differential test are **rendered from the contract, not hand-written**. The contract is the specification of the move; the scripts are its executable form.

---

## 4. The diff (S6b)

The current pipeline vs. the target pipeline. Every S0 row is classified:

| S0 row | Classification | Target action |
|---|---|---|
| `cargo test -p sqd` (reads `crates/sqd/`) | `legacy-in-tree` | Move to `.av/library/sqd/`; job path updated |
| `cargo test -p gate-decide` (reads `crates/gate-decide/`) | `legacy-in-tree` | Move to `.av/library/gate-decide/` |
| `lean SQD.lean` (reads `lean/SQD.lean`) | `legacy-in-tree` | Move to `.av/library/lean/SQD.lean` |
| `surface_audit pirtm-mcp` | `legacy-in-tree` | Move to `.av/library/pirtm-mcp/` |
| `audit-apps` (reads `/run/media/.../compliance-verification`) | `external-path` | Parameterized by `$PRIME_ROOT`; not moved |
| `git diff --check` | `service` (tree-level) | Unchanged |
| Scorecard, CodeQL | `service` | Unchanged |

The diff is a table with one row per S0 row, each with its classification and its action. The **target pipeline** is the set of jobs with updated paths. The **work list** is the `legacy-in-tree` rows.

**The diff is the contract for the move.** A file that is not in the diff is not moved; a file that is in the diff must be moved to the path the diff declares. The contract and the move are the same artifact.

---

## 5. The restructure (S6c)

The migration script's steps:

```
1. Create .av/, .av/contracts/, .av/library/, .av/build/
2. Move each legacy-in-tree path to its target:
   - crates/sqd/          → .av/library/sqd/
   - crates/gate-decide/  → .av/library/gate-decide/
   - crates/pirtm-*/      → .av/library/pirtm-*/
   - lean/SQD.lean        → .av/library/lean/SQD.lean
   - benches/             → .av/library/benches/
   - av.lock.schema.json  → .av/contracts/schemas/av.lock.schema.json
   - justfile             → .av/library/justfile (or top-level, if forge-level)
3. Write .av/README.md with the cone declaration
4. Write .av/contracts/catalog.toml, profile.toml, plan.toml
5. Move the existing attestations to .av/build/attestations/ (or reference them)
6. Update imports (Rust `use`, Lean `import`) to the new paths
7. Update the pipeline YAML to read the new paths
8. Move the tensor headers with their files (S5 preservation)
9. Run the differential test
```

**The import updates are the load-bearing step.** Moving a file without updating the imports that reference it breaks the build. The diff includes the import changes: for every `use crate::X` referring to a moved file, the new path is recorded.

**The tensor headers move with their files.** S5's headers are part of the file content; moving the file preserves the header. But S5's *aggregate* is per-directory; moving files between directories changes the aggregate. That is the differential test's job: the aggregate is recomputed, and any difference is declared.

---

## 6. The differential test (S6d)

The acceptance criterion. The test answers: did the restructure preserve the state?

```
1. Snapshot before restructure:
   - The full residual register (all RESIDUALS.md, frontier.toml, ADR-declared residuals, not-established list)
   - The test counts from S0's baseline (2 sqd + 13 gate-decide + 29 phase7-federation + ...)
   - S4's tree hash (at the pre-restructure commit)
   - S5's tensor aggregate for `docs/adr/` (the state before restructure)

2. Restructure the tree.

3. Snapshot after restructure:
   - The full residual register (should be identical, or differences declared)
   - The test counts (should match, or differences declared)
   - S4's tree hash (will differ — the tree changed by design; S4 re-runs and the new hash is attested)
   - S5's tensor aggregate for `docs/adr/` (should match, or differences declared)

4. The test passes if:
   - Residual register: byte-identical OR every difference is declared (resolved / moved / new)
   - Test counts: identical OR every change is declared
   - S4 tree hash: new attestation exists for the new commit
   - S5 tensor aggregate: identical OR every difference is declared
   - All jobs in the target pipeline are green / declared-skip / blocked-with-named-blocker
```

**The residual register is the load-bearing comparison.** Every residual from the pre-restructure state must either remain (byte-identical), be resolved (declared: "this residual was closed by the restructure"), or be moved (declared: "this residual moved from path A to path B"). A residual that disappears without a declaration is a restructure that lost it — the naming-pattern failure at the directory level.

**The S4 tree hash *will* change.** The restructure changes `git ls-files` output, so the Merkle root changes. This is not a failure — it is the expected consequence of a structure change. The test confirms that a *new* S4 attestation exists for the new commit, signed and logged. S4's residual register entry after restructure: "the tree hash changed; the change is the restructure, not a content change; the new tree is attested."

**The S5 tensor aggregate is the tricky one.** If a file moves from `crates/sqd/` to `.av/library/sqd/`, its tensor header moves with it, but its *dependency relation* to other files might change (import paths, link targets). The aggregate `(A, λ)` is recomputed for the new directory structure. The test confirms: the tensor state is either identical (the dependency relation is preserved) or the difference is declared (the restructure changed a dependency, and the new state is the intended one).

---

## 7. The `canonical`-instance check (S6e)

The restructure is the first phase where the `canonical` cone-instance is load-bearing at the tree level. The canonicalization question:

**Does moving a file change its `compute_digest`?**

`compute_digest` operates on file *content*, not on paths. Two files with the same content have the same digest regardless of path. So moving `crates/sqd/src/lib.rs` to `.av/library/sqd/src/lib.rs` does not change the file's content digest.

**But the tree hash (S4) includes paths in its leaves.** Moving a file changes `(path, content_hash)` pairs, so the tree hash changes. That's declared (§6).

**What about the `pirtm.lock` / `.av.lock`?** If the lockfile pins a file by path + digest, moving the file changes the path. The lockfile must be regenerated after the move. The new lockfile pins the new paths with the same content digests. The differential test confirms: the lockfile's content digests match the pre-restructure content digests; only the paths changed.

**The residual:** if any lockfile or attestation pins by path + digest as an *identity* (not as a reference), the restructure breaks the identity. The check: does the pin use content-hash-only (identity preserved) or path+content-hash (identity broken by restructure)? The `.av.lock` schema should use content-hash-only for identity, path for reference. The restructure test confirms.

---

## 8. The target pipeline as spec — the `.av/` structure follows

The reverse-engineering's claim: the structure is the union of the pipeline's paths. After restructure, the target pipeline reads:

```
.av/contracts/catalog.toml
.av/contracts/profile.toml
.av/contracts/plan.toml
.av/contracts/results/*.json
.av/contracts/evidence/*
.av/library/manifest.toml
.av/library/src/**
.av/library/tests/**
.av/build/attestations/*
.av/README.md
.av/.av.lock
```

Every path is inside `.av/`. Every job reads one of those paths. **The `.av/` structure is the target pipeline's path set.** The diff is the work list; the target pipeline is the spec; the structure is what the spec declares.

**What this means for the "is `.av/` the right structure?" question:** the question is not answered by design judgment. It is answered by: "does the target pipeline read only `.av/` paths, and does every job's check pass?" If yes, the structure is what the pipeline reads. If a job reads something outside `.av/`, either the job is a cross-cutting job (docs, CI config) or the structure is incomplete.

**The cross-cutting paths stay at repo level.** `docs/adr/`, `docs/ci-audit/`, `docs/reproducibility/`, `docs/tensor/`, `docs/residuals/`, `scripts/`, `.github/` — these are not inside `.av/` because they're not *this package's* implementation. They are the forge's cross-cutting artifacts. The pipeline reads them at repo level, not at `.av/` level.

The distinction: **`.av/` is a package; the repo is the forge.** Multiple `.av/` packages can coexist in one repo; the forge wraps them. S6 restructures *one package* (the primary one) into `.av/`.

---

## 9. Incremental application

S6 is applied in stages, each with its own differential test:

| Stage | Scope | Differential test |
|---|---|---|
| **S6-1** | Restructure `crates/sqd/` → `.av/library/sqd/` | 2 tests match; residual register matches; lockfile digest preserved |
| **S6-2** | Restructure `crates/gate-decide/` → `.av/library/gate-decide/` | 13 tests match; residual register matches |
| **S6-3** | Restructure `crates/phase7-federation/` → `.av/library/phase7-federation/` | 29 tests match |
| **S6-4** | Restructure `crates/pirtm-*/` → `.av/library/pirtm-*/` | Per-crate tests match; blockers resolved or declared |
| **S6-5** | Restructure `lean/` → `.av/library/lean/` | Lean jobs' status matches |
| **S6-6** | Restructure `av.lock.schema.json` → `.av/contracts/schemas/` | Schema validation matches |
| **S6-7** | Write `.av/README.md`, `contracts/catalog.toml`, `profile.toml`, `plan.toml` | The package's declarations exist; the typewriter's contract validates |
| **S6-8** | Update the target pipeline to read `.av/` | All jobs green / declared-skip / blocked |

**Each stage is its own S6 run.** The contract's `scope` field changes; the run is content-addressed; the register accumulates. A stage that fails is marked `blocked` with the blocker named; the next stage proceeds if it doesn't depend on the blocked one.

**The end state (S6-8) is the full restructure.** "The primary package is in `.av/`; the target pipeline reads only `.av/` paths for the package's implementation; the cross-cutting docs and CI remain at repo level; every job is green / declared-skip / blocked."

---

## 10. Cone-instance classification

S6 exercises:

| Instance | What S6 checks | Where |
|---|---|---|
| **`canonical`** | File content digests are preserved across the move; the tree hash changes only because paths changed, not because content changed | S6d's lockfile check, S6e |
| **`cursor`** | The restructure is a cursor move: the typewriter positions files in the new layout; the pipeline reads the new positions | S6a, S6b |
| **`attestation`** | The new pipeline's jobs and the restructured files are attested (S2); S4 re-attests the new tree | S6d, S6e |
| **`tensor`** | S5's headers are preserved across the move; the aggregates are recomputed; differences are declared | S6d's tensor check |
| **`mixed`** | The full restructure check exercises all instances | S6d |

S6 does not exercise `lean4`, `kuramoto`, or `sqd` as *primary*. Those are per-artifact checks (S0's green/red states); S6 preserves their results but does not re-run them (except where the restructure changed a dependency).

---

## 11. The residual register

| Residual | What it is | Status |
|---|---|---|
| **Path-dependent digest inputs** | If `compute_digest` includes paths, moving files changes digests. The check: `compute_digest` operates on content only; path is a reference, not identity | Established by S6e — content digests preserved, paths changed |
| **Tree hash change** | The restructure changes `git ls-files`, so S4's tree hash changes | Declared — S4 re-runs, new attestation signed |
| **Tensor aggregate change** | Moving files between directories changes the folder aggregate | Declared — differences are recorded in S6d's tensor check |
| **Dependency relation change** | Import paths change; the tensor's `A` matrix may change | Declared — the new `A` is the intended one; the difference is recorded |
| **Lockfile staleness** | The lockfile's paths change; content digests don't | Declared — lockfile regenerated; content-digest preservation is checked |
| **Cross-cutting directories don't move** | `docs/`, `scripts/`, `.github/` stay at repo level | Declared — the forge wraps the package |
| **Import update coverage** | Moving a file without updating its importers breaks the build | The differential test: every job that was green before is green after, or the difference is declared |
| **Multiple packages** | If the repo has multiple `.av/` packages, S6 restructures only one | Declared — the primary package is restructured; other packages get their own S6 runs |
| **`.av/` layout is a design decision** | The exact structure of `contracts/` and `library/` is not prescribed by S6; it's declared in the contract | Declared — the contract's layout is S6's output, not its input |
| **Target pipeline's completeness** | The target pipeline is the spec; if it's incomplete, the structure is incomplete | Declared — a job that should exist but doesn't is a finding |
| **Differential test's coverage** | The test compares the residual register, test counts, tree hash, tensor aggregate | Declared — what's not compared is not verified |
| **Restructure's reversibility** | The restructure is a git operation; it can be reverted | Declared — the migration script is idempotent and reversible |

The residual register is the honest boundary. The largest residual is **dependency relation change** — moving files changes import paths, which changes the `A` matrix, which changes the tensor aggregate. The new state is the intended one, but the difference must be recorded.

---

## 12. What S6 does not establish

| Claim | Why S6 doesn't establish it |
|---|---|
| That `.av/` is the *right* structure | It establishes that the target pipeline reads it and the tests pass; "right" is a design judgment |
| That the restructure preserved *all* behavior | The differential test compares the residual register and test counts; behavior outside those is not compared |
| That the tree hash is *stable* across restructures | The tree hash changes when the structure changes; stability is a property of identical trees, not of the restructure process |
| That the target pipeline is *complete* | It establishes what the target pipeline reads; a job that should exist but doesn't is a finding, not a closure |
| That the cross-cutting directories are *unchanged* | They are not moved; whether they should be is not S6's scope |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |

---

## 13. Acceptance criteria

- **S6.1** — The target pipeline contract exists as an `.av` schema; the `pipeline.target` contract validates against it.
- **S6.2** — The typewriter renders the migration script, the differential test, and the docs; the renderings are byte-identical on two runs.
- **S6.3** — Every S0 row is classified (moved / stayed / external / service); the diff is checked in.
- **S6.4** — The migration script is idempotent: running it twice produces the same state.
- **S6.5** — The differential test passes: residual register byte-identical or differences declared; test counts match or differences declared; S4 tree hash re-attested; S5 tensor aggregate matches or differences declared.
- **S6.6** — Every job in the target pipeline reads a path inside `.av/` (for the package's implementation) or a cross-cutting path at repo level; no job reads a stale `crates/` or `lean/` path.
- **S6.7** — Every job in the target pipeline is `green`, `declared-skip`, or `blocked-with-named-blocker`; no `undefined`.
- **S6.8** — The new S4 tree attestation is signed and logged.
- **S6.9** — The tensor aggregates for the restructured directories are recomputed; differences from the pre-restructure state are declared.
- **S6.10** — The residual register is published; every residual is declared; the cross-cutting directories are documented as staying at repo level.

---

## 14. Failure modes specific to S6

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Import not updated** | A file moves; an importer still references the old path; the build breaks | The differential test: green jobs stay green |
| **Residual lost** | A residual disappears from the register because it moved and no one recorded the move | The differential test: register byte-identical or declared |
| **Test count changed** | A test is dropped because the file it tested moved to a path the test runner doesn't scan | The differential test: test counts match or declared |
| **Path-dependent digest** | `compute_digest` includes the path; moving changes the digest; the lockfile breaks | S6e: content digests are path-independent; the check confirms |
| **Tensor aggregate changed silently** | Moving files changes `(A, λ)`; the difference is not declared | S6d's tensor check |
| **Tree hash not re-attested** | The restructure changes the tree; no new attestation exists | S6d: new attestation required |
| **Target pipeline incomplete** | A job that should exist in `.av/` doesn't | The differential test compares the target pipeline to S0's job set |
| **Cross-cutting docs moved by mistake** | `docs/adr/` is dragged into `.av/` | The contract declares which directories are cross-cutting |
| **Lockfile stale** | Paths in `.av.lock` reference old locations | The migration script regenerates the lockfile; the test confirms content digests match |
| **Idempotence failure** | Running the migration twice produces different state | S6.4's idempotence test |
| **Target pipeline reads a mix of old and new paths** | Some jobs updated, some not | The differential test: every job's path is classified |
| **The restructure is irreversible** | No way to roll back if the differential test fails | The migration script is reversible; git history preserves the pre-restructure state |

---

## 15. Handoff to S7

S6's outputs feed S7 (residual register consolidation):

| S6 output | S7 use |
|---|---|
| The restructured `.av/` layout | S7's residual register paths follow the new layout |
| The differential test's results | S7's inventory of residuals starts from the post-restructure register |
| The declared differences | S7's "resolved" and "moved" classifications |
| The target pipeline's job set | S7's CI-state mapping uses the new job set |
| The cross-cutting directories | S7's residual register includes forge-level residuals (which are not in `.av/`) |

The transition: S6 establishes the restructured tree; S7 makes the residual register a CI state rather than a docs file. After S6, the residuals are in the new layout; S7 consolidates them into the unified register with CI states.

---

## 16. One sentence

> *S6 is the phase where the tree layout becomes a claim verified by a differential test — pipeline-first (the target pipeline's paths are the target structure; the diff between current and target pipeline is the work list), applied incrementally (one package at a time, one directory per run), preserving what must survive the move (content digests, residual register, test counts) and declaring what must change (tree hash, tensor aggregate, import paths), with the cross-cutting directories staying at repo level and the target pipeline reading only `.av/` paths for the package's implementation.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S6 establishes that the restructure preserved the state (or that its differences are declared). It does not establish that `.av/` is the right structure, that the target pipeline is complete, or that the restructure improved anything. The chain verdict is unchanged because a structure is a layout, not a governance verdict — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, and no structure, however clean, supplies that authority.
