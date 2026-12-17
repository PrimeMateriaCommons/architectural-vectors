<!-- s5-tensor: lambda=0.0436 irreducible=true transmission=local -->
# Phase S8 — The Sealed State and the Preserved Verdict

**Status:** Contract. The S8 contract renders to the sealed-state attestation, the sealed-joints inventory, the release-seal script, the CI job, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S0–S7 (every prior phase's outputs are referenced by the sealed-state attestation), and the maintainer's key (the terminus of the attestation-of-attestation chain from S2e).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S8 is

S0 measured the pipeline. S1 built the typewriter. S2 signed the attestations. S3 verified reproducibility. S4 established tree-state identity. S5 sealed the folder joints. S6 restructured the tree. S7 made every residual visible. S8 **attests the sealed state as a release-level claim, and preserves the verdict as a separate claim that the seal does not supply.**

S8 is the phase where the temptation to declare victory is highest. The sealed state is the culmination of seven phases of sealing work; the natural reading is "the repo is sealed, therefore done." The discipline requires the opposite: **the sealed state is a capacity, not a verdict, and S8 is the phase where the distinction is most explicitly drawn.**

S8 does not do new sealing work. It attests the seal that S0–S7 built, enumerates what is sealed and what is not, and preserves the `NOT_EVALUATED` verdict as the separate claim that the seal does not — and cannot — supply.

---

## 2. What "sealed" means — the precise definition

The word "sealed" has been used across the conversation. S8 makes it precise:

> **A joint is sealed when: (a) a specific primitive is applied to a specific artifact, (b) the primitive's application is tested, (c) the test's result is attested, and (d) the attestation is signed and logged.**

A sealed joint has four attributes:

| Attribute | What it is | Where it lives |
|---|---|---|
| **Primitive** | The specific mechanism applied (canonicalization, content addressing, two-audit split, contractivity Gate, cone check, Merkle hashing, etc.) | The joint's S-phase |
| **Artifact** | The specific object the primitive is applied to (manifest content, schema, rendered file, artifact hash, tree state, folder tensor) | The joint's path |
| **Test** | The check that establishes the primitive's application is correct | The joint's CI job |
| **Attestation** | The signed, logged record of the test's result | S2's attestation chain |

**A joint without an attestation is not sealed.** It may be tested (S0's green state), but the test result is not a signed, logged claim. S8 seals only what S2 has attested and S3 has verified.

**The sealed state is the set of sealed joints, at a specific commit, attested at a specific release.** It is a *state*, not a *property*. A joint sealed at release R1 is not sealed at release R2 unless the R2 attestation confirms it.

---

## 3. The sealed-joints inventory

S8's primary deliverable. Every joint S0–S7 sealed, with its four attributes:

| Joint | Primitive | Artifact | Test | Attestation |
|---|---|---|---|---|
| **`canonical`** | RFC 8785-style canonicalization + BMP/integer guard | Manifest content (`compute_digest`) | S0: `cargo test -p phase7-federation` (29 tests); S1: byte-identical rendering | S2: `rendering-attestation` for each rendered file |
| **`attestation`** | in-toto Statement v1 + Sigstore keyless + Rekor | Every rendered file, every build artifact, every tree state | S2: signature valid + log inclusion + subject match | S2: the attestation itself (the attested thing is the check) |
| **`reproducibility`** | Clean-environment rebuild + hash compare | Every attested artifact | S3: rebuild matches or mismatch registered | S3: `reproducibility-attestation` per artifact |
| **`tree`** | Merkle root over `git ls-files` in `av/tree/v1` | The tree at commit C | S4: tree hash matches or new attestation exists | S4: `tree-attestation` per commit |
| **`tensor`** | Per-language header computation + irreducibility check | Every file in a tensor-headed directory | S5: hook recomputes, matches declared | S5: `cone-check-attestation` per directory per commit |
| **`kuramoto`** | `‖A · diag(λ)‖₁ < 1` in PosRat | The folder state | S5: cone check passes or fails with diagnostic | S5: same as `tensor` |
| **`sqd`** | Exact rational arithmetic (PosRat) | The matrix operations in S5; the `sqd` crate | S5: no floats, deterministic; `sqd` tests pass | S5: same as `tensor`; `sqd`'s own tests |
| **`cursor`** | Typewriter's `(contract, template) → file` | Every rendered file | S1: byte-identical on two runs | S2: `rendering-attestation` |
| **`residuals`** | Register consolidation + audit | Every residual in the tree | S7: audit passes (no MISSED, no FABRICATED, no UNAUDITED) | S7: register content-addressed; diffed per release |
| **`lean4`** | `#print axioms` cone report | Every Lean proof in the tree | S0: `lean` job status; `SQD.lean` currently `red` (4 sorries) | S2: `verification-instances` field in build attestation |
| **`pipeline`** | S0's audit + S7's CI-state mapping | The pipeline itself | S0: audit complete; S7: register complete | S7: the register is the pipeline's state |

**Every joint in the inventory has all four attributes.** A joint with a primitive and a test but no attestation is `not-yet-sealed` — tested but not signed. A joint with an attestation but no test is `unverifiable` — signed but not checked. **The inventory's completeness is the sealed-state claim**: every joint that *can* be sealed is in the inventory with all four attributes, or it is in the `not-sealed` list (§4).

---

## 4. What is NOT sealed — the honest boundary

The sealed-state attestation carries an explicit `not-sealed` list. Every joint that could be sealed but isn't, and every joint that cannot be sealed:

**Not sealed — requires governance:**
- The chain verdict `NOT_EVALUATED` (G1)
- Governance authorization (G1)
- License legality (legal determination)
- `machine_usability: NOT_ESTABLISHED` (G1)

**Not sealed — requires external system:**
- Receipt soundness (Poseidon2 / ZK system)
- Consumer verifier correctness (the consumer's implementation)
- Generation-level DDC (Phase 6 witness)
- Revocation reach (revocation protocol)
- `uor-conformance` cross-language vectors (the conformance suite)

**Not sealed — requires decision:**
- Composition rule (union / intersection / parameterized)
- `holo` / `pholo` container decision
- Per-language tensor computation algorithms (the mechanism is sealed; the algorithm is per-language)
- Sub-parts definition per language (declared, not sealed)

**Not sealed — implemented but not attested:**
- `SQD.lean`'s 4 sorries (the Lean4 joint is `red`; the proofs are not established)
- `pirtm-mcp`'s `surface_audit` (blocked on sibling crates)
- `audit-apps` / `verify-template` (blocked on absent external paths)
- The polyglot adapters (Python, Ruby, Lua, Scheme, JS — the `frontier.toml` registers are declared, not sealed)

**Not sealed — not yet attempted:**
- The modified-kernel accept-path equivalence
- The witness-format correspondence to the prime-kernel's forbidden surface
- The rustc → `.holo` artifact translation
- The Godot Kuramoto residuals (1) and (4)

**The `not-sealed` list is the sealed-state attestation's honesty.** A consumer reading the attestation knows: *these joints are sealed; these are not; and here is why each not-sealed item is not sealed (requires governance / external system / decision / implementation / attempt).* The attestation says more about what is *not* sealed than about what is.

---

## 5. The sealed-state attestation

The attestation is an in-toto Statement v1, signed (Sigstore keyless by default) and logged (Rekor by default):

```json
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [
    {"name": "<release tag>", "digest": {"sha256": "<tree hash from S4>"}}
  ],
  "predicateType": "https://av/sealed-state/v1",
  "predicate": {
    "release": "<tag>",
    "commit": "<commit sha>",
    "tree_hash": "sha256:<S4 tree hash>",
    "sealed_at": "<timestamp>",
    "maintainer_key": "<key fingerprint from pinned-deps.toml>",

    "sealed_joints": [
      {
        "joint": "canonical",
        "primitive": "RFC 8785-style + BMP/integer guard",
        "artifact": "manifest content",
        "test": "S0: 29 tests pass; S1: byte-identical rendering",
        "attestation": "<S2 rendering attestation hash>"
      },
      ...
    ],

    "not_sealed": [
      {"joint": "chain-verdict", "reason": "requires governance (G1)"},
      {"joint": "license-legality", "reason": "requires legal determination"},
      {"joint": "sqd-lean-proofs", "reason": "4 sorries; implemented but not attested"},
      ...
    ],

    "residual_register": {
      "path": ".av/residuals/REGISTER.md",
      "hash": "sha256:<register hash>",
      "summary": {
        "green": <n>,
        "red": <n>,
        "declared-skip": <n>,
        "blocked": <n>,
        "not-yet-in-scope": <n>,
        "pending[governance]": <n>,
        "pending[decision]": <n>,
        "pending[external-system]": <n>
      }
    },

    "preserved_declarations": {
      "not_established_list": "<verbatim from README>",
      "chain_verdict": "NOT_EVALUATED"
    },

    "attestation_chain_terminus": "maintainer_key:<fingerprint>"
  }
}
```

**Key fields:**

- **`sealed_joints`** — the inventory from §3, each with its four attributes.
- **`not_sealed`** — the honest boundary from §4, each with its reason.
- **`residual_register`** — the S7 register's hash and summary; the sealed state references the register, not replaces it.
- **`preserved_declarations`** — the not-established list and the `NOT_EVALUATED` line, verbatim. **These are in the attestation, not just the README**, so the attestation carries the verdict's preservation as a signed claim.
- **`attestation_chain_terminus`** — the maintainer's key fingerprint. The sealed state is signed by that key; the chain terminates there.

**What the attestation establishes:** at release R, commit C, the joints listed are sealed by the primitives listed with the evidence listed; the joints not listed are not sealed; the residual register is the complete list of residuals; the `NOT_EVALUATED` verdict is preserved.

**What the attestation does not establish:** that the sealed artifacts are *correct*, that the source is *trustworthy*, that the maintainer is *honest*, that the verification is *sufficient* for any consumer's use, or that the chain verdict should change.

---

## 6. The release-level seal

S4's tree hash is per-commit. S8's seal is per-release. The distinction:

| Level | What it seals | When it runs |
|---|---|---|
| **Per-commit** (S4) | The tree state at commit C | Every commit; content-addressed; attested |
| **Per-release** (S8) | The union of sealed joints at a tagged commit | Every tag; signed; logged; the sealed-state attestation |

**The release seal references the commit seal.** The sealed-state attestation's `subject.digest` is the S4 tree hash at the tagged commit. The commit is the state; the release is the attested state.

**A release seal is only as good as the commit seal it references.** If the commit's S4 tree hash is not signed and logged, the release seal's subject is unverified. The release-seal script checks: *the referenced commit's S4 attestation exists, is signed, and is logged.* A release seal without a commit seal is a finding.

**The release tag is a pin.** The tag is immutable; the sealed-state attestation is content-addressed; the release's identity is the tag + the attestation hash. A re-tag is a new release; the old attestation is preserved in the transparency log.

---

## 7. The recursion — S8's own attestation

S8's sealed-state attestation is itself:
- **Rendered** by the typewriter (S1) from the S8 contract
- **Signed** by S2's signing infrastructure
- **Reproducible** (S3) — rendering twice produces byte-identical output
- **Included in the tree hash** (S4) — the attestation is a tracked file; it's in `git ls-files`
- **Part of the tensor aggregate** (S5) — the attestation's file has a tensor header; it's in the folder's `(A, λ)`
- **In the restructured tree** (S6) — the attestation is at `.av/build/attestations/sealed-state-<release>.json`
- **In the residual register** (S7) — the "sealed state is established" claim is a residual; its status is `green` if the sealed-state attestation exists, signed, logged

**The recursion terminates at the maintainer's key** (S2e). The sealed-state attestation is signed by that key. The key is pinned in `pinned-deps.toml`. The `pinned-deps.toml` is in the tree hash. The tree hash is attested by S4, signed by S2. The chain terminates at the maintainer's key, which is trusted by the consumer, not by the chain.

**The recursive check:** does S8's sealed-state attestation reference a state that includes S8's sealed-state attestation? Yes — the attestation is in the tree hash, so the tree hash covers it; but the tree hash is computed *before* the attestation is signed (the attestation is created after the tree hash). The resolution: the sealed-state attestation is created *after* the tree hash, and its subject is the *pre-attestation* tree hash. The attestation's own file is then added to the tree, changing the tree hash. This is the "attestation-of-attestation" problem from S2e.

**The terminus resolves it:** the attestation's subject is the tree hash *at the commit the attestation is about*, not the tree hash *after* the attestation is added. The attestation is a post-hoc statement about a pre-attestation state. The consumer verifies: the subject tree hash matches the commit's S4 attestation; the sealed-state attestation is signed by the maintainer; the log inclusion is verified. The recursion does not need to close; it needs to *terminate*, and it terminates at the key.

---

## 8. The contract (S8a)

The sealed-state attestation is rendered by the typewriter, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "sealed.state"
acceptance = [
  "every sealed joint in S0-S7's inventory appears in the sealed_joints list with its four attributes",
  "every not-sealed joint appears in the not_sealed list with its reason",
  "the residual register hash matches S7's register at the release commit",
  "the not-established list and the NOT_EVALUATED line are verbatim from README",
  "the attestation chain terminates at the maintainer's key (from pinned-deps.toml)",
  "the subject tree hash matches S4's attestation at the release commit",
]

[typewriter.inputs]
sealed_joints_inventory = ".av/sealed-state/JOINTS.md"
not_sealed_inventory = ".av/sealed-state/NOT-SEALED.md"
residual_register = ".av/residuals/REGISTER.md"
s4_tree_attestation = ".av/build/attestations/tree-<commit>.json"
pinned_deps = "pinned-deps.toml"
readme = "README.md"
release_manifest = ".av/RELEASE.md"

[typewriter.outputs.sealed_state_attestation]
path = ".av/build/attestations/sealed-state-<release>.json"
template = "scripts/attestation.sealed-state.json.tmpl"

[typewriter.outputs.release_seal_script]
path = "scripts/release/seal.sh"
template = "scripts/release/seal.sh.tmpl"
mode = "0755"

[typewriter.outputs.ci_job]
path = ".github/workflows/s8-release-seal.yml"
template = ".github/workflows/s8-release-seal.yml.tmpl"

[typewriter.outputs.docs]
path = "docs/sealed-state/README.md"
template = "docs/sealed-state/README.md.tmpl"
```

The sealed-state attestation is **rendered**, not hand-written. The template reads the inputs (the joints inventory, the residual register, the preserved declarations, the maintainer key) and produces the attestation JSON. The rendering is attested (S2); the attestation is signed (S2); the signature is logged (S2c).

---

## 9. The sealed-state residual register

S8's own residuals:

| Residual | What it is | Status |
|---|---|---|
| **Seal is capacity, not verdict** | The sealed state establishes which joints are sealed; it does not establish that the artifacts are correct or authorized | Declared — the `not_sealed` list is the boundary |
| **`not_sealed` completeness** | The list of what is not sealed is bounded by what S0–S7 enumerated; a not-sealed joint that no one enumerated is invisible | Declared — the S7 register's `not-yet-in-scope` and `pending` rows are the cross-check |
| **Attestation chain terminus** | The chain ends at the maintainer's key; the key's trust is the consumer's, not the chain's | Declared — S2e's terminus |
| **Sealed-joint inventory completeness** | The inventory is bounded by the phases' outputs; a joint not in any phase's output is not in the inventory | Declared — the inventory is the union of S0–S7's outputs |
| **Release-level seal is only as good as the commit seal** | If the commit's S4 attestation is missing or unsigned, the release seal's subject is unverified | Verified by the release-seal script |
| **Recursion termination** | The sealed-state attestation's subject is the pre-attestation tree hash; the recursion terminates at the key, not at the attestation | Documented in §7 |
| **Attestation-of-attestation** | The sealed-state attestation is itself attested by S2; the chain terminates at the key | Documented |
| **Preserved verdict** | The `NOT_EVALUATED` line is in the attestation, verbatim; a drift is a finding | Verified by the audit |
| **Release tag immutability** | The tag is a pin; a re-tag is a new release | Declared |
| **The seal's own trust** | The sealed-state attestation is rendered by the typewriter, signed by the maintainer's key; its trust is the typewriter's (S1's residual) and the key's (S2e's terminus) | Declared |
| **The seal does not supply authority** | The seal is signed by the maintainer; the maintainer is not a governance authority (G1 is `NOT_ESTABLISHED`) | Declared — the `pending[governance]` residuals remain |
| **What a consumer does with the seal** | The consumer verifies the signature, the log inclusion, the subject tree hash, the sealed joints, the not-sealed list | Declared — the consumer's verification is their own implementation |

The largest residual is **the seal does not supply authority**. A signed seal from a maintainer who is not a governance authority is a signed claim about the maintainer's sealing work — not a governance approval. The `pending[governance]` residuals remain pending.

---

## 10. What S8 does not establish

| Claim | Why S8 doesn't establish it |
|---|---|
| That the sealed artifacts are *correct* | The seal attests which joints are sealed; the artifacts' correctness is S0's green states and the verification instances' results |
| That the source is *trustworthy* | The seal attests the source's tree state; the source's authors' trustworthiness is the consumer's judgment |
| That the maintainer is *honest* | The signature attests who signed; the signer's honesty is the trust terminus |
| That the verification is *sufficient* | The seal records which verification instances ran; the sufficiency is a policy decision |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved verbatim in the attestation |
| That the `not_sealed` list is *complete* | It is bounded by S0–S7's enumeration; a joint no one enumerated is invisible |
| That the sealed state is *permanent* | It is per-release; a new release requires a new seal |
| That the consumer should *use* the artifact | The seal is a claim about the sealing work; the consumer's use decision is the consumer's |
| That the `pending[governance]` residuals will close | They remain `pending` until G1 exists |
| That the `pending[decision]` residuals will close | They remain `pending` until the design decision is made |
| That the `pending[external-system]` residuals will close | They remain `pending` until the external system exists |

---

## 11. Acceptance criteria

- **S8.1** — The sealed-state contract exists as an `.av` schema; the `sealed.state` contract validates against it.
- **S8.2** — The sealed-state attestation template renders the attestation with all required fields; the rendering is byte-identical on two runs.
- **S8.3** — The sealed-joints inventory (`.av/sealed-state/JOINTS.md`) lists every joint from S0–S7 with its four attributes (primitive, artifact, test, attestation).
- **S8.4** — The not-sealed inventory (`.av/sealed-state/NOT-SEALED.md`) lists every not-sealed joint with its reason (governance / external-system / decision / implementation / attempt).
- **S8.5** — The sealed-state attestation is signed (Sigstore keyless or GPG fallback) and logged (Rekor or self-hosted); the log entry ID is recorded.
- **S8.6** — The attestation references the S4 tree hash at the release commit; the release-seal script verifies the S4 attestation exists, is signed, and is logged.
- **S8.7** — The residual register's hash matches S7's register at the release commit.
- **S8.8** — The not-established list and the `NOT_EVALUATED` line are verbatim from `README.md`; the audit checks byte-identity.
- **S8.9** — The attestation chain terminates at the maintainer's key; the key fingerprint is in `pinned-deps.toml`; the terminus is documented.
- **S8.10** — The release tag is immutable; a re-tag is a new release with a new sealed-state attestation.
- **S8.11** — The release-seal CI job runs on every tag push; it fails if any acceptance criterion is not met.
- **S8.12** — The sealed-state residual register is published; every residual is declared.

---

## 12. Failure modes specific to S8

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **"Sealed means approved"** | A reader interprets the sealed state as a governance approval | The `not_sealed` list and the preserved `NOT_EVALUATED` line; the `pending[governance]` residuals |
| **Sealed-joint inventory incomplete** | A joint sealed in S1–S7 is missing from the inventory | The inventory is the union of S0–S7's outputs; S7's register is the cross-check |
| **Not-sealed list incomplete** | A not-sealed joint is missing from the list | The `pending[governance]` and `pending[external-system]` rows in S7's register are the cross-check |
| **Attestation unsigned or unlogged** | The sealed-state attestation exists but no signature or log entry | The release-seal script checks both; a seal without signature or log entry fails |
| **Subject tree hash mismatch** | The attestation's `subject.digest` doesn't match S4's attestation | The release-seal script checks |
| **Preserved declarations drift** | The `NOT_EVALUATED` line in the attestation differs from README | The audit checks byte-identity |
| **Chain terminus not documented** | The attestation's `attestation_chain_terminus` field is missing | The field is required; the audit checks |
| **Recursion not terminated** | "Who attests the sealed-state attestation?" with no answer | The terminus (maintainer's key) resolves it; the termination is documented |
| **Seal per-commit vs. per-release conflation** | The seal is claimed per-commit when it's per-release | The `subject.name` is the release tag; the `commit` field is separate |
| **Re-tag without new attestation** | The tag is moved; the old attestation is cited | The tag immutability; a re-tag is a new release |
| **Seal as authority** | The seal is cited as a governance approval | The `pending[governance]` residuals; the `NOT_EVALUATED` line |
| **Consumer misreads the seal** | The consumer treats "sealed" as "safe to use" | The `not_sealed` list and the doc's explicit statement: "the seal attests which joints are sealed; it does not attest that the artifacts are correct or authorized" |

---

## 13. Handoff to post-S8 — the governance agenda

S8 is the last sealing phase. After S8, the sealing plan is complete, and the work transitions to the governance agenda:

| Post-S8 item | What it requires | Source |
|---|---|---|
| **G1 governance owner** | A named owner, review procedure, and approval record | `pending[governance]` in S7's register |
| **The chain verdict** | A Phase 7 package supplied and evaluated under G1 | `pending[governance]` |
| **License legality** | A legal determination | `pending[governance]` |
| **The `pending[decision]` residuals** | Design decisions (composition rule, `holo`/`pholo`, per-language tensor algorithms) | `pending[decision]` |
| **The `pending[external-system]` residuals** | External systems (receipt soundness, consumer verifier, generation-level DDC, revocation) | `pending[external-system]` |
| **The `not_yet_in_scope` residuals** | Implementation work (the `SQD.lean` sorries, `pirtm-mcp` unblocking, polyglot adapters) | `not-yet-in-scope` |

**The sealed state is the end of the sealing plan, not the end of the work.** The sealing plan established the capacity to seal; the governance agenda is what to do with the capacity. The sealed-state attestation's `not_sealed` list and S7's `pending` rows are the governance agenda.

**The `NOT_EVALUATED` verdict remains.** It changes when a Phase 7 package is supplied and evaluated under G1. The sealed state does not supply G1, does not supply the package, and does not supply the authority. The verdict's preservation is the sealed state's most important claim.

---

## 14. One sentence

> *S8 is the sealed-state attestation — a release-level, signed, logged claim that the joints S0–S7 sealed are sealed with their primitives, artifacts, tests, and attestations, that the joints that are not sealed are named with their reasons (governance / external-system / decision / implementation / attempt), that the residual register is complete, and that the `NOT_EVALUATED` verdict is preserved verbatim — and it is the phase where the distinction between "sealed as capacity" and "the verdict" is most explicitly drawn, because the seal attests which joints are sealed, not that the artifacts are correct, the source is trustworthy, or the maintainer is authorized.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S8 establishes the sealed state as a capacity. It does not establish the verdict, the authority, the correctness, the trustworthiness, or the sufficiency. The verdict is preserved verbatim in the sealed-state attestation, in the residual register, and in this contract. The sealing plan is complete; the governance agenda is the `pending` rows; the verdict changes when a Phase 7 package is supplied and evaluated under G1, and no seal, however rigorous, supplies that authority.
