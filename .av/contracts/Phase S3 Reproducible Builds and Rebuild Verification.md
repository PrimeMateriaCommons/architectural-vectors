<!-- s5-tensor: lambda=0.0599 irreducible=true transmission=local -->
# Phase S3 — Reproducible Builds and Rebuild Verification

**Status:** Contract. The S3 contract renders to the reproducibility workflow, the rebuild verification script, the non-reproducibility register, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S2 (signed build attestations with inputs and verification instances; S3 rebuilds from those inputs).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S3 is

S2 established *who built what from which inputs, signed and logged*. It did not establish that rebuilding from those same inputs produces the same artifact. S3 establishes that — and, where it cannot, declares the scope and the reasons.

The distinction S3 makes precise:

| S2 establishes | S3 establishes |
|---|---|
| The build occurred with these inputs | Rebuilding from those inputs produces byte-identical output |
| The signer attested this artifact | The artifact's identity is *determined* by the inputs, not by build-time nondeterminism |
| The verification instances ran | The verification instances' results are stable across rebuilds |

The two are different claims. A build can be faithfully attested and still be non-deterministic; a build can be deterministic and still be unattested. S2 covers the first, S3 covers the second, and both are needed for "this artifact is what it says it is, and it says the same thing every time."

---

## 2. The two-layer distinction S3 makes precise

S3 introduces a distinction S2 did not need: **reproducibility on the same host vs. across hosts.**

| Scope | What it establishes | What it does not |
|---|---|---|
| **Same-host reproduction** | Rebuilding on the host that built the artifact produces byte-identical output | Rebuilding on a different host produces identical output |
| **Cross-host reproduction** | Rebuilding on any host in the declared matrix produces byte-identical output, excluding declared host-dependent fields | The artifact is deterministic under conditions outside the matrix |
| **Bit-exact reproduction** | Rebuilding produces byte-identical output with no exclusions | — (strongest form; rarely achievable) |

The chain has already been precise about the first two: Phase 0's attestation `977e3bfb…` was reproduced per-host, with the `host` field in the coverage set. Cross-host requires either excluding `host` from the coverage set or declaring the exclusion.

**The scope travels with the claim.** A consumer of an S3-verified artifact knows which scope was checked. An artifact verified "same-host" is not the same claim as "cross-host"; conflating them is the naming-pattern failure at the reproducibility layer.

---

## 3. The reproducibility contract (S3a)

The reproducibility check is itself **rendered by the typewriter**, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "build.reproducibility"
acceptance = [
  "the rebuild script reads the build attestation from S2",
  "the rebuild runs the same build command with the same inputs",
  "the rebuild output hash matches the attestation's subject.digest",
  "any mismatch is recorded in the non-reproducibility register",
]

[typewriter.inputs]
build_attestations = ".av/build/attestations/*.json"
pinned_deps = "pinned-deps.toml"

[typewriter.outputs.rebuild_script]
path = "scripts/reproducibility/rebuild.sh"
template = "scripts/reproducibility/rebuild.sh.tmpl"
mode = "0755"

[typewriter.outputs.register]
path = "docs/reproducibility/REGISTER.md"
template = "docs/reproducibility/REGISTER.md.tmpl"

[typewriter.outputs.ci_job]
path = ".github/workflows/s3-reproducibility.yml"
template = ".github/workflows/s3-reproducibility.yml.tmpl"
```

The contract is the S2 pattern: the reproducibility check is a declared, rendered artifact, not hand-written. The rendered outputs are content-addressed; the rendering itself is attested and signed (S2), so the *reproducibility check's* provenance is itself verifiable.

**The recursion:** S3's outputs are attested by S2, which is verified by S3 (the rebuild of the reproducibility script). The chain terminates at the maintainer's key (S2e), and S3's recursive check is bounded by that terminus.

---

## 4. What gets reproduced (S3b)

Every artifact the pipeline produces. Per-instance table:

| Artifact type | Produced by | Reproducibility scope | Verified by |
|---|---|---|---|
| **Crate binaries** | `cargo build --release` | Cross-host (with declared exclusions) | Rebuild + hash compare |
| **`.av` rendered files** | The typewriter (S1) | Bit-exact (typewriter is deterministic) | Re-render + hash compare |
| **Attestations** | The typewriter (S2a) | Bit-exact | Re-render + hash compare |
| **`.holo` / `.pholo`** (when present) | PrismPM backend | Same-host (declared; cross-host requires the PrismPM toolchain to be deterministic) | Rebuild + hash compare |
| **SBOMs** | S1's SBOM contract | Cross-host (SPDX/CycloneDX are canonical) | Re-generate + hash compare |
| **Lean proofs** (when present) | Lean4 backend | Same-host; `leanchecker` is deterministic given the toolchain pin | Re-check + compare `#print axioms` output |

**The `.av` rendered files are the easiest case** — the typewriter's determinism (S1c.6) is the reproducibility property. They are the *baseline* that establishes the S3 pipeline works before applying it to harder cases.

**The crate binaries are the general case** — `cargo build` is mostly deterministic, but the determinism depends on:
- Compiler version (pinned)
- Optimization flags (pinned in `Cargo.toml` / `.cargo/config.toml`)
- System libraries (declared in `pinned-deps.toml`)
- Build timestamps (if embedded — declared in the non-reproducibility register)

**The `.holo`/`.pholo` case is the declared-residual case** — PrismPM's backend may embed host-dependent metadata (the chain's own `holo` has `host` in the coverage set). Cross-host reproduction requires that metadata to be isolated. Until it is, same-host reproduction is the declared scope.

**The Lean proofs are the pin-dependent case** — a proof's reproducibility depends on the Lean toolchain pin. A rebuild under a different Lean version produces a different proof transcript (possibly the same theorem, different term). The reproducibility claim scopes to the pin; a pin change is a deliberate move (S2's key pin discipline applied to the toolchain).

---

## 5. The rebuild procedure (S3c)

The rebuild verification for each artifact:

```
1. Read the build attestation (S2's build attestation)
2. Extract the inputs: source commit, lockfile hash, toolchain pins, build command
3. In a clean environment matching the attestation's runDetails.builder:
   a. Check out the source commit
   b. Restore the lockfile (verify its hash matches)
   c. Install the pinned toolchain
   d. Run the build command
4. Compute the artifact hash
5. Compare to the attestation's subject.digest
6. Record the result:
   - Match → green
   - Mismatch → red, with the non-reproducibility register entry
   - Environment unavailable → blocked, with the named blocker
```

**The clean-environment requirement is load-bearing.** A rebuild in a dirty environment (with cached state, ambient environment variables, or installed tools outside the pins) is not a reproducibility check — it's a rebuild-that-happens-to-produce-the-same-bytes. The clean environment is what makes the check meaningful.

**The environment is declared.** The `runDetails.builder` in the attestation names the build environment; the rebuild uses the *same* declared environment. If the environment is a GitHub Actions runner, the runner image version is a pin; a runner-image change is a dependency change (the same pin discipline).

---

## 6. The non-reproducibility register (S3d)

Not every artifact is reproducible. S3 does not fail the phase when an artifact is non-reproducible; it **declares the non-reproducibility** with its reason and dimensions.

```markdown
# Non-Reproducibility Register

| Artifact | Scope attempted | Result | Reason | Dimensions | Mitigation / acceptance |
|---|---|---|---|---|---|
| `<artifact-hash>` | cross-host | mismatch on host-B | Build embeds hostname | `hostname` | Declared; consumer verifies against the attestation, not the hash |
| `<artifact-hash>` | bit-exact | mismatch on rebuild | Build timestamp embedded | `build_time` | Declared; SOURCE_DATE_EPOCH not yet supported |
| `<artifact-hash>` | cross-host | match | — | — | Verified across `{host-A, host-B}` |
```

Every entry has:
- **Artifact** — the content-addressed hash
- **Scope attempted** — same-host, cross-host, or bit-exact
- **Result** — match, mismatch, or blocked
- **Reason** — the specific source of non-determinism (hostname, timestamp, floating point, path prefix, hash map iteration order, etc.)
- **Dimensions** — the specific axes of non-determinism
- **Mitigation / acceptance** — either the mitigation (e.g., `SOURCE_DATE_EPOCH`) or the acceptance (the consumer verifies against the attestation, not the hash)

**A non-reproducible artifact is not a defect.** It is a declared trust surface. The consumer knows: *this artifact's identity is attested, but not reproduced; you must trust the attestation, not the hash.* That's an honest state and a bounded one.

**A non-reproducible artifact with no register entry is a defect.** The register is the discipline: every non-reproducibility is named, not hidden.

---

## 7. Cross-host matrix (S3e)

The reproducibility check runs across a matrix of hosts, declared:

| Host | Status | Scope |
|---|---|---|
| `github-actions/ubuntu-24.04` | Declared | Primary; all artifacts |
| `github-actions/macos-14` | Declared | Secondary; artifacts that declare macOS support |
| `github-actions/windows-2022` | Declared | Secondary; artifacts that declare Windows support |
| `self-hosted/linux` | Optional | When self-hosted builds are declared |

**The matrix is the scope.** An artifact verified "cross-host on the declared matrix" is not verified on a host outside the matrix. The matrix is a declared trust boundary, not an exhaustive claim.

**Host-dependent exclusions are declared.** The `host` field in attestations, the build timestamp, the user/group IDs — these are the declared exclusions that make cross-host reproduction achievable. An exclusion that is not declared is a hidden non-determinism.

---

## 8. Cone-instance classification

S3 exercises:

| Instance | What S3 checks | Where |
|---|---|---|
| **`canonical`** | The artifact's canonicalization is deterministic (the rebuild produces the same canonical form) | S3c's hash compare |
| **`sqd`** | Fixed-point arithmetic is the substrate for determinism; the `sqd` crate's output must be byte-identical across rebuilds | S3b's crate-binaries case |
| **`attestation`** | S2's attestations are inputs; S3's verification consumes them and produces its own attestation (the reproducibility attestation) | S3a, S3d |
| **`cursor`** | The reproducibility contract is a cursor output (which artifact the check applies to) | S3a |
| **`mixed`** | The cross-host matrix check exercises all instances across hosts | S3e |

**The `sqd` instance is load-bearing here.** Fixed-point arithmetic is what makes cross-platform determinism *achievable*; floating-point would break reproducibility at the platform level (different rounding, different results). SQD's determinism is the substrate that makes S3's cross-host claims possible.

**The `canonical` instance is the determinism check.** The artifact's bytes are canonicalized before hashing; if the canonicalization is non-deterministic (path-dependent, order-dependent), the reproducibility check fails. The RFC 8785 bound (BMP keys, integer-only, no floats) is the constraint that makes canonicalization stable.

---

## 9. The residual register

| Residual | What it is | Status |
|---|---|---|
| **Scope of reproducibility** | Same-host vs. cross-host vs. bit-exact; every claim is scoped | Declared — the scope is part of the claim |
| **Non-reproducibility** | Artifacts whose rebuild differs; each is declared in the register | Declared — the register is the discipline |
| **Cross-host matrix completeness** | The matrix is the declared scope; outside it is unverified | Declared — the matrix is a trust boundary |
| **Host-dependent exclusions** | The `host` field, build timestamps, user/group IDs are excluded | Declared — the exclusions are named |
| **Toolchain determinism** | `cargo build`, `leanchecker`, the typewriter are assumed deterministic; a toolchain upgrade can break reproducibility | Declared — a toolchain change is a pin change; the reproducibility check catches the break |
| **Environment drift** | The clean environment drifts (runner images change, ambient tools change) | Declared — the environment is pinned; drift is caught by reproducibility check |
| **Artifact correctness** | Reproducibility establishes determinism, not correctness | Not S3's scope — S0's green/red states are the correctness checks |
| **Attestation-of-reproducibility faithfulness** | S3's own outputs are attested; the receipt-to-attestation mapping is a residual | Not established — same class as S2's `receipt-to-attestation faithfulness` |
| **Time-dependent builds** | Builds that embed timestamps; the reproducibility claim is scoped to "given the same SOURCE_DATE_EPOCH" | Declared — the timestamp source is a dimension |
| **Order-dependent builds** | Builds whose output depends on file iteration order (hash map iteration, directory walk order) | Declared — the ordering is a dimension; the mitigation is sorted iteration |

The residual register is the honest boundary. Everything above it is S4–S8's work or the consumer's responsibility.

---

## 10. What S3 does not establish

| Claim | Why S3 doesn't establish it |
|---|---|
| That the artifact is *correct* | Reproducibility is determinism, not correctness; a reproducible build of a wrong artifact is still wrong |
| That the verification instances' results are *sufficient* | S2 records what was verified; S3 reproduces that; sufficiency is a policy decision |
| That the source is *trustworthy* | S3 reproduces the build from the source commit; it doesn't verify the source's intent |
| That the toolchain is *correct* | S3 assumes the toolchain is deterministic; a deterministic-but-wrong toolchain produces a reproducible-but-wrong artifact |
| That the cross-host matrix is *exhaustive* | The matrix is declared; hosts outside it are not verified |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |

---

## 11. Acceptance criteria

- **S3.1** — The reproducibility contract exists as an `.av` schema; the build reproducibility contract validates against it.
- **S3.2** — The typewriter renders `rebuild.sh`, `REGISTER.md`, `s3-reproducibility.yml`; the renderings are byte-identical on two runs.
- **S3.3** — The rebuild procedure runs for every S2 build attestation; every artifact is classified as `match` (reproducible), `mismatch` (non-reproducible, declared), or `blocked` (cannot rebuild, blocker named).
- **S3.4** — Every `mismatch` has a register entry with reason, dimensions, and mitigation/acceptance.
- **S3.5** — The cross-host matrix is declared; at least two hosts are exercised; the reproducibility scope (same-host / cross-host / bit-exact) is recorded per artifact.
- **S3.6** — The reproducibility attestation is produced and signed (S2); it records the scope and the host matrix.
- **S3.7** — The CI job runs on every PR touching `crates/`, `.av/`, or `pinned-deps.toml`; the reproducibility check posts its diff as a PR comment.
- **S3.8** — A deliberately non-deterministic artifact (a test build with an embedded timestamp) is caught by the check and registered; the register entry is verified.
- **S3.9** — The residual register is published; the scope of every claim is declared.

---

## 12. Failure modes specific to S3

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **False reproducibility** | The rebuild "matches" because the environment is dirty | The clean-environment requirement; the environment is declared and the rebuild uses it |
| **Scope overclaim** | "Reproducible" claimed without scope; a same-host check cited as cross-host | The scope is part of the claim; the `scope` field is required |
| **Silent non-reproducibility** | A rebuild mismatch not recorded | The register is required; a mismatch without a register entry fails the phase |
| **Register as a dumping ground** | Every mismatch declared as "accept, don't fix" | The register requires the reason and dimensions; a mismatch with no declared source is a defect |
| **Cross-host matrix assumed** | The matrix is declared but only one host is actually exercised | The matrix check requires at least two hosts; the exercise is attested |
| **Toolchain drift undetected** | A toolchain upgrade breaks reproducibility; the check still passes because the pin was bumped | The pin change requires a reproducibility re-check; the attestation's toolchain pins are compared |
| **Embedded timestamp** | The build embeds a timestamp; reproducibility fails | Declared as a dimension; `SOURCE_DATE_EPOCH` mitigation documented |
| **Attestation without scope** | S3's attestation says "reproducible" but not at which scope | The scope field is required; a scope-less attestation fails |
| **Time-of-check to time-of-use** | The artifact is reproducible at build time; a later artifact is not reproducible at verify time | The reproducibility check is rerun on the artifact in the consumer's environment (not just the builder's) |

---

## 13. Handoff to S4

S3's outputs feed S4 (whole-repo Merkle attestation):

| S3 output | S4 use |
|---|---|
| Reproducibility attestations | S4's tree hash includes them; a reproducible artifact's hash is stable across rebuilds, so the tree hash is stable |
| The non-reproducibility register | S4's Merkle tree must be stable; non-reproducible artifacts are the points where the tree hash is verified against the *attestation*, not the rebuild |
| The cross-host matrix | S4's Merkle root is computed on the same matrix; a tree hash that matches on host-A but not host-B is a declared non-reproducibility at the tree level |
| The canonical form | S4's tree hash uses the same canonicalization as S3's artifact hash; the RFC 8785 bound applies |

The transition: S3 establishes *individual artifact reproducibility*; S4 establishes *tree-level reproducibility* (the Merkle root is stable across rebuilds). S4's tree hash is the composition of S3's artifact hashes — if every artifact is reproducible, the tree is; if any artifact is non-reproducible, the tree's reproducibility is scoped to the attestation, not the rebuild.

---

## 14. One sentence

> *S3 turns S2's signed attestations into *verified* attestations by rebuilding from the attested inputs in a clean environment and comparing hashes — with the scope (same-host / cross-host / bit-exact) carried in every claim, every non-reproducibility declared in the register with its reason and dimensions, the cross-host matrix declared as the trust boundary, the `sqd` instance's fixed-point determinism as the substrate that makes cross-host reproducibility achievable, the `canonical` instance's RFC 8785 bound as the constraint that makes hashing stable, and the residual register naming what S3 does not establish: that the artifact is correct, that the toolchain is correct, that the matrix is exhaustive, or that the chain verdict advances.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S3 establishes determinism, not correctness. A reproducible build is a build whose identity is determined by its inputs; whether the inputs are the right inputs, whether the verification is sufficient, and whether the artifact should be used are separate questions with separate answers. The chain verdict is unchanged because reproducibility is a property of the build, not a governance verdict about the artifact — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, and no reproducibility check, however rigorous, supplies that authority.
