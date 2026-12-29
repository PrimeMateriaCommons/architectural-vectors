<!-- s5-tensor: lambda=0.0510 irreducible=true transmission=local -->
# Phase S1 — Typewriter Foundation and First Contract Types

**Status:** Contract. The S1 contract renders to the typewriter's specification, the minimum viable typewriter, the first two contract types (audit, supply-chain), and the self-rendering demonstration. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S0 contract (the audit measurement that S1's rendered outputs must satisfy).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S1 is

S0 measured the pipeline and named the typewriter as the layer beneath itself. S1 builds that layer. The recursion is the point:

- S0 is a contract. It renders to the audit script, the baseline, the CI job, the docs.
- The typewriter renders contracts. S0's outputs are its first rendered set.
- If the typewriter does not exist, **S0's contract is its specification.**
- S1 builds the typewriter, so S0 can render.
- S1's own work is also rendered by the typewriter — the typewriter's specification, the audit script, the baseline template, the supply-chain contracts are all rendered from S1's contract.
- The self-rendering demonstration (S1e) is where the typewriter renders its own files from its own contract — the recursive proof that the layer works.

The bootstrapping is:
1. **S1a** — Specification, written manually.
2. **S1b** — Minimum viable typewriter, written manually.
3. **S1c** — Typewriter renders S0. First rendered output.
4. **S1d** — Typewriter renders S1's supply-chain contracts. Second contract type, proving generalization.
5. **S1e** — Typewriter renders itself from `typewriter.av`. The demonstration.

Every step after S1b is rendered; S1b itself is the last manual artifact in the phase.

---

## 2. What the typewriter is — the exact function

A typewriter is a function:

```
render: (contract, template) → file
```

Where:

| Parameter | What it is | Established by |
|---|---|---|
| **Contract** | An `.av` block declaring a typed artifact: its fields, their types, their bounds, its acceptance criteria | S1a — the contract format |
| **Template** | A rendering rule for a contract type: how a contract of type T produces a file of type F | S1a — the template set |
| **File** | The rendered output, content-addressed, matched against the contract's acceptance criteria | S1c — the first rendering |
| **Renderer** | The function that reads contract + template, produces file | S1b — the minimum viable typewriter |

The renderer is deterministic: `(contract, template)` → byte-identical file on every run. The file is content-addressed (`sha256:`), and the address is recorded alongside the file. The rendering is attested (a receipt that says "this file was rendered from this contract with this template at this version").

### The typewriter's cone-instances

S1 exercises three of the seven cone-instances from S0's taxonomy:

| Instance | What the typewriter checks | Where |
|---|---|---|
| **`cursor`** | Which template applies to which contract type; where the output lands | `render` selects the template |
| **`canonical`** | The contract's content is canonicalized before rendering | `compute_digest` on the contract body |
| **`attestation`** | The rendering is recorded, content-addressed, checkable | The receipt per rendering |

The typewriter does not exercise `lean4`, `kuramoto`, `sqd`, or `tensor` — those are the other instances' checks. S1 establishes the typewriter's coordination of `cursor`, `canonical`, and `attestation`; the other instances are coordinated in later phases.

---

## 3. The contract format (S1a)

The typewriter's first input is the contract format. A contract is an `.av` block:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "pipeline.audit"       # a contract type identifier
acceptance = [
  "the rendered script parses all workflow YAML",
  "the rendered baseline contains all required fields",
  "the rendered CI job invokes the rendered script",
]

[typewriter.inputs]
workflows = ".github/workflows/*.yml"
justfile = "justfile"
external_checks = "docs/ci-audit/external-checks.toml"

[typewriter.outputs.audit_script]
path = "docs/ci-audit/audit.sh"
template = "scripts/audit.sh.tmpl"
mode = "0755"

[typewriter.outputs.baseline]
path = "docs/ci-audit/S0-BASELINE.md"
template = "docs/ci-audit/baseline.md.tmpl"
requires = ["audit_script"]

[typewriter.outputs.ci_job]
path = ".github/workflows/s0-audit.yml"
template = ".github/workflows/s0-audit.yml.tmpl"
requires = ["audit_script"]

[typewriter.outputs.docs]
path = "docs/ci-audit/README.md"
template = "docs/ci-audit/README.md.tmpl"
```

Every contract has four sections:
- `[typewriter.spec]` — the contract's type, schema version, acceptance criteria
- `[typewriter.inputs]` — what the contract reads
- `[typewriter.outputs.*]` — one block per output file, with its path, template, and dependencies
- (optional) `[typewriter.metadata]` — author, date, supersedes, links

The contract is itself `.av`-shaped. It renders to files the same way any `.av` block does.

**Templates.** Each output has a template. A template is a deterministic function from the contract's fields to the output's bytes. Templates are versioned; a template change is a contract change.

**Acceptance criteria.** Each contract declares its acceptance criteria. The typewriter verifies them after rendering: does the rendered file match the contract's declaration? A file that exists but doesn't match is a `red` rendering; the typewriter refuses to declare the rendering successful.

---

## 4. The minimum viable typewriter (S1b)

The first version of the renderer. It handles:

| Capability | What it does | What it doesn't |
|---|---|---|
| Read `.av` contract | Parse TOML-shaped blocks | Parse every `.av` block type (only what S0/S1 need) |
| Select template | By contract type and output name | Template inheritance, template composition |
| Render | Tera or equivalent templating | Non-text templates (binary outputs, API calls) |
| Write output | Deterministic, atomic, content-addressed | Concurrent rendering (single-threaded first) |
| Verify acceptance | Read the rendered file, check the criteria | Execute the rendered file (that's CI's job) |
| Attest | Emit a receipt: `{contract_hash, template_hash, output_hash, timestamp, typewriter_version}` | Sign the receipt (S2's work) |
| Self-render | The typewriter's own contract renders the typewriter's files | (S1e) |

The minimum viable typewriter is ~500–1000 lines of Rust. It is not the final typewriter; it is the first version that renders S0 and S1's contracts. Later versions extend it.

**What the minimum version deliberately does not do:**

- **No template inheritance.** A template is a single file; there's no `extends` or `include`.
- **No cross-contract composition.** A contract's outputs are independent; one contract doesn't reference another's outputs (the `requires` field is a check, not a composition).
- **No rendering-time cone checks.** The typewriter renders; it doesn't verify the rendered file against the cone-instances. That's the CI pipeline's work (S0's audit).
- **No dynamic output paths.** Every output's path is declared in the contract; no computed paths.
- **No binary outputs.** Text only.

These are deliberate limits. They make the minimum version auditable by inspection; they also mean the typewriter's completeness is a residual (the full typewriter handles what the minimum doesn't).

---

## 5. Render S0 (S1c)

The typewriter's first rendering: S0's contract renders to S0's files.

| Contract output | Renders to | Verified by |
|---|---|---|
| `audit_script` | `docs/ci-audit/audit.sh` | The script parses the workflows; the baseline matches S0's fields |
| `baseline` | `docs/ci-audit/S0-BASELINE.md` | All required sections present; all six fields per row; content-addressed |
| `ci_job` | `.github/workflows/s0-audit.yml` | The job runs the audit; the baseline is diffed per PR |
| `docs` | `docs/ci-audit/README.md` | The docs reference the audit, the baseline, the CI job |

**Acceptance criteria for S1c:**

- **S1c.1** — `docs/ci-audit/audit.sh` exists, is executable, and produces `S0-BASELINE.md` on the current tree.
- **S1c.2** — `S0-BASELINE.md` contains every required section (Summary, Jobs, Overclaim catalog, Blocker catalog, Skip catalog, Undefined, Path classification, Typewriter audit, Out of scope, Known gaps).
- **S1c.3** — Every job row in `S0-BASELINE.md` has all six fields (job, path_read, assertion, instance, name_matches_assertion, status+blocker/skip/fixable).
- **S1c.4** — `.github/workflows/s0-audit.yml` invokes `audit.sh` and posts the baseline diff as a PR comment.
- **S1c.5** — `docs/ci-audit/README.md` explains the audit, references the baseline, and links the CI job.
- **S1c.6** — The rendered files are byte-identical on two runs of the renderer (determinism).
- **S1c.7** — The rendered files are content-addressed; the addresses are recorded in the receipt.

If S1c passes, the typewriter is established for the first contract type. If it fails, the residual is named: which output, which acceptance criterion, which file.

---

## 6. Render S1's supply-chain contracts (S1d)

With the typewriter working for S0's contract type, S1 renders the supply-chain basics as contracts:

| Contract type | Outputs | What it establishes |
|---|---|---|
| **`commit_signing`** | `.gitconfig` (or GitHub settings script), docs | Signed commits required on `main` |
| **`branch_protection`** | GitHub API setup script, config file, docs | All green S0 jobs are branch protection rules |
| **`dependency_pinning`** | `pinned-deps.toml` (declared pins), lockfile check script | Every external dependency pinned; a pin change requires a lockfile diff |
| **`sbom`** | SBOM generation script, schema check | SPDX or CycloneDX SBOM produced per release |
| **`scorecard`** | Scorecard workflow YAML, baseline file | Scorecard runs; score diffed per release |

Each is a contract of a new type. The typewriter handles them because the contract format is general: a contract declares outputs and templates; a template is a text-transformation function.

**The generalization test:** if the typewriter handles S0's contract type and the five supply-chain contract types without changes to its core, the typewriter's format is general enough for the remaining phases. If any contract type requires a core change, that's a finding: the format needs extension.

**Acceptance criteria for S1d:**

- **S1d.1** — Each of the five supply-chain contract types renders to its outputs; the outputs are byte-identical on two runs.
- **S1d.2** — The typewriter's core does not change between S0's contract type and the supply-chain contract types (no per-type branching in the renderer).
- **S1d.3** — Each rendered output matches its contract's acceptance criteria.
- **S1d.4** — The `commit_signing` contract's output is applied (commits on `main` are signed going forward); the rendered config is committed.
- **S1d.5** — The `branch_protection` contract's output is applied (the branch protection rules are set); the setup script and config are committed.
- **S1d.6** — The `dependency_pinning` contract's output is applied (pins are recorded); the lockfile check runs in CI.
- **S1d.7** — The `sbom` and `scorecard` contracts render to their scripts/workflows; the first SBOM and Scorecard run is recorded.

If S1d passes, the typewriter's contract format is general; the remaining phases (S2–S8) are new contract types using the same typewriter.

---

## 7. The self-rendering demonstration (S1e)

The typewriter renders its own files from its own contract:

| The typewriter's contract | Renders to |
|---|---|
| `typewriter.av` | The typewriter's source, tests, docs, and spec |

This is the recursive demonstration the chain has seen before (Template applied to itself, LexLean partially self-hosting). If it works:

- The typewriter is self-hosting in the same sense the Template is.
- The typewriter's files are determined by its contract, not hand-written.
- The residual — does the self-rendering preserve the typewriter's behavior? — is the same class as every other translation fidelity question.

If it does not work (the typewriter cannot render its own complexity), the residual is declared: the typewriter's own files are hand-written, and the self-rendering is deferred. That's an honest state, and it's what most self-hosting attempts look like in their first version.

**Acceptance criteria for S1e:**

- **S1e.1** — `typewriter.av` exists as a contract; it declares the typewriter's own files as outputs.
- **S1e.2** — The typewriter renders `typewriter.av` to the typewriter's files; the outputs are byte-identical to the hand-written files (or the differences are declared).
- **S1e.3** — If byte-identical: the typewriter is self-hosting; the demonstration is recorded.
- **S1e.4** — If not byte-identical: the differences are declared as residuals (which files, which contracts, which templates do not yet self-render).
- **S1e.5** — The self-rendering is attested; the receipt records which files were rendered, from which contract, at which version.

The self-rendering demonstration is the strongest claim in S1. It is either established (byte-identical) or declared (differences named). Either is honest; claiming self-hosting without the demonstration is not.

---

## 8. The typewriter's residual register

Every residual from S1, declared with its status:

| Residual | What it is | Status |
|---|---|---|
| **Renderer correctness** | `render(contract, template) → file` produces the file the contract specifies | Partially established — S1c and S1d test it on six contract types |
| **Template completeness** | Every contract field has a template representation; no field is silently dropped | Not established — needs the field-coverage check |
| **Contract format generality** | The format handles all future contract types without core changes | Partially established — S1d tests the generalization; S2–S8 will test further |
| **Determinism** | Same contract + same template → byte-identical file | Established for S1's contract types; needs continuous verification |
| **Canonicalization bound** | The contract's content is canonicalized before rendering | Inherited from `compute_digest`; the BMP/integer bounds apply |
| **Attestation completeness** | Every rendering is recorded; the receipt is checkable | Partially established — receipts exist; signing is S2 |
| **Self-rendering** | The typewriter renders its own files | Demonstrated at S1e, or declared as residual |
| **Template versioning** | A template change is a contract change; the version is recorded | Not established — needs the version-pinning mechanism |
| **Render-time conformance** | The rendered file matches the contract's acceptance criteria | Established for the criteria that can be checked; some require execution (CI's job) |

The residual register is the honest boundary of what S1 establishes. Everything above it is S2's work or later.

---

## 9. What S1 does not establish

| Claim | Why S1 doesn't establish it |
|---|---|
| That the typewriter is *correct* in general | It is correct for S1's contract types; the general correctness is a residual |
| That all future contract types will work | S1d tests the generalization; S2–S8 will test further; the format may need extension |
| That the rendered files are *correct* | A file can be rendered correctly and still be wrong. The rendered file's correctness is the pipeline's job (S0's audit); S1 renders the files, not their correctness |
| That the cone-instances are coordinated | S1 exercises `cursor`, `canonical`, `attestation`; the others are later |
| That the pipeline is sealed | S1 renders files; the sealing is S2–S8 |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |

---

## 10. Acceptance criteria (summary)

- **S1.1** — The contract format exists as an `.av` schema; S0's contract and the five supply-chain contracts validate against it.
- **S1.2** — The minimum viable typewriter is implemented and passes its own tests (deterministic rendering, template selection, acceptance verification, attestation).
- **S1.3** — S0's contract renders to `audit.sh`, `S0-BASELINE.md`, `s0-audit.yml`, `README.md`; all acceptance criteria pass.
- **S1.4** — The five supply-chain contracts render to their outputs; the typewriter's core does not change between contract types (generalization test).
- **S1.5** — The supply-chain outputs are applied (commits signed, branch protection set, pins recorded, SBOM generated, Scorecard run).
- **S1.6** — The self-rendering demonstration is performed: `typewriter.av` renders the typewriter's files, byte-identical or declared differences.
- **S1.7** — The typewriter's residual register is published with the status of each residual.
- **S1.8** — The rendered files are content-addressed; the attestation chain (receipts) exists; S2 will sign it.

---

## 11. Failure modes specific to S1

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Renderer bug** | The rendered file differs from the template's intent | Tests on known contracts; acceptance verification catches diffs |
| **Template drift** | The template changes but the contract doesn't | Template versioning; a template change requires a contract version bump |
| **Silent field drop** | A contract field has no template representation and is silently ignored | Field-coverage check: every contract field has a template reference |
| **Contract format overfitting** | The format works for S0 but not for the supply-chain contracts without core changes | Generalization test (S1d.2) is the check |
| **Self-rendering divergence** | The typewriter renders its own files differently from the hand-written versions | Declared as residual (S1e.4); self-rendering is the demonstration, not a requirement |
| **Rendering without attestation** | Files exist but no receipt records the rendering | Attestation completeness check (S1e.5) |
| **Typewriter not the layer beneath** | The typewriter is treated as a tool, not the substrate | The recursion (typewriter renders itself) is the proof it's the layer |

---

## 12. Handoff to S2

S1's outputs feed S2 (attestation chain):

| S1 output | S2 use |
|---|---|
| The contract format | S2's contracts are instances of the same format |
| The typewriter's attestation receipts | S2 signs them; the in-toto Statement v1 format is the schema |
| The rendered supply-chain configs | S2's provenance attestation references them |
| The self-rendering receipt | S2's first signed attestation: "the typewriter's files were rendered from `typewriter.av` at version X" |

The transition: S1 renders files with unsigned receipts; S2 signs them. The rendering is established; the signing is S2's work.

---

## 13. One sentence

> *S1 builds the typewriter — the layer beneath S0 — with a contract format (`typewriter.av` blocks), a minimum viable renderer (~500–1000 lines, deterministic, template-driven, content-addressed, attested), a first contract (S0's audit), five supply-chain contracts proving the format generalizes, and the self-rendering demonstration (`typewriter.av` renders the typewriter's own files), establishing the typewriter for three cone-instances (`cursor`, `canonical`, `attestation`) with a declared residual register for what S1 does not establish.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S1 renders files; it does not verify their correctness. The rendered files' correctness is the pipeline's green/red states (S0's audit); the typewriter's correctness is a residual; the chain verdict is unchanged because the verdict is gated on a supplied Phase 7 package and an authority, neither of which depends on whether the typewriter renders.
