<!-- s5-tensor: lambda=0.0622 irreducible=true transmission=local -->
## Phase S4 — Whole-Repository Merkle Attestation

**Status:** Contract. The S4 contract renders to the tree-hash script, the tree attestation, the CI job, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S2 (signed attestations per artifact; S4 references them), S3 (per-artifact reproducibility scopes; S4's tree hash inherits them).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S4 is

S2 established *who built what from which inputs* per artifact. S3 established *whether each artifact rebuilds deterministically*. S4 establishes **the identity of the tree at a commit** — a Merkle root over every tracked file, signed, and transparency-logged — so a consumer can prove they have the exact state the producer had.

S4 is the joint that makes the repo *sealed as a tree*, not just *sealed at individual joints*. It is the first phase where the claim is about the whole, not the parts.

---

## 2. The distinction S4 makes precise

**Content identity vs. state identity.**

| Identity | What it means | Produced by |
|---|---|---|
| **Content identity** | Two artifacts with the same bytes have the same hash | S2/S3 (content addressing) |
| **State identity** | Two trees in the same configuration have the same hash; the same content in a different tree configuration has a *different* hash | S4 (Merkle state hashing) |

These are different properties. A content hash answers "is this the same artifact?" A state hash answers "is this the same tree?" A consumer who has the state hash knows they have the exact tree state the producer had — same files, same paths, same structure. A consumer who has only content hashes knows they have the same *artifacts* but not necessarily the same *tree*.

S4 is the first phase where the state-level identity is established. Every prior phase established content-level identity for individual artifacts.

**The second distinction: source state vs. build state.**

| State | What it covers | How established |
|---|---|---|
| **Source state** | Tracked files at commit C | S4's tree hash |
| **Build state** | Build artifacts produced from the source state | S2's attestations, referenced by S4 |

S4's tree hash covers *source*. The build artifacts are covered by *references* to S2's attestations, which are recorded in the tree attestation. Together they answer: "what tree is this, and what build artifacts came from it?"

The tree hash does not cover build artifacts because build artifacts are *derivable* from the source; including them would make the tree hash depend on the build, which depends on the toolchain, which breaks the "tree hash is stable across toolchain versions" property. Build artifacts are referenced, not included.

---

## 3. The contract (S4a)

The tree hash and tree attestation are rendered by the typewriter, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "tree.merkle"
acceptance = [
  "the tree hash is computed over git ls-files",
  "the tree hash format is deterministic (same tree → same hash)",
  "the tree attestation is signed and transparency-logged",
  "the tree hash references S3's per-artifact reproducibility scopes",
]

[typewriter.inputs]
tracked_files = "git ls-files"
pinned_deps = "pinned-deps.toml"
reproducibility_register = "docs/reproducibility/REGISTER.md"

[typewriter.outputs.tree_hash_script]
path = "scripts/tree-hash/compute.sh"
template = "scripts/tree-hash/compute.sh.tmpl"
mode = "0755"

[typewriter.outputs.tree_attestation]
path = ".av/build/attestations/tree-<commit>.json"
template = "scripts/attestation.tree.json.tmpl"

[typewriter.outputs.ci_job]
path = ".github/workflows/s4-tree.yml"
template = ".github/workflows/s4-tree.yml.tmpl"

[typewriter.outputs.docs]
path = "docs/tree-hash/README.md"
template = "docs/tree-hash/README.md.tmpl"
```

The tree-hash script and tree attestation are rendered from this contract; they are not hand-written. The rendering is attested (S2); the attestations are signed (S2) and logged (S2c). S4's outputs are S2-attested before they exist, which is the recursion: S4 is a client of S2's signing infrastructure.

---

## 4. The tree hash format (S4b)

The Merkle tree over `(path, content_hash)` pairs.

### The leaf

```
leaf(path, content_hash) := sha256(
  "av/tree/leaf/v1\0" ‖
  len(path) as u64_le ‖
  path_bytes ‖
  content_hash
)
```

**Domain separation** (`"av/tree/leaf/v1\0"`) prevents leaf/node confusion and version confusion. A v2 scheme uses `"av/tree/leaf/v2\0"` and produces different hashes. **Length prefix** prevents path ambiguity (`"a" + "bc"` vs. `"ab" + "c"`).

**Path encoding:** UTF-8, `/`-separated, case-sensitive. Declared constraint: no astral-plane characters (the canonicalization bound from S1/S2/S3). Paths sorted by UTF-8 byte order.

**Content hash:** `compute_digest(file_bytes)` — the same canonicalization-bound digest S1/S2/S3 use. The tree hash inherits the RFC 8785 bound: BMP-only keys, integer-only, no floats.

### The internal node

```
node(left, right) := sha256("av/tree/node/v1\0" ‖ left ‖ right)
```

### The empty tree and padding

```
empty()   := sha256("av/tree/empty/v1\0")
padding() := sha256("av/tree/padding/v1\0")
```

Non-power-of-two leaf counts are padded to the next power of two with `padding()` leaves. This is deterministic and declared; a different padding scheme (e.g., unbalanced tree, Merkle mountain range) would produce different hashes and would be a v2 format.

### The root

```
tree_hash(files) := merkle_root(leaves = [leaf(path, content_hash) for path in sorted(files)], padding = padding())
```

The tree hash is `sha256:<hex>` — the same representation as every other content address in the system.

### What the tree hash covers

`files = git ls-files` — **tracked files only**. Build artifacts, attestations, `.gitignore`d files, `.av/build/` are **not** in the tree hash. The boundary is declared:

| Included | Excluded |
|---|---|
| `git ls-files` (tracked source) | Build artifacts |
| `.av/contracts/` (contracts are tracked) | `.av/build/` (generated) |
| `.av/library/` (library is tracked) | `.gitignore`d files |
| `pinned-deps.toml` (pins are tracked) | Caches, logs, temp files |

The tree hash identifies **the source state**. The build state is identified by S2's attestations, referenced from the tree attestation. Together they cover both.

### Why this format, and not git's tree hash

Git already has a tree hash (SHA-1 or post-migration SHA-256, encoding modes + filenames + blob hashes). S4's tree hash is **parallel to git's**, not a replacement:

| Property | Git tree hash | S4 tree hash |
|---|---|---|
| Hash primitive | SHA-1 / SHA-256 (git-version-dependent) | SHA-256 (pinned) |
| File content hashing | Git blob encoding | `compute_digest` (RFC 8785-bound) |
| Format version | Git-version-dependent | `av/tree/v1` (explicit) |
| Works outside git | No | Yes |
| Composable with S2's attestations | Only if the consumer uses git's primitives | Yes (same hash primitive as S2/S3) |

The consumer who verifies S2's attestations can verify S4's tree hash with the same tooling. That is the composition property S4 needs.

---

## 5. The tree attestation (S4c)

The tree attestation is an in-toto Statement v1, signed (Sigstore keyless by default) and logged (Rekor by default):

```json
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [
    {"name": "<commit sha>", "digest": {"sha256": "<tree_hash>"}}
  ],
  "predicateType": "https://av/tree-attestation/v1",
  "predicate": {
    "commit": "<commit sha>",
    "tree_hash": "sha256:<tree hash>",
    "tracked_file_count": "<count>",
    "artifact_attestations": [
      {"path": "<artifact path>", "attestation": "sha256:<S2 attestation hash>"},
      ...
    ],
    "reproducibility_register": "sha256:<register hash>",
    "reproducibility_scope": "same-host | cross-host | bit-exact",
    "format_version": "av/tree/v1",
    "pinned_deps_hash": "sha256:<pinned-deps hash>"
  }
}
```

**Key fields:**

- **`tree_hash`** — the Merkle root, `sha256:<hex>`.
- **`artifact_attestations`** — references to S2's per-artifact attestations, *not the attestations themselves*. This keeps the tree attestation small (a few KB) and lets S2's attestations be fetched independently from the transparency log.
- **`reproducibility_scope`** — the scope at which the tree is reproducible; derived from S3's per-artifact scopes (see §6).
- **`format_version`** — `av/tree/v1`; the consumer needs it to recompute the tree hash.

**What the attestation establishes:** at commit C, the tree of tracked files has hash T. The attestation does not establish that the tree is *complete* (build artifacts not included), that the tree is *reproducible* (that's S3, inherited via scope), or that the tree is *correct* (that's S0's green states).

---

## 6. Cross-host reproducibility of the tree hash (S4d)

**The tree hash inherits S3's per-artifact scopes.** It is reproducible to the extent that every file in it is reproducible.

| If every file is... | Then the tree hash is... |
|---|---|
| Same-host reproducible | Same-host reproducible |
| Cross-host reproducible | Cross-host reproducible |
| Mixed (some same-host, some cross-host) | Same-host reproducible (the weaker scope) |
| One file is non-reproducible | Non-reproducible at the artifact scope; the tree hash matches the attestation, not the rebuild |

**The derivation rule is stated:** `tree_scope = min(scope(file) for file in tree)` where `min` orders `bit-exact < cross-host < same-host < non-reproducible`.

**Additional tree-level constraints** (beyond per-file reproducibility):

| Constraint | Why | Declared |
|---|---|---|
| Paths must be consistent across hosts | `/`-separated, UTF-8, case-sensitive; no macOS case-insensitivity | Yes — declared in the leaf format |
| `git ls-files` output must be identical across hosts | Git's output depends on `.gitattributes`, core.ignorecase; declared | Yes — the contract declares the constraint |
| File modes must be identical | Executable bits, symlink targets | Declared — `git ls-files -s` includes mode |
| Symlink handling | The tree hash covers symlink *targets*, not resolved content | Declared — a symlink and a file with the same content have different hashes |

**The cross-host matrix is the same as S3's.** If S3's matrix is `{ubuntu-24.04, macos-14}`, S4's tree hash is reproducible on those hosts. A host outside the matrix is not verified.

**What the tree hash does not inherit from S3:** S3's *per-file* reproducibility says "file F rebuilds to the same hash." S4's *tree-level* reproducibility adds: "and the file list, the paths, and the modes are identical." Both must hold for the tree hash to be reproducible.

---

## 7. The tree non-reproducibility register (S4e)

Parallel to S3's register, but at the tree level:

```markdown
# Tree Non-Reproducibility Register

| Commit | Tree hash | Scope declared | Result | Reason | Dimensions |
|---|---|---|---|---|---|
| `<commit>` | `sha256:<hash>` | cross-host | mismatch on host-B | File `crates/foo/Cargo.toml` has CRLF on host-B | `line_ending` |
| `<commit>` | `sha256:<hash>` | cross-host | match | — | — |
```

Every entry has: commit, tree hash, declared scope, result, reason, dimensions. **A tree non-reproducibility is not a defect;** it is a declared trust surface. The consumer knows: *the tree hash identifies the tree state, but the tree state is only reproducible to the declared scope.*

**The dimensions specific to tree-level non-reproducibility** (not covered by S3's per-artifact dimensions):

| Dimension | What it is | Mitigation |
|---|---|---|
| **Path case** | macOS case-insensitive filesystem produces different `git ls-files` output | Declared case-sensitive constraint; CI runs on case-sensitive filesystem |
| **Line endings** | Windows checkouts produce CRLF; tree hash differs | `.gitattributes` with `* text=auto eol=lf` |
| **Symlinks** | Some checkouts resolve symlinks, others don't | Declared symlink preservation; CI verifies |
| **File modes** | Executable bits may be lost on some filesystems | Declared mode preservation; CI verifies |
| **Submodules** | Submodule pointers vs. resolved content | Declared: submodule *pointer* is in the tree hash, not resolved content |

These are declared, not hidden. A consumer knows which dimensions affect their tree hash.

---

## 8. Cone-instance classification

S4 exercises:

| Instance | What S4 checks | Where |
|---|---|---|
| **`canonical`** | The tree hash uses `compute_digest` for file content; the RFC 8785 bound applies to paths (BMP-only, no floats) | S4b |
| **`attestation`** | The tree attestation is signed, logged, and verifiable; it references S2's artifact attestations by hash | S4c |
| **`cursor`** | The tree hash contract selects which tree (commit) to hash; the contract is the positioning | S4a |

**S4 does not exercise** `lean4`, `sqd`, `kuramoto`, or `tensor`. Those are per-artifact; S4 references their S2 attestations but does not verify them. The tree hash is a *state* claim; the verification instances are *content* claims. S4 references the content claims; it does not re-verify them.

The `mixed` instance does not apply — S4 exercises exactly three instances (canonical, attestation, cursor), all of which are the typewriter's own instances (inherited from S1) plus the attestation instance (inherited from S2).

---

## 9. The residual register

| Residual | What it is | Status |
|---|---|---|
| **Tree hash format is a specification, not a standard** | `av/tree/v1` is declared here; a v2 format would produce different hashes; no external conformance vectors | Declared — the format version is in the attestation |
| **Domain-separation scheme is per-implementation** | The `"av/tree/leaf/v1\0"` prefix scheme is declared; a different scheme produces different hashes | Declared — test vectors needed for cross-implementation conformance |
| **Tracked-file coverage** | The tree hash covers `git ls-files`; `.gitignore`d files and build artifacts are not in the hash | Declared boundary; S3's clean-environment rebuild checks sufficiency separately |
| **Sufficiency to rebuild** | The tree hash covers the *tracked* files; whether they are *sufficient* to rebuild is a separate check (S3's rebuild in a clean environment) | Not established by S4 — S3's residual |
| **Cross-host reproducibility** | The tree hash inherits S3's per-artifact scopes; the weakest file's scope is the tree's scope | Declared — derived from S3; the tree non-reproducibility register records it |
| **Every commit changes the tree hash** | The tree hash is per-commit, not per-release; S5's prime attribution will change it again | Declared — the tree hash is a state hash, not a release hash |
| **Git dependency** | The file list is `git ls-files`; git's output depends on `.gitattributes`, `core.ignorecase`, `.gitmodules` | Declared — the constraints are in the contract; a non-git implementation would need its own file-list primitive |
| **Attestation-of-attestation** | The tree attestation is signed and logged; the chain terminates at the maintainer's key (S2e) | Documented — same terminus as S2 |
| **`artifact_attestations` completeness** | S4 references S2's attestations by hash; whether *all* build artifacts have S2 attestations is S2's residual | Declared — S4 does not re-verify S2 |
| **Tree hash stability across toolchains** | The tree hash is over source files; it does not change when the toolchain changes. But the *build artifacts* referenced by `artifact_attestations` may change when the toolchain changes | Declared — the tree hash is toolchain-independent; the build state is toolchain-dependent |

The residual register is the honest boundary. Everything above it is S5–S8's work or the consumer's responsibility.

---

## 10. What S4 does not establish

| Claim | Why S4 doesn't establish it |
|---|---|
| That the tree is *correct* | The tree hash is a state identity; correctness is S0's green states |
| That the tree is *complete* | Build artifacts are outside the tree hash by design; `.gitignore`d files are outside by declaration |
| That the tree is *sufficient to rebuild* | S3's clean-environment rebuild establishes sufficiency; S4 is the tree identity, not the sufficiency |
| That the tree is *stable across commits* | The tree hash changes per commit by design; a release-level hash is S8's work |
| That the tree is *reproducible across all hosts* | Only across S3's declared matrix; outside the matrix is unverified |
| That the verification instances are *sufficient* | S4 references S2's attestations; the sufficiency is a policy decision |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |

---

## 11. Acceptance criteria

- **S4.1** — The tree-hash contract exists as an `.av` schema; the `tree.merkle` contract validates against it.
- **S4.2** — The typewriter renders `compute.sh`, the tree attestation template, the CI job, and the docs; the renderings are byte-identical on two runs.
- **S4.3** — The tree hash is computed for every commit on `main`; the format is `av/tree/v1`; the leaf/node/padding/empty formats are exactly as specified in §4.
- **S4.4** — The tree attestation is signed (Sigstore or GPG) and logged (Rekor or self-hosted); the log entry ID is recorded in the attestation's metadata.
- **S4.5** — The tree hash is recomputed on every PR; a tree hash that differs from the attestation is a finding (not a failure — the tree hash *should* differ when files change; the check is that a *new* attestation exists for the new commit).
- **S4.6** — The `reproducibility_scope` field is derived from S3's per-artifact scopes; the derivation is recorded (`tree_scope = min(artifact_scopes)`).
- **S4.7** — The cross-host matrix is declared; the tree hash is verified on at least two hosts; the tree non-reproducibility register records any mismatches.
- **S4.8** — The residual register is published; every residual is declared; the boundary (tracked files only) is documented.
- **S4.9** — A deliberately-tampered file (a file changed but no new attestation) fails the tree hash verification; a correctly-updated tree (new file + new attestation) passes. Both are negative and positive controls.

---

## 12. Failure modes specific to S4

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Tree hash computed over the wrong file set** | Includes `.gitignore`d files or build artifacts | The contract declares `git ls-files`; a test asserts the file set matches |
| **Leaf format ambiguity** | `"a" + "bc"` vs `"ab" + "c"` collision | Length-prefixed path; test vectors for the ambiguity case |
| **Domain-separation omission** | Leaf and node hashes are ambiguous | The `"av/tree/leaf/v1\0"` prefix; test vectors for the leaf/node confusion attack |
| **Padding scheme inconsistency** | Non-power-of-two leaf counts produce different hashes | Declared padding; test vectors for 3, 5, 7 leaves |
| **Path encoding inconsistency** | macOS case-insensitivity, Windows CRLF | Declared constraints; CI on case-sensitive filesystem; `.gitattributes` |
| **Scope overclaim** | The tree hash claimed cross-host when one file is same-host | The `tree_scope = min(artifact_scopes)` derivation; a test for mixed-scope trees |
| **Stale attestation** | The tree changes but the attestation doesn't | The CI job recomputes the tree hash and fails if no new attestation exists |
| **Attestation without references** | The tree attestation omits `artifact_attestations` | The contract's acceptance criterion; a test that a tree attestation with empty `artifact_attestations` fails |
| **Signing key not pinned** | The tree attestation is signed by an undeclared key | The key fingerprint check (S2's discipline applied to S4) |
| **Format version drift** | The tree hash format changes but the attestation doesn't record it | The `format_version` field is required; a test that a v1 hash is not verifiable as v2 |

---

## 13. Handoff to S5

S4's outputs feed S5 (prime attribution and cone check):

| S4 output | S5 use |
|---|---|
| The tree hash | S5's folder-level tensor is computed over the tree's file set; the tree hash is the "before" state |
| The `artifact_attestations` references | S5's verification instances reference S2's attestations for the tensor computation |
| The `reproducibility_scope` | S5's contractivity check inherits the tree's reproducibility scope |
| The cross-host matrix | S5's cross-host check uses the same matrix |
| The `pinned-deps.toml` hash | S5's tensor computation uses the pins as the fixed points |

The transition: S4 establishes *the tree state's identity*; S5 establishes *the tree state's position in the cone* — the tensor `(A, λ)` over the tree, and whether the position is contractive. S4 answers "what tree is this?"; S5 answers "where is this tree in the admissible space?"

S5 will *change* the tree (adding tensor headers to files), which will change the tree hash. That is a declared residual: **S5's prime attribution invalidates the S4 tree hash**, because the files change. The response is a new S4 run after S5's files land — the tree hash is a state hash, and S5 changes the state. The two phases are not sequentially composable without a re-run.

---

## 14. One sentence

> *S4 establishes state identity — a Merkle root over `git ls-files` in a declared `av/tree/v1` format (domain-separated leaves, length-prefixed paths, declared padding), signed and transparency-logged, referencing S2's per-artifact attestations rather than including build artifacts, inheriting S3's per-artifact reproducibility scopes via `tree_scope = min(artifact_scopes)`, with the cross-host matrix declared and the non-reproducibility register recording every tree-level mismatch — so that a consumer who has the tree hash knows they have the exact tree state the producer had, and knows exactly which hosts and which files that state is reproducible on.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S4 establishes state identity, not correctness, not completeness, not sufficiency to rebuild. A consumer who verifies the tree hash knows the tree state is what the producer attested; whether the tree is the *right* tree, whether it contains *everything* needed to rebuild, and whether the build artifacts from it are *correct* are separate questions with separate answers. The chain verdict is unchanged because a state hash is a fact about a tree, not a governance verdict about the artifact — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, and no state hash, however rigorous, supplies that authority.

**Status:** Contract. The S4 contract renders to the tree-hash script, the tree attestation, the CI job, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S2 (signed attestations per artifact; S4 references them), S3 (per-artifact reproducibility scopes; S4's tree hash inherits them).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S4 is

S2 established *who built what from which inputs* per artifact. S3 established *whether each artifact rebuilds deterministically*. S4 establishes **the identity of the tree at a commit** — a Merkle root over every tracked file, signed, and transparency-logged — so a consumer can prove they have the exact state the producer had.

S4 is the joint that makes the repo *sealed as a tree*, not just *sealed at individual joints*. It is the first phase where the claim is about the whole, not the parts.

---

## 2. The distinction S4 makes precise

**Content identity vs. state identity.**

| Identity | What it means | Produced by |
|---|---|---|
| **Content identity** | Two artifacts with the same bytes have the same hash | S2/S3 (content addressing) |
| **State identity** | Two trees in the same configuration have the same hash; the same content in a different tree configuration has a *different* hash | S4 (Merkle state hashing) |

These are different properties. A content hash answers "is this the same artifact?" A state hash answers "is this the same tree?" A consumer who has the state hash knows they have the exact tree state the producer had — same files, same paths, same structure. A consumer who has only content hashes knows they have the same *artifacts* but not necessarily the same *tree*.

S4 is the first phase where the state-level identity is established. Every prior phase established content-level identity for individual artifacts.

**The second distinction: source state vs. build state.**

| State | What it covers | How established |
|---|---|---|
| **Source state** | Tracked files at commit C | S4's tree hash |
| **Build state** | Build artifacts produced from the source state | S2's attestations, referenced by S4 |

S4's tree hash covers *source*. The build artifacts are covered by *references* to S2's attestations, which are recorded in the tree attestation. Together they answer: "what tree is this, and what build artifacts came from it?"

The tree hash does not cover build artifacts because build artifacts are *derivable* from the source; including them would make the tree hash depend on the build, which depends on the toolchain, which breaks the "tree hash is stable across toolchain versions" property. Build artifacts are referenced, not included.

---

## 3. The contract (S4a)

The tree hash and tree attestation are rendered by the typewriter, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "tree.merkle"
acceptance = [
  "the tree hash is computed over git ls-files",
  "the tree hash format is deterministic (same tree → same hash)",
  "the tree attestation is signed and transparency-logged",
  "the tree hash references S3's per-artifact reproducibility scopes",
]

[typewriter.inputs]
tracked_files = "git ls-files"
pinned_deps = "pinned-deps.toml"
reproducibility_register = "docs/reproducibility/REGISTER.md"

[typewriter.outputs.tree_hash_script]
path = "scripts/tree-hash/compute.sh"
template = "scripts/tree-hash/compute.sh.tmpl"
mode = "0755"

[typewriter.outputs.tree_attestation]
path = ".av/build/attestations/tree-<commit>.json"
template = "scripts/attestation.tree.json.tmpl"

[typewriter.outputs.ci_job]
path = ".github/workflows/s4-tree.yml"
template = ".github/workflows/s4-tree.yml.tmpl"

[typewriter.outputs.docs]
path = "docs/tree-hash/README.md"
template = "docs/tree-hash/README.md.tmpl"
```

The tree-hash script and tree attestation are rendered from this contract; they are not hand-written. The rendering is attested (S2); the attestations are signed (S2) and logged (S2c). S4's outputs are S2-attested before they exist, which is the recursion: S4 is a client of S2's signing infrastructure.

---

## 4. The tree hash format (S4b)

The Merkle tree over `(path, content_hash)` pairs.

### The leaf

```
leaf(path, content_hash) := sha256(
  "av/tree/leaf/v1\0" ‖
  len(path) as u64_le ‖
  path_bytes ‖
  content_hash
)
```

**Domain separation** (`"av/tree/leaf/v1\0"`) prevents leaf/node confusion and version confusion. A v2 scheme uses `"av/tree/leaf/v2\0"` and produces different hashes. **Length prefix** prevents path ambiguity (`"a" + "bc"` vs. `"ab" + "c"`).

**Path encoding:** UTF-8, `/`-separated, case-sensitive. Declared constraint: no astral-plane characters (the canonicalization bound from S1/S2/S3). Paths sorted by UTF-8 byte order.

**Content hash:** `compute_digest(file_bytes)` — the same canonicalization-bound digest S1/S2/S3 use. The tree hash inherits the RFC 8785 bound: BMP-only keys, integer-only, no floats.

### The internal node

```
node(left, right) := sha256("av/tree/node/v1\0" ‖ left ‖ right)
```

### The empty tree and padding

```
empty()   := sha256("av/tree/empty/v1\0")
padding() := sha256("av/tree/padding/v1\0")
```

Non-power-of-two leaf counts are padded to the next power of two with `padding()` leaves. This is deterministic and declared; a different padding scheme (e.g., unbalanced tree, Merkle mountain range) would produce different hashes and would be a v2 format.

### The root

```
tree_hash(files) := merkle_root(leaves = [leaf(path, content_hash) for path in sorted(files)], padding = padding())
```

The tree hash is `sha256:<hex>` — the same representation as every other content address in the system.

### What the tree hash covers

`files = git ls-files` — **tracked files only**. Build artifacts, attestations, `.gitignore`d files, `.av/build/` are **not** in the tree hash. The boundary is declared:

| Included | Excluded |
|---|---|
| `git ls-files` (tracked source) | Build artifacts |
| `.av/contracts/` (contracts are tracked) | `.av/build/` (generated) |
| `.av/library/` (library is tracked) | `.gitignore`d files |
| `pinned-deps.toml` (pins are tracked) | Caches, logs, temp files |

The tree hash identifies **the source state**. The build state is identified by S2's attestations, referenced from the tree attestation. Together they cover both.

### Why this format, and not git's tree hash

Git already has a tree hash (SHA-1 or post-migration SHA-256, encoding modes + filenames + blob hashes). S4's tree hash is **parallel to git's**, not a replacement:

| Property | Git tree hash | S4 tree hash |
|---|---|---|
| Hash primitive | SHA-1 / SHA-256 (git-version-dependent) | SHA-256 (pinned) |
| File content hashing | Git blob encoding | `compute_digest` (RFC 8785-bound) |
| Format version | Git-version-dependent | `av/tree/v1` (explicit) |
| Works outside git | No | Yes |
| Composable with S2's attestations | Only if the consumer uses git's primitives | Yes (same hash primitive as S2/S3) |

The consumer who verifies S2's attestations can verify S4's tree hash with the same tooling. That is the composition property S4 needs.

---

## 5. The tree attestation (S4c)

The tree attestation is an in-toto Statement v1, signed (Sigstore keyless by default) and logged (Rekor by default):

```json
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [
    {"name": "<commit sha>", "digest": {"sha256": "<tree_hash>"}}
  ],
  "predicateType": "https://av/tree-attestation/v1",
  "predicate": {
    "commit": "<commit sha>",
    "tree_hash": "sha256:<tree hash>",
    "tracked_file_count": "<count>",
    "artifact_attestations": [
      {"path": "<artifact path>", "attestation": "sha256:<S2 attestation hash>"},
      ...
    ],
    "reproducibility_register": "sha256:<register hash>",
    "reproducibility_scope": "same-host | cross-host | bit-exact",
    "format_version": "av/tree/v1",
    "pinned_deps_hash": "sha256:<pinned-deps hash>"
  }
}
```

**Key fields:**

- **`tree_hash`** — the Merkle root, `sha256:<hex>`.
- **`artifact_attestations`** — references to S2's per-artifact attestations, *not the attestations themselves*. This keeps the tree attestation small (a few KB) and lets S2's attestations be fetched independently from the transparency log.
- **`reproducibility_scope`** — the scope at which the tree is reproducible; derived from S3's per-artifact scopes (see §6).
- **`format_version`** — `av/tree/v1`; the consumer needs it to recompute the tree hash.

**What the attestation establishes:** at commit C, the tree of tracked files has hash T. The attestation does not establish that the tree is *complete* (build artifacts not included), that the tree is *reproducible* (that's S3, inherited via scope), or that the tree is *correct* (that's S0's green states).

---

## 6. Cross-host reproducibility of the tree hash (S4d)

**The tree hash inherits S3's per-artifact scopes.** It is reproducible to the extent that every file in it is reproducible.

| If every file is... | Then the tree hash is... |
|---|---|
| Same-host reproducible | Same-host reproducible |
| Cross-host reproducible | Cross-host reproducible |
| Mixed (some same-host, some cross-host) | Same-host reproducible (the weaker scope) |
| One file is non-reproducible | Non-reproducible at the artifact scope; the tree hash matches the attestation, not the rebuild |

**The derivation rule is stated:** `tree_scope = min(scope(file) for file in tree)` where `min` orders `bit-exact < cross-host < same-host < non-reproducible`.

**Additional tree-level constraints** (beyond per-file reproducibility):

| Constraint | Why | Declared |
|---|---|---|
| Paths must be consistent across hosts | `/`-separated, UTF-8, case-sensitive; no macOS case-insensitivity | Yes — declared in the leaf format |
| `git ls-files` output must be identical across hosts | Git's output depends on `.gitattributes`, core.ignorecase; declared | Yes — the contract declares the constraint |
| File modes must be identical | Executable bits, symlink targets | Declared — `git ls-files -s` includes mode |
| Symlink handling | The tree hash covers symlink *targets*, not resolved content | Declared — a symlink and a file with the same content have different hashes |

**The cross-host matrix is the same as S3's.** If S3's matrix is `{ubuntu-24.04, macos-14}`, S4's tree hash is reproducible on those hosts. A host outside the matrix is not verified.

**What the tree hash does not inherit from S3:** S3's *per-file* reproducibility says "file F rebuilds to the same hash." S4's *tree-level* reproducibility adds: "and the file list, the paths, and the modes are identical." Both must hold for the tree hash to be reproducible.

---

## 7. The tree non-reproducibility register (S4e)

Parallel to S3's register, but at the tree level:

```markdown
# Tree Non-Reproducibility Register

| Commit | Tree hash | Scope declared | Result | Reason | Dimensions |
|---|---|---|---|---|---|
| `<commit>` | `sha256:<hash>` | cross-host | mismatch on host-B | File `crates/foo/Cargo.toml` has CRLF on host-B | `line_ending` |
| `<commit>` | `sha256:<hash>` | cross-host | match | — | — |
```

Every entry has: commit, tree hash, declared scope, result, reason, dimensions. **A tree non-reproducibility is not a defect;** it is a declared trust surface. The consumer knows: *the tree hash identifies the tree state, but the tree state is only reproducible to the declared scope.*

**The dimensions specific to tree-level non-reproducibility** (not covered by S3's per-artifact dimensions):

| Dimension | What it is | Mitigation |
|---|---|---|
| **Path case** | macOS case-insensitive filesystem produces different `git ls-files` output | Declared case-sensitive constraint; CI runs on case-sensitive filesystem |
| **Line endings** | Windows checkouts produce CRLF; tree hash differs | `.gitattributes` with `* text=auto eol=lf` |
| **Symlinks** | Some checkouts resolve symlinks, others don't | Declared symlink preservation; CI verifies |
| **File modes** | Executable bits may be lost on some filesystems | Declared mode preservation; CI verifies |
| **Submodules** | Submodule pointers vs. resolved content | Declared: submodule *pointer* is in the tree hash, not resolved content |

These are declared, not hidden. A consumer knows which dimensions affect their tree hash.

---

## 8. Cone-instance classification

S4 exercises:

| Instance | What S4 checks | Where |
|---|---|---|
| **`canonical`** | The tree hash uses `compute_digest` for file content; the RFC 8785 bound applies to paths (BMP-only, no floats) | S4b |
| **`attestation`** | The tree attestation is signed, logged, and verifiable; it references S2's artifact attestations by hash | S4c |
| **`cursor`** | The tree hash contract selects which tree (commit) to hash; the contract is the positioning | S4a |

**S4 does not exercise** `lean4`, `sqd`, `kuramoto`, or `tensor`. Those are per-artifact; S4 references their S2 attestations but does not verify them. The tree hash is a *state* claim; the verification instances are *content* claims. S4 references the content claims; it does not re-verify them.

The `mixed` instance does not apply — S4 exercises exactly three instances (canonical, attestation, cursor), all of which are the typewriter's own instances (inherited from S1) plus the attestation instance (inherited from S2).

---

## 9. The residual register

| Residual | What it is | Status |
|---|---|---|
| **Tree hash format is a specification, not a standard** | `av/tree/v1` is declared here; a v2 format would produce different hashes; no external conformance vectors | Declared — the format version is in the attestation |
| **Domain-separation scheme is per-implementation** | The `"av/tree/leaf/v1\0"` prefix scheme is declared; a different scheme produces different hashes | Declared — test vectors needed for cross-implementation conformance |
| **Tracked-file coverage** | The tree hash covers `git ls-files`; `.gitignore`d files and build artifacts are not in the hash | Declared boundary; S3's clean-environment rebuild checks sufficiency separately |
| **Sufficiency to rebuild** | The tree hash covers the *tracked* files; whether they are *sufficient* to rebuild is a separate check (S3's rebuild in a clean environment) | Not established by S4 — S3's residual |
| **Cross-host reproducibility** | The tree hash inherits S3's per-artifact scopes; the weakest file's scope is the tree's scope | Declared — derived from S3; the tree non-reproducibility register records it |
| **Every commit changes the tree hash** | The tree hash is per-commit, not per-release; S5's prime attribution will change it again | Declared — the tree hash is a state hash, not a release hash |
| **Git dependency** | The file list is `git ls-files`; git's output depends on `.gitattributes`, `core.ignorecase`, `.gitmodules` | Declared — the constraints are in the contract; a non-git implementation would need its own file-list primitive |
| **Attestation-of-attestation** | The tree attestation is signed and logged; the chain terminates at the maintainer's key (S2e) | Documented — same terminus as S2 |
| **`artifact_attestations` completeness** | S4 references S2's attestations by hash; whether *all* build artifacts have S2 attestations is S2's residual | Declared — S4 does not re-verify S2 |
| **Tree hash stability across toolchains** | The tree hash is over source files; it does not change when the toolchain changes. But the *build artifacts* referenced by `artifact_attestations` may change when the toolchain changes | Declared — the tree hash is toolchain-independent; the build state is toolchain-dependent |

The residual register is the honest boundary. Everything above it is S5–S8's work or the consumer's responsibility.

---

## 10. What S4 does not establish

| Claim | Why S4 doesn't establish it |
|---|---|
| That the tree is *correct* | The tree hash is a state identity; correctness is S0's green states |
| That the tree is *complete* | Build artifacts are outside the tree hash by design; `.gitignore`d files are outside by declaration |
| That the tree is *sufficient to rebuild* | S3's clean-environment rebuild establishes sufficiency; S4 is the tree identity, not the sufficiency |
| That the tree is *stable across commits* | The tree hash changes per commit by design; a release-level hash is S8's work |
| That the tree is *reproducible across all hosts* | Only across S3's declared matrix; outside the matrix is unverified |
| That the verification instances are *sufficient* | S4 references S2's attestations; the sufficiency is a policy decision |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |

---

## 11. Acceptance criteria

- **S4.1** — The tree-hash contract exists as an `.av` schema; the `tree.merkle` contract validates against it.
- **S4.2** — The typewriter renders `compute.sh`, the tree attestation template, the CI job, and the docs; the renderings are byte-identical on two runs.
- **S4.3** — The tree hash is computed for every commit on `main`; the format is `av/tree/v1`; the leaf/node/padding/empty formats are exactly as specified in §4.
- **S4.4** — The tree attestation is signed (Sigstore or GPG) and logged (Rekor or self-hosted); the log entry ID is recorded in the attestation's metadata.
- **S4.5** — The tree hash is recomputed on every PR; a tree hash that differs from the attestation is a finding (not a failure — the tree hash *should* differ when files change; the check is that a *new* attestation exists for the new commit).
- **S4.6** — The `reproducibility_scope` field is derived from S3's per-artifact scopes; the derivation is recorded (`tree_scope = min(artifact_scopes)`).
- **S4.7** — The cross-host matrix is declared; the tree hash is verified on at least two hosts; the tree non-reproducibility register records any mismatches.
- **S4.8** — The residual register is published; every residual is declared; the boundary (tracked files only) is documented.
- **S4.9** — A deliberately-tampered file (a file changed but no new attestation) fails the tree hash verification; a correctly-updated tree (new file + new attestation) passes. Both are negative and positive controls.

---

## 12. Failure modes specific to S4

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Tree hash computed over the wrong file set** | Includes `.gitignore`d files or build artifacts | The contract declares `git ls-files`; a test asserts the file set matches |
| **Leaf format ambiguity** | `"a" + "bc"` vs `"ab" + "c"` collision | Length-prefixed path; test vectors for the ambiguity case |
| **Domain-separation omission** | Leaf and node hashes are ambiguous | The `"av/tree/leaf/v1\0"` prefix; test vectors for the leaf/node confusion attack |
| **Padding scheme inconsistency** | Non-power-of-two leaf counts produce different hashes | Declared padding; test vectors for 3, 5, 7 leaves |
| **Path encoding inconsistency** | macOS case-insensitivity, Windows CRLF | Declared constraints; CI on case-sensitive filesystem; `.gitattributes` |
| **Scope overclaim** | The tree hash claimed cross-host when one file is same-host | The `tree_scope = min(artifact_scopes)` derivation; a test for mixed-scope trees |
| **Stale attestation** | The tree changes but the attestation doesn't | The CI job recomputes the tree hash and fails if no new attestation exists |
| **Attestation without references** | The tree attestation omits `artifact_attestations` | The contract's acceptance criterion; a test that a tree attestation with empty `artifact_attestations` fails |
| **Signing key not pinned** | The tree attestation is signed by an undeclared key | The key fingerprint check (S2's discipline applied to S4) |
| **Format version drift** | The tree hash format changes but the attestation doesn't record it | The `format_version` field is required; a test that a v1 hash is not verifiable as v2 |

---

## 13. Handoff to S5

S4's outputs feed S5 (prime attribution and cone check):

| S4 output | S5 use |
|---|---|
| The tree hash | S5's folder-level tensor is computed over the tree's file set; the tree hash is the "before" state |
| The `artifact_attestations` references | S5's verification instances reference S2's attestations for the tensor computation |
| The `reproducibility_scope` | S5's contractivity check inherits the tree's reproducibility scope |
| The cross-host matrix | S5's cross-host check uses the same matrix |
| The `pinned-deps.toml` hash | S5's tensor computation uses the pins as the fixed points |

The transition: S4 establishes *the tree state's identity*; S5 establishes *the tree state's position in the cone* — the tensor `(A, λ)` over the tree, and whether the position is contractive. S4 answers "what tree is this?"; S5 answers "where is this tree in the admissible space?"

S5 will *change* the tree (adding tensor headers to files), which will change the tree hash. That is a declared residual: **S5's prime attribution invalidates the S4 tree hash**, because the files change. The response is a new S4 run after S5's files land — the tree hash is a state hash, and S5 changes the state. The two phases are not sequentially composable without a re-run.

---

## 14. One sentence

> *S4 establishes state identity — a Merkle root over `git ls-files` in a declared `av/tree/v1` format (domain-separated leaves, length-prefixed paths, declared padding), signed and transparency-logged, referencing S2's per-artifact attestations rather than including build artifacts, inheriting S3's per-artifact reproducibility scopes via `tree_scope = min(artifact_scopes)`, with the cross-host matrix declared and the non-reproducibility register recording every tree-level mismatch — so that a consumer who has the tree hash knows they have the exact tree state the producer had, and knows exactly which hosts and which files that state is reproducible on.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S4 establishes state identity, not correctness, not completeness, not sufficiency to rebuild. A consumer who verifies the tree hash knows the tree state is what the producer attested; whether the tree is the *right* tree, whether it contains *everything* needed to rebuild, and whether the build artifacts from it are *correct* are separate questions with separate answers. The chain verdict is unchanged because a state hash is a fact about a tree, not a governance verdict about the artifact — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, and no state hash, however rigorous, supplies that authority.
