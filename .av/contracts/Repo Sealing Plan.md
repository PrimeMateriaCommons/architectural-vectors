<!-- s5-tensor: lambda=0.0541 irreducible=true transmission=transmission -->
# Repo Sealing Plan — Incremental Cryptographic Sealing with Industry Frameworks

**Status:** Plan only. Not execution evidence, not governance approval, not a crossing record.
**Date:** 2026-12-11
**Goal:** Extend cryptographic sealing from the joints already sealed to every joint the math can touch, using the primitives the chain already has (canonicalization, content addressing, two-audit split, contractivity Gate, axiom cones) and GitHub as the substrate, with every claim either tested or declared and `NOT_EVALUATED` preserved until the preconditions for a verdict exist.

**Framework alignment:** this plan is the concrete instance of four industry frameworks, each of which supplies the vocabulary an auditor will check against:

| Framework | What it supplies | Where this plan uses it |
|---|---|---|
| **SLSA** (Supply-chain Levels for Software Artifacts) | Levels 1–4; provenance; hermetic builds; non-falsifiable attestations | S1–S3, S8 |
| **in-toto** | Attestation format (Statement v1); layout; verification | S2, S4 |
| **Sigstore** (cosign, Rekor) | Keyless signing; transparency log | S1, S4 |
| **NIST SSDF** (SP 800-218) | Practice groups: Prepare, Protect, Produce, Respond | All phases |
| **OpenSSF Scorecard** | Repo hygiene; measurable posture | S1, S7 |
| **Reproducible Builds** | Bit-for-bit rebuild; declared non-determinism | S3 |
| **SPDX / CycloneDX** | SBOM; dependency transparency | S1 |

The plan does not invent vocabulary. It applies the vocabulary at joints the chain has already identified.

---

## Architectural premises

1. **Sealing is per-joint, not per-repo.** A joint is sealed when a specific primitive is applied to a specific artifact and the property is tested. The joints already sealed: manifest canonicalization, schema bounds, artifact identity where pins flow, two-audit split at the verifier SDK, contractivity Gate at the runtime, axiom cone as a spec.
2. **The sealed state is the union of sealed joints plus declared residuals.** A repo is "sealed" when every joint that can be sealed is sealed and every joint that cannot is declared as a CI state (`green` / `declared-skip` / `blocked-with-named-blocker`).
3. **The pipeline is the spec.** The structure is the union of the pipeline's paths. Reverse-engineering goes pipeline-first, after the pipeline is simplified to the three honest states.
4. **GitHub is the trajectory executor.** Commit DAG, content addressing, review attestation, CI runtime are substrate, not rebuilt. What the chain adds is the check.
5. **Residuals are CI states, not docs files.** A residual declared in `RESIDUALS.md` and nowhere else is invisible to CI. A residual declared as a skipped job with a named reason is visible on every run.
6. **`NOT_EVALUATED` is preserved.** No phase advances the chain verdict. The verdict changes when a Phase 7 package is supplied and evaluated under an authority — not when the repo is sealed.

---

## Phase S0 — Baseline pipeline audit

**Scope:** Produce the "before" snapshot. Every CI job gets three fields: what path it reads, what it asserts, whether the job name matches the assertion. The output is a table with one row per job.

**Acceptance criteria (binary):**
- **S0.1** — Every job in the pipeline is enumerated with `{job, path_read, assertion, name_matches_assertion, status}`.
- **S0.2** — Every status is one of `green`, `red`, `declared-skip`, `blocked-with-named-blocker`. No "pre-existing" without a blocker name.
- **S0.3** — Every `name_matches_assertion: false` is listed as an overclaim to resolve (e.g., `lean` job that compiles-with-sorries and is named for proofs).
- **S0.4** — The audit is checked into the repo as `docs/ci-audit/S0-BASELINE.md`.

**Residual declared:** S0 measures the pipeline; it does not simplify it. The simplification is S1's work.

**What it does not establish:** that the pipeline is a spec. It establishes what the pipeline currently is.

---

## Phase S1 — Supply-chain basics (SLSA L1–L2, SSDF Protect)

**Scope:** The lowest-cost industry-standard joints. Commit signing, branch protection, dependency pinning (already partial via lockfiles), SBOM generation, OpenSSF Scorecard baseline.

**Deliverables:**
- **Signed commits.** GPG or SSH signing required on the default branch. `git log --show-signature` produces a verifiable chain.
- **Branch protection.** All required checks (from S0) are branch protection rules; a PR with a red required check cannot merge.
- **Dependency pinning.** Every external dependency (Lean `v4.32.2`, Kani, cargo, `prime-av-parser`, `uor-*` crates if adopted) is pinned in a manifest; a pin change requires a lockfile diff.
- **SBOM generation.** `cargo sbom` or `cargo cyclonedx` produces an SPDX/CycloneDX SBOM per release; the SBOM is checked in.
- **OpenSSF Scorecard.** Run on `main`; the score is checked in and diffed per release.

**Acceptance criteria (binary):**
- **S1.1** — `git log --show-signature main` shows a signed chain with no unsigned commits after the S1 merge.
- **S1.2** — Every job from S0's `green` and `blocked` rows is a branch protection rule.
- **S1.3** — Every external dependency has a pin in the manifest; `cargo tree` shows no unpinned transitive dependency for the tree's own crates.
- **S1.4** — A `SBOM.json` (SPDX or CycloneDX) exists and validates against the schema.
- **S1.5** — An `openSSF-scorecard.json` exists and is diffed against the prior release.

**Residual declared:** signing establishes *who* committed, not *what the commit means*. SBOM establishes *dependency identity*, not *dependency safety*.

**What it does not establish:** provenance of builds (S2), reproducibility (S3), whole-repo sealing (S4).

---

## Phase S2 — Attestation chain (SLSA L3, in-toto)

**Scope:** Every build produces an in-toto Statement v1 attestation linking source, build environment, and artifact. The attestation is stored alongside the artifact and referenced by content address.

**Deliverables:**
- **Build provenance.** For every artifact the pipeline produces (`.holo`, `.pholo`, `.av` packages, crate binaries), a provenance attestation is generated with subject (artifact hash), predicate (build inputs, builder identity, command), and materials (source commits).
- **in-toto Statement v1 format.** The attestation follows the in-toto Statement v1 schema. `uor-addr`'s in-toto wrapper (from the org scan) is the reference if the chain adopts it.
- **Attestation storage.** Attestations are stored at `attestations/<artifact-hash>/statement.json`, content-addressed, and referenced from the artifact's manifest.
- **Verification job.** A CI job verifies that every produced artifact has a matching attestation whose subject matches the artifact's hash.

**Acceptance criteria (binary):**
- **S2.1** — Every artifact produced by CI has an in-toto Statement v1 attestation in `attestations/`.
- **S2.2** — The attestation's `subject.digest` matches the artifact's `artifact_blake3` (or `body_digest` for manifests).
- **S2.3** — A CI job verifies the attestation chain and fails if any artifact lacks a matching attestation.
- **S2.4** — The attestation references the source commit by SHA and the builder identity (GitHub Actions workflow + run ID).

**Residual declared:** attestation establishes *the build occurred with these inputs*, not *the build is correct*. Correctness is the Lean/Kani/verifier work, not the attestation.

**What it does not establish:** reproducibility (S3). An attestation can be valid and the build non-deterministic.

---

## Phase S3 — Reproducible builds

**Scope:** Rebuild each artifact from the attested inputs and confirm bit-for-bit identity. Non-reproducible artifacts are declared with the reason and the dimensions of non-determinism.

**Deliverables:**
- **Per-crate rebuild verification.** For each crate, build twice from the same inputs (source + lockfile + toolchain pin) on the same host and confirm byte-identical output. For each artifact, rebuild and compare hashes.
- **Cross-host rebuild matrix.** For at least two supported hosts, confirm byte-identical output, excluding declared host-dependent fields (the `host` field in the attestation, if present).
- **Non-reproducibility register.** For each artifact that cannot be reproduced, a declaration: `{artifact, reason, dimensions_of_nondeterminism, mitigation_or_acceptance}`.
- **The guard.** `compute_digest`'s `assert_canonical_corpus_shape` guard already ensures the canonicalization is stable; the reproducibility check extends this to the full build.

**Acceptance criteria (binary):**
- **S3.1** — Every artifact whose inputs are pinned is rebuilt byte-identically on the same host.
- **S3.2** — At least two hosts produce byte-identical output for the artifacts that don't embed host-dependent fields.
- **S3.3** — Every non-reproducible artifact has a register entry with the reason and the dimensions.
- **S3.4** — The reproducibility check runs in CI and fails when an artifact's rebuild hash does not match.

**Residual declared:** non-reproducibility is declared, not hidden. A non-reproducible build is a documented trust surface, not a defect in this phase's criterion.

**What it does not establish:** that a reproducible build is *correct*. It establishes that the build is *deterministic*.

---

## Phase S4 — Whole-repo Merkle attestation

**Scope:** The joint that makes the repo *sealed as a tree*, not just *sealed at individual joints*. A Merkle root over every file at a commit, signed, and transparency-logged.

**Deliverables:**
- **Tree hash computation.** For a commit `C`, compute `tree_hash(C)` = Merkle root over `(path, content_hash)` pairs for every tracked file. `content_hash` is `compute_digest`-compatible (canonical form).
- **Signed tree attestation.** `tree_hash(C)` is signed by the repo maintainer's key and stored in `attestations/tree/<commit>.json`.
- **Transparency log entry.** The signed tree attestation is submitted to a transparency log (Rekor or equivalent). The log entry ID is referenced in the attestation.
- **Verification job.** A CI job computes `tree_hash(head)` and confirms it matches the latest signed attestation for the commit.

**Acceptance criteria (binary):**
- **S4.1** — `tree_hash(C)` is computed for every commit on `main` and stored.
- **S4.2** — The tree attestation is signed and the signature verifies against the maintainer's public key.
- **S4.3** — The transparency log entry exists and references the tree hash.
- **S4.4** — A CI job recomputes `tree_hash(head)` and fails on mismatch.

**Residual declared:** the tree hash establishes *the repo is in this state at this commit*. It does not establish *the state is correct*, *the maintainer is honest*, or *the signing key is uncompromised*.

**What it does not establish:** the `NOT_EVALUATED` verdict. A sealed repo is a sealed *state*, not a *verdict*.

---

## Phase S5 — Prime attribution and the cone check

**Scope:** The additive evolution mechanism. Files become irreducible tensors (header + telemetry hook), folders become composite states (sum of file tensors), and the existing Sentinel Gate (`‖A · diag(λ)‖₁ < 1` in PosRat) filters additions at the folder level.

This phase is applied **one directory at a time**, starting with `docs/adr/`, per the incremental path. Each directory must fully pass its own acceptance criteria before the next begins.

**Deliverables:**
- **Tensor header schema.** `{spectral_radius, prime_dimensions, rank, sub_parts}` per file. The schema is versioned; headers are validated.
- **Telemetry hook.** Per-language function computing `(spectral_radius, prime_dimensions, rank)` from the file's content, checking against declared. Mismatch = fail. Hook runs on every PR touching the directory.
- **Folder aggregate.** The folder's `(A, λ)` is assembled from the files' tensors; `A` is the cross-file dependency adjacency; `λ` is the vector of file spectral radii.
- **Cone check.** A CI job reads the folder's `(A, λ)`, computes `‖A · diag(λ)‖₁` in PosRat, and fails the PR if `≥ 1`.
- **Sub-parts definition.** Per language: what the file's syntactic sub-components are. "Irreducible" means the file's tensor is not the sum of its sub-parts' tensors; the definition is language-specific and declared in the tensor header schema.

**Acceptance criteria (binary), per directory:**
- **S5.1** — Every file in the directory has a valid tensor header.
- **S5.2** — The telemetry hook recomputes each file's tensor and confirms it matches the declared header.
- **S5.3** — The cone check runs on every PR touching the directory and passes on the current state.
- **S5.4** — A deliberately non-contractive addition (a file whose tensor would push `‖A · diag(λ)‖₁ ≥ 1`) is rejected by the cone check (negative control).
- **S5.5** — The sub-parts definition for the directory's languages is declared and referenced from the tensor header schema.

**Residual declared:** the sub-parts definition is language-specific and per-directory; "irreducible" is a declaration checked by the hook, not a mathematical theorem. The cone check enforces contractivity, not correctness.

**What it does not establish:** that a contractive change is *safe*. Contractivity is a stability property, not a correctness property.

---

## Phase S6 — `.av/` restructure (pipeline-first)

**Scope:** Consolidate the tree into the `.av/` layout (Rust footprint, OSCAL-shaped `contracts/`), driven by the pipeline reading the new paths rather than by design decision.

**Deliverables:**
- **Target pipeline design.** The job set that reads `.av/contracts/` and `.av/library/` instead of `crates/` and `lean/`. This is the spec the restructure satisfies.
- **Diff.** Current pipeline vs. target pipeline. The diff is the work list.
- **Restructure.** Move files; update imports; update CI paths.
- **Differential test.** The residual register is byte-identical (or its differences are declared); the test counts are unchanged.

**Acceptance criteria (binary):**
- **S6.1** — The target pipeline is documented and reads only `.av/contracts/` and `.av/library/`.
- **S6.2** — The diff between current and target pipeline is checked in as the work list.
- **S6.3** — After restructure, every job in the target pipeline is `green`, `declared-skip`, or `blocked-with-named-blocker`.
- **S6.4** — The residual register is byte-identical, or each difference is declared (`resolved`, `moved`, `new`).
- **S6.5** — The test counts match the S0 baseline, or each change is declared.

**Residual declared:** a restructure that changes paths can change `compute_digest` inputs (if pins are path-dependent). The differential test (S6.4, S6.5) catches this; the pins that change are declared as part of the diff.

**What it does not establish:** that `.av/` is the *right* structure. It establishes that the pipeline reads it and the tests pass.

---

## Phase S7 — Residual register consolidation

**Scope:** Every residual currently declared in a docs file becomes a CI state. Every not-established item is a job that is `declared-skip` (with a reason) or `blocked-with-named-blocker`.

**Deliverables:**
- **Residual inventory.** Every residual across the tree (`RESIDUALS.md`, ADR-declared, not-established list, `frontier.toml`) is enumerated.
- **CI state mapping.** Each residual maps to one of: `green` (closed), `declared-skip` (deliberately not run, reason), `blocked-with-named-blocker` (cannot run, blocker named), `not-yet-in-scope` (planned, no blocker yet).
- **Consolidated register.** `docs/residuals/REGISTER.md` lists every residual with its CI state and a link to the job that enforces it.

**Acceptance criteria (binary):**
- **S7.1** — Every residual in the tree appears in the consolidated register.
- **S7.2** — Every residual has a CI state (`green` / `declared-skip` / `blocked` / `not-yet-in-scope`).
- **S7.3** — Every `blocked` residual has a named blocker.
- **S7.4** — Every `declared-skip` residual has a reason.
- **S7.5** — The consolidated register is referenced from `README.md` and is diffed per release.

**Residual declared:** the register itself is a declaration, not an establishment. It makes the residuals visible; it does not close them.

---

## Phase S8 — The sealed state

**Scope:** The end state. Every joint that can be sealed is sealed; every residual is a declared CI state; `NOT_EVALUATED` is preserved.

**Deliverables:**
- **Sealed joints inventory.** Every joint (from the earlier list plus the ones added in S1–S6) with its sealing primitive and its test.
- **The sealed state attestation.** A statement, signed and logged, that says: "At commit `C`, the following joints are sealed by the following primitives, and the following residuals are declared as CI states."
- **The preserved line.** `NOT_EVALUATED` with the not-established list, unchanged.

**Acceptance criteria (binary):**
- **S8.1** — The sealed joints inventory is complete (every joint in the earlier six plus S1–S6's additions).
- **S8.2** — The sealed state attestation is signed, logged, and references the tree hash from S4.
- **S8.3** — The residual register from S7 is complete and referenced.
- **S8.4** — The preserved line is present in `README.md` and in `docs/residuals/REGISTER.md`.

**Residual declared:** the sealed state is a *capacity*, not a *verdict*. `NOT_EVALUATED` is preserved because the sealed repo is a state, not a Phase 7 package.

**What it does not establish:** that the repo is *trustworthy*, *correct*, or *authorized*. It establishes that the joints are sealed and the residuals are declared.

---

## Cross-phase invariants

1. **Every phase's acceptance criterion is binary.** "Mostly done" is not a state.
2. **Every phase declares its residual.** The residual is what the phase does not establish and what makes the next phase's scope larger.
3. **The pipeline is the spec.** Every structural claim is backed by a job that reads a path.
4. **`NOT_EVALUATED` is preserved through every phase.** No phase advances the verdict.
5. **The residual register does not shrink.** It is consolidated (S7) but not removed.
6. **Every external dependency is pinned and declared.** Toolchain, Kani, cargo, GitHub features. A pin change is a deliberate move, not a silent one.
7. **Failures are CI states, not docs files.** Green / declared-skip / blocked-with-named-blocker. No "pre-existing" without a named blocker.

---

## The not-established list (final form, preserved through the plan)

No crossing. No witnessed Phase 6. No governance authorization. No license legality claim. No receipt soundness claim. No consumer verifier correctness claim. No generation-level DDC. No revocation reach. No PIRTM→LexLean generation pipeline as executable code. The `SQD.lean` proofs remain 4 sorries. The Lean↔Rust correspondence for `sqd` remains unestablished. The modified-kernel accept-path equivalence remains unestablished. The Godot Kuramoto residuals (1), (4) remain wholly unestablished.

Plus the ones this plan names:

- The sub-parts definition for the irreducibility check is language-specific and declared per directory, not universally established.
- The codebase state space and change operator for the "calculator evolves the codebase" mechanism are defined per-directory in S5, not universally.
- The residual register consolidation (S7) makes residuals visible; it does not close them.
- The sealed state (S8) is a capacity, not a verdict.

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

---

## The one-sentence summary

> *Nine phases (S0–S8) applying SLSA, in-toto, Sigstore, NIST SSDF, OpenSSF Scorecard, and Reproducible Builds to the joints the chain has already identified, each with binary acceptance criteria, each reverse-engineered from a CI job that reads a path, with the residual register consolidated into CI states rather than docs files, prime attribution and the cone check applied one directory at a time, the `.av/` restructure driven by the pipeline reading the new paths, and `NOT_EVALUATED` preserved through every phase because sealing the repo is a capacity — the joints are sealed — not a verdict, which changes only when a Phase 7 package is supplied and evaluated under an authority.*
