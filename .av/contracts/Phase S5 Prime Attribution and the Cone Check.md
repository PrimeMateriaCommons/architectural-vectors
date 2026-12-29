<!-- s5-tensor: lambda=0.0500 irreducible=true transmission=local -->
# Phase S5 — Prime Attribution and the Cone Check

**Status:** Contract. The S5 contract renders to the tensor header schema, the telemetry hook (per language), the folder aggregate script, the cone-check CI job, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S4 (tree state identity; S5 changes the tree by adding tensor headers, which invalidates S4's tree hash — see §13), S1 (typewriter renders the cone-check contract), S2 (cone-check outputs are attested).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S5 is

S1–S4 sealed joints on *individual* artifacts: the typewriter's renders, the build attestations, the reproducibility checks, the tree state. S5 seals the *folder* joint — the first phase where the claim is about a collection, not an artifact.

The move is the additive evolution mechanism from the design record:

- **File** = irreducible tensor (header + telemetry hook that recomputes and checks the header)
- **Folder** = composite state assembled from file tensors
- **Addition** = adding a file extends the folder's state
- **Cone check** = the Sentinel Gate's `‖A · diag(λ)‖₁ < 1` in PosRat, applied to the folder state
- **Evolution** = the trajectory of accepted additions

S5 is the phase where the `kuramoto` cone-instance becomes load-bearing in the pipeline. Until now, the contractivity Gate was established as a runtime primitive (the Sentinel Gate); S5 applies it to the codebase itself.

---

## 2. The four sub-layers of S5

S5 is larger than prior phases because it introduces four mechanisms that must work together:

| Sub-layer | What it establishes | Where |
|---|---|---|
| **S5a — Tensor header** | Every tracked file declares its tensor: `{spectral_radius, prime_dimensions, rank, sub_parts}` | Header in each file; schema validates it |
| **S5b — Telemetry hook** | Per-language: recomputes the tensor from the file's content, checks against declared | Per-language hook script; runs on every PR touching the directory |
| **S5c — Folder aggregate** | Assembles `(A, λ)` from the file tensors; A is the dependency adjacency, λ is the spectral radii | Aggregate script; runs on the folder |
| **S5d — Cone check** | `‖A · diag(λ)‖₁ < 1` in PosRat; fails the PR on violation | CI job; rendered by the typewriter (S1) |

Each sub-layer is testable independently; the phase is established when all four work together on one directory.

---

## 3. The contract (S5a)

The cone check is rendered by the typewriter, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "folder.cone-check"
acceptance = [
  "the tensor header schema validates every header in the directory",
  "the telemetry hook recomputes the tensor and matches the declared header",
  "the folder aggregate assembles (A, λ) deterministically",
  "‖A · diag(λ)‖₁ < 1 in PosRat",
  "a deliberately non-contractive addition is rejected",
]

[typewriter.inputs]
directory = "docs/adr/"          # S5 starts here (first directory)
tensor_header_schema = "schemas/tensor-header.schema.json"
telemetry_hook = "scripts/tensor/hook-{lang}.sh"

[typewriter.outputs.cone_check_script]
path = "scripts/tensor/cone-check.sh"
template = "scripts/tensor/cone-check.sh.tmpl"
mode = "0755"

[typewriter.outputs.ci_job]
path = ".github/workflows/s5-cone-check.yml"
template = ".github/workflows/s5-cone-check.yml.tmpl"

[typewriter.outputs.register]
path = "docs/tensor/REGISTER.md"
template = "docs/tensor/REGISTER.md.tmpl"
```

The `directory = "docs/adr/"` field is the **incremental scope**. S5 is applied one directory at a time; `docs/adr/` is first because ADRs are markdown (the telemetry hook's easiest case), they already have structural subsections (the sub-parts definition is natural), and they are the authoritative documents the rest of the repo references.

When `docs/adr/` fully passes, the contract's `directory` field moves to the next directory (`crates/sqd/`, then `crates/gate-decide/`, then the rest). Each directory is its own S5 run; each run is content-addressed; the register accumulates entries.

---

## 4. The tensor header (S5a)

Every tracked file declares its tensor. For markdown files (the `docs/adr/` case), the header is a YAML frontmatter block:

```yaml
---
tensor:
  spectral_radius: 0.5          # declared; hook recomputes and checks
  prime_dimensions: [2, 3]      # primes touched by this file
  rank: 2                       # structural depth (heading levels)
  sub_parts: 5                  # declared; hook recomputes and checks
  sub_part_definition: "sections"  # how sub-parts are counted for this language
  irreducible: true             # file_tensor ≠ sum(sub_part_tensors)
---
```

For Rust files, the header is a `//!` doc-comment block with the same fields. For Lean, `/-! -/`. For `.av`, a `[tensor]` block. The per-language representation differs; the fields are identical.

**Field definitions:**

| Field | Type | Meaning |
|---|---|---|
| `spectral_radius` | non-negative rational (PosRat) | How contractive the file's own dependencies are; a file with no dependencies has λ = 0; a file that is maximally expansive approaches 1 |
| `prime_dimensions` | subset of primes | Which axes the file touches; the primes are declared in `docs/tensor/PRIMES.md` |
| `rank` | non-negative integer | Structural depth: heading nesting levels for markdown, function nesting for Rust, theorem nesting for Lean |
| `sub_parts` | non-negative integer | Number of syntactic sub-components (sections, functions, theorems) |
| `sub_part_definition` | string (enum) | How sub-parts are counted for this language; the enum values are `sections`, `functions`, `theorems`, `blocks` |
| `irreducible` | boolean | `true` iff the file's tensor is not the sum of its sub-parts' tensors |

**The `irreducible` field is a declaration, not a proof.** The hook checks it: it computes the file tensor and the sum of the sub-part tensors; if they're equal, the file is reducible, and the declaration is false. The check is the enforcement; the field is the claim.

---

## 5. The telemetry hook (S5b)

Per-language. Runs on every PR touching the directory. Reads each file, computes `(spectral_radius, prime_dimensions, rank, sub_parts)` from the content, compares to the declared header, fails on mismatch.

**The hook's algorithm per language is a declared residual.** The mechanism (recompute-and-compare) is S5's work; the specific computation is each language's contract. For markdown (the `docs/adr/` case):

| Field | Computation (declared; open to revision) |
|---|---|
| `spectral_radius` | `1 / (1 + number_of_external_links)` — a file with many external references is less contractive |
| `prime_dimensions` | Which primes appear in the file's declared `tensor` block, plus any prime whose keyword appears in the content |
| `rank` | Maximum heading nesting depth (`#` = 1, `##` = 2, ...) |
| `sub_parts` | Number of `##` sections |
| `irreducible` | `tensor != sum(sub_part_tensors)`; sub-part tensors computed by the same algorithm applied to each section |

**The `irreducible` check is the load-bearing one.** A file whose tensor equals the sum of its sub-parts' tensors is a container — its structure adds nothing to the parts. The check catches this: if the ADR's tensor (say `(0.5, {2,3}, rank=2, subs=5)`) equals the sum of its sections' tensors (each section's tensor summed), the file is reducible. If it differs, the file's structure contributes.

**The sub-part definition per language is a residual.** "Sections" for markdown, "functions" for Rust, "theorems" for Lean, "blocks" for `.av`. The hook for each language uses the declared definition. A language whose sub-part definition is not yet declared is `blocked` in S5's scope — the directory can't be checked until the definition exists.

---

## 6. The folder aggregate (S5c)

The folder's `(A, λ)` is assembled from the file tensors:

**A — the dependency adjacency matrix.** `A[i][j] = 1` if file `i` depends on file `j` (imports it, references it, cites it), else `0`. For markdown, dependency = a relative link to another file in the same directory. For Rust, dependency = a `use` statement referring to another file in the same crate. For Lean, dependency = a theorem that references another file's theorem. **The dependency relation is declared per language** (same class as the sub-parts definition).

**λ — the spectral radii vector.** `λ[j]` = file `j`'s `spectral_radius`.

**The aggregate computation is deterministic:**

```
leaves = sorted(git ls-files <directory>)
N = len(leaves)
A = N×N matrix, A[i][j] = 1 if leaves[i] depends on leaves[j] else 0
λ = [leaf.spectral_radius for leaf in leaves]
G = A · diag(λ)          # G[i][j] = A[i][j] * λ[j]
‖G‖₁ = max_j sum_i |G[i][j]|    # induced 1-norm: max column sum
```

**The exact-rational computation is the `sqd` instance.** The matrix operations are in `PosRat` — exact rationals, no floats. This is where S5 exercises the `sqd` cone-instance: the contractivity check is in fixed-point rational arithmetic, and the result is deterministic and reproducible. A float implementation would produce different results on different platforms; PosRat does not.

**The check is `‖G‖₁ < 1`.** If the folder is contractive, the check passes. If not, the folder is in an expansive state — adding files has pushed it outside the admissible region — and the CI job fails the PR.

**The computation is rendered by the typewriter** — `scripts/tensor/cone-check.sh` is the output, not hand-written. The rendering is attested (S2); the cone-check's own provenance is verifiable.

---

## 7. The cone check (S5d)

The CI job:

```
1. Read the directory's contract (S5a) — the directory and the tensor header schema
2. Run the telemetry hook for each language present (S5b) — recompute and check headers
3. Run the aggregate script (S5c) — assemble (A, λ), compute ‖G‖₁
4. If ‖G‖₁ < 1: pass
5. If ‖G‖₁ >= 1: fail, with the named violation:
   - Which column j has the max sum
   - Which files contribute to that column
   - Which λ is the largest contributor
   - The current ‖G‖₁ value (as a PosRat fraction)
6. The result is attested (S2) — a signed attestation of the check
```

**The failure mode is specific, not generic.** A failed check says *which file's addition pushed the folder out* — not just "the folder is non-contractive." That diagnostic is what makes the check useful: the developer sees the tensor contribution that caused the violation.

**The check is fail-closed.** A folder with no tensor headers fails (the check can't compute); a folder with a header that fails the hook's recomputation fails (the header is wrong); a folder with `‖G‖₁ >= 1` fails (the folder is non-contractive). No default-accept behavior.

**The negative control:** a deliberately non-contractive addition. A test file whose tensor would push `‖G‖₁ >= 1` is added; the check must reject it. If the check accepts a deliberately non-contractive file, the check is broken. This is the same shape as S0's negative controls (TS-08, TS-09) and S3's non-deterministic artifact test.

---

## 8. The irreducibility declaration (S5e)

The `irreducible: true` field in the header is a declaration. The hook checks it:

```
file_tensor = compute_tensor(file_content)
sub_part_tensors = [compute_tensor(part) for part in sub_parts(file_content)]
sub_parts_sum = sum(sub_part_tensors)
if declared_irreducible and file_tensor == sub_parts_sum:
    fail("file is reducible: its tensor equals the sum of its sub-parts")
if declared_irreducible and file_tensor != sub_parts_sum:
    pass("file is irreducible")
```

**What "sum of sub-part tensors" means per component:**

| Component | Sum operation |
|---|---|
| `spectral_radius` | Arithmetic addition |
| `prime_dimensions` | Multiset union (duplicates preserved; a prime appearing twice counts twice) |
| `rank` | Maximum (the file's rank ≥ each sub-part's rank) |
| `sub_parts` | — (not summed; it's the count itself) |

**What the check establishes:** the file's tensor is not the sum of its parts' tensors. That is the irreducibility claim. It does not establish *why* the file is irreducible — that's a human judgment about the file's structure. The check verifies the declaration; the declaration's *meaning* is the author's.

**The failure mode:** a file whose declared `irreducible: true` is false — the file is just a container for its sub-parts, and its header claims a property it doesn't have. The hook catches this: if the file's tensor equals the sum of its parts, the irreducibility claim is refuted, and the check fails.

**The default is `irreducible: true`.** A file that is reducible should declare `irreducible: false` explicitly, because it is *not* a unit in the folder's tensor — it's a composition of other units. A reducible file is legitimate (a `README.md` that lists sections may be a genuine container), but it must declare it, not claim irreducibility.

---

## 9. Incremental application

S5 is applied one directory at a time, in this order:

| Step | Directory | Why | Status |
|---|---|---|---|
| **S5-1** | `docs/adr/` | Markdown; ADRs are the authoritative documents | **First** |
| **S5-2** | `docs/` (non-ADR) | Markdown; same hook | After S5-1 |
| **S5-3** | `crates/sqd/` | Rust; the `sqd` instance | After S5-2 |
| **S5-4** | `crates/gate-decide/` | Rust; the `kuramoto` instance | After S5-3 |
| **S5-5** | `.av/contracts/` | TOML; the `.av` format | After S5-4 |
| **S5-6** | `.av/library/` | Mixed-language; depends on per-language hooks | After S5-5 |
| **S5-7** | Every other directory | The end state | After S5-6 |

**Each step is its own S5 run.** The contract's `directory` field changes; the run is content-addressed; the register accumulates. A step is "done" when:
- Every file in the directory has a valid header
- The telemetry hook passes for every file
- The aggregate computation is deterministic (same directory → same `(A, λ)`)
- `‖G‖₁ < 1` for the directory
- The negative control passes

**A step that fails is not a phase failure.** The directory is marked `blocked` with the blocker named (e.g., "`crates/sqd/` telemetry hook not yet implemented for Rust"). The next directory proceeds if it doesn't depend on the blocked one.

**The end state (S5-7) is the full application.** "Every folder and every file has a tensor header; the cone check passes for every folder; the register records every directory's state." Until S5-7, S5 is partial, and the register says so.

---

## 10. Cone-instance classification

S5 is the first phase that exercises **four instances as primary**:

| Instance | What S5 checks | Where |
|---|---|---|
| **`tensor`** | The (A, λ) assembly; the aggregate computation | S5c |
| **`kuramoto`** | The contractivity check `‖G‖₁ < 1` (the Sentinel Gate's mathematical form) | S5d |
| **`sqd`** | The exact-rational computation (PosRat, no floats) | S5c's matrix operations |
| **`cursor`** | The cone check positions generation: adding a file is a cursor move; the check determines whether the move is admissible | S5d's pass/fail |
| **`canonical`** | The tensor header and the aggregate are canonicalized | S5a, S5c |
| **`attestation`** | The cone-check result is attested (S2) | S5d step 6 |

S5 is the first phase where `kuramoto`, `tensor`, and `sqd` are all load-bearing. S0 measured them; S2/S3/S4 referenced them; S5 exercises them.

**The `mixed` instance applies to the full folder check** — it checks all five instances together (tensor, kuramoto, sqd, cursor, canonical). The attestation is a separate row in the inventory.

---

## 11. The residual register

| Residual | What it is | Status |
|---|---|---|
| **Tensor header schema is ours** | `av/tensor-header/v1` is declared here; a v2 format would produce different computations; no external conformance | Declared — format version in the schema |
| **Per-language tensor computation** | The algorithm for computing `(spectral_radius, prime_dimensions, rank, sub_parts)` from content is language-specific and declared | Not established — each language's hook is its own implementation; the mechanism (recompute-and-check) is S5's, the algorithm is per-language |
| **Sub-parts definition** | What counts as a sub-part per language (sections, functions, theorems, blocks) | Declared per language; a language without a definition is `blocked` |
| **Dependency relation** | What counts as "file i depends on file j" per language (links, imports, references) | Declared per language; same class as sub-parts |
| **Irreducibility is a declaration, not a proof** | The hook checks the declaration (file tensor ≠ sum of sub-part tensors); the *meaning* of irreducibility is the author's | Declared — the check verifies the claim, not the intent |
| **Contractivity ≠ correctness** | `‖G‖₁ < 1` is a stability property, not a correctness property | Declared — the cone check is a stability filter, not a truth check |
| **The sum operation is declared** | "Sum of sub-part tensors" uses per-component operations (addition, multiset union, max) that are declared, not universally defined | Declared — the operations are in §8 |
| **Cross-language tensor consistency** | A markdown file's tensor and a Rust file's tensor are not directly comparable | Declared — the tensors are per-language; the aggregate is per-directory |
| **Cone check on the folder, not the trajectory** | The check is `‖G‖₁ < 1` on the current state; the trajectory (the sequence of accepted moves) is not checked | Not S5's scope — the trajectory record is a later phase |
| **Adding a file invalidates S4's tree hash** | S5 adds tensor headers to files; S4's tree hash changes | Declared — the tree hash is a state hash; S4 re-runs after S5's files land |
| **S5's own files are not yet tensor-headed** | The scripts, the CI job, the docs that S5 produces — they're not in a tensor-headed directory yet | Declared — S5-7 covers every directory; until then, S5's own outputs are outside the check |
| **Signing key for the attestation** | The cone-check attestation is signed (S2's discipline) | Inherited from S2 — the key pin is in `pinned-deps.toml` |
| **Determinism of the aggregate** | The `(A, λ)` computation is deterministic *given* the file order; the file order is `sorted(git ls-files)` | Declared — the sort is in the aggregate script |
| **PosRat implementation correctness** | The `sqd` crate's exact-rational arithmetic | Established by `sqd`'s tests (2 passing) — but `sqd`'s Lean↔Rust correspondence remains residual 5 |

The residual register is the honest boundary. The largest residual is **per-language tensor computation** — the mechanism is S5's work; the specific algorithm for each language is each language's contract, and not all are defined.

---

## 12. What S5 does not establish

| Claim | Why S5 doesn't establish it |
|---|---|
| That a contractive folder is *correct* | Contractivity is stability, not correctness |
| That the tensor computation is *faithful* | The hook checks the declaration; the algorithm's faithfulness is a residual |
| That the sub-parts definition is *right* | It is declared; whether it captures the file's real structure is a judgment |
| That the irreducibility check is *meaningful* | It verifies the declaration; the declaration's meaning is the author's |
| That the folder's cone check is *sufficient* | A folder can be contractive and still have a bad file; the check is one filter, not all filters |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |
| That S4's tree hash is still valid | It isn't — adding tensor headers changes the tree hash |

---

## 13. Acceptance criteria

- **S5.1** — The tensor header schema exists as an `.av` schema; every file in `docs/adr/` has a valid header.
- **S5.2** — The telemetry hook for markdown exists; it recomputes `(spectral_radius, prime_dimensions, rank, sub_parts)` for every file in `docs/adr/`; every header passes the recomputation check.
- **S5.3** — The aggregate script assembles `(A, λ)` for `docs/adr/`; the computation is deterministic (two runs → identical output); `‖G‖₁ < 1` in PosRat.
- **S5.4** — The cone-check CI job renders from the contract (via S1); it runs on every PR touching `docs/adr/`; it fails on violation with the named column and contributing files.
- **S5.5** — The negative control passes: a deliberately non-contractive addition is rejected with a diagnostic that names the file and its tensor contribution.
- **S5.6** — The irreducibility check runs: for every file in `docs/adr/`, `file_tensor != sum(sub_part_tensors)`; a file with a false `irreducible: true` declaration fails.
- **S5.7** — The cone-check result is attested (S2); the attestation is signed and logged.
- **S5.8** — The register records the `docs/adr/` run with its `(A, λ)` state and `‖G‖₁` value.
- **S5.9** — S4's tree hash is recomputed after S5's files land; the new tree attestation is signed and logged.
- **S5.10** — The residual register is published; every residual is declared; the per-language computation residuals are named.

---

## 14. Failure modes specific to S5

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Header false declaration** | `spectral_radius` declared as 0.1 but the hook computes 0.5 | The hook recomputes and checks; a mismatch fails the PR |
| **Hook silent failure** | The hook can't parse a file and silently passes | The hook fails on parse error; a file it can't parse is a finding |
| **Irreducibility false declaration** | `irreducible: true` but file tensor = sum of sub-parts | The hook's irreducibility check catches it |
| **Aggregate nondeterminism** | Two runs produce different `(A, λ)` because file order varies | `sorted(git ls-files)` in the aggregate script; test that two runs match |
| **Float in the aggregate** | The matrix operations use floats; `‖G‖₁` varies by platform | PosRat-only; a test asserts no floats are used |
| **Cone check accepts non-contractive folder** | The check has a bug; `‖G‖₁ >= 1` passes | The negative control catches it |
| **Diagnostic is useless** | The failure says "non-contractive" but not which file | The diagnostic names the max column, the contributing files, and the λ |
| **Scope creep** | The hook tries to compute tensors for all languages at once, before any is tested | Incremental: markdown first, then Rust, then `.av` |
| **Missing sub-parts definition** | The hook can't compute irreducibility because the language has no sub-parts definition | The directory is `blocked` with the blocker named; the next directory proceeds |
| **Tree hash staleness** | S5 adds headers; S4's tree hash is stale | S4 re-runs after S5's files land; the new attestation is signed |
| **Cone check on the wrong file set** | The aggregate includes untracked files | `git ls-files` only; test that untracked files are excluded |

---

## 15. Handoff to S6

S5's outputs feed S6 (the `.av/` restructure):

| S5 output | S6 use |
|---|---|
| The tensor header schema | S6's restructured files carry headers in the target format |
| The per-language hooks | S6's restructure preserves hook behavior across the path move |
| The directory's `(A, λ)` state | S6's restructure must produce the same `(A, λ)` after the move, or the difference is declared |
| The register's entries | S6's differential test compares the pre-restructure and post-restructure registers |
| The cone check as a CI job | S6's target pipeline includes the cone check reading `.av/contracts/` |

The transition: S5 establishes the folder-level contractivity check on the *current* tree layout; S6 moves the tree to `.av/` and re-runs the check to confirm the restructure preserves it. The restructure's acceptance includes: the cone check passes before and after, and the `(A, λ)` state either matches or its difference is declared.

---

## 16. One sentence

> *S5 is the additive evolution mechanism — irreducible file tensors with declared headers checked by per-language telemetry hooks, folder states assembled from file tensors as `(A, λ)`, the Sentinel Gate's `‖G‖₁ < 1` in PosRat applied to the folder state, the irreducibility declaration checked rather than proved, applied incrementally starting with `docs/adr/` — and it is the first phase where the `kuramoto`, `tensor`, and `sqd` cone-instances are load-bearing, with the per-language tensor computation as the largest residual.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S5 establishes that a folder is in a contractive state under the declared tensor computation. It does not establish that the folder is correct, that the tensor computation is faithful, or that the irreducibility declaration is meaningful. The chain verdict is unchanged because contractivity is a stability property, not a governance verdict — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, and no contractivity check, however rigorous, supplies that authority.
