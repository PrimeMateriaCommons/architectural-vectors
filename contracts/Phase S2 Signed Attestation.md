<!-- s5-tensor: lambda=0.0642 irreducible=true transmission=local -->
# Phase S2 — Signed Attestation Chain

**Status:** Contract. The S2 contract renders to the attestation schema, the signing workflow, the transparency-log submission job, the verification job, and the docs. It is not the rendering; it is the specification the rendering satisfies.
**Date:** 2026-12-11
**Depends on:** S1 (the typewriter emits unsigned receipts; S2 signs them).
**Current-chain verdict:** `NOT_EVALUATED` (unchanged).

---

## 1. What S2 is

S1 established the typewriter and the rendering receipt: `{contract_hash, template_hash, output_hash, timestamp, typewriter_version}`, unsigned. S2 turns those receipts into **signed, transparency-logged, verifiable attestations** and adds the second attestation layer the pipeline needs.

The architectural point of S2 is the **two-layer distinction**:

| Layer | What it attests | Produced by | Consumer checks |
|---|---|---|---|
| **Rendering attestation** | "This file was rendered from this contract with this template at this version" | The typewriter | Did the rendering occur as claimed? |
| **Build attestation** | "This artifact was built from these source files with these tools, and the verification instances returned these results" | The pipeline | Did the build occur as claimed, and were the inputs verified? |

Conflating them is the naming-pattern failure at the attestation layer: a single attestation that claims both says more than either establishes. A `.av` file that is *rendered* (from its contract) and *built* (from its library) needs **two attestations**, not one. A `.av` file that is only rendered needs one. The `subject.name` distinguishes them; the `predicateType` distinguishes them.

S2 is the phase where the typewriter's receipts become the first attestation layer, and the pipeline's build becomes the second.

---

## 2. The two attestation layers, precisely

### Rendering attestation

```json
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [{"name": "<output path>", "digest": {"sha256": "<output hash>"}}],
  "predicateType": "https://av/typewriter-render/v1",
  "predicate": {
    "contract": "<contract hash>",
    "template": "<template hash>",
    "typewriter_version": "<version>",
    "rendered_at": "<timestamp>"
  }
}
```

### Build attestation

```json
{
  "_type": "https://in-toto.io/Statement/v1",
  "subject": [{"name": "<artifact>", "digest": {"sha256": "<artifact hash>"}}],
  "predicateType": "https://slsa.dev/provenance/v1",
  "predicate": {
    "buildDefinition": {
      "buildType": "https://av/build/v1",
      "externalParameters": {"source": "<commit sha>", "lockfile": "<lock hash>"},
      "internalParameters": {"toolchain_pins": {...}},
      "resolvedDependencies": [
        {"uri": "<source path>", "digest": {"sha256": "<source hash>"}}
      ]
    },
    "runDetails": {
      "builder": {"id": "<workflow + run id>"},
      "metadata": {"invocationId": "<run id>", "startedOn": "<timestamp>", "finishedOn": "<timestamp>"},
      "verification_instances": {
        "lean4": "<cone or N/A>",
        "sqd": "<harness results or N/A>",
        "kuramoto": "<contraction result or N/A>"
      }
    }
  }
}
```

The build attestation's `verification_instances` field is where S2 connects to the cone-family. **A build attestation without the verification instances is incomplete** — it says "the build occurred" but not "what was verified." The instances are per-backend; a build that verified only Rust/Kani records `lean4: N/A`, a build that verified only Lean records `sqd: N/A`. An empty verification record is a finding, not a pass.

---

## 3. The attestation contract (S2a)

The attestation is itself **rendered by the typewriter**, from a contract:

```toml
[typewriter.spec]
schema = "av/typewriter/v1"
kind = "attestation.rendering"
acceptance = [
  "the attestation validates against in-toto Statement v1",
  "subject.digest matches the rendered file's hash",
  "predicate.contract matches the rendering receipt",
]

[typewriter.inputs]
rendering_receipt = ".av/build/receipts/*.json"

[typewriter.outputs.attestation]
path = ".av/build/attestations/<output_hash>.json"
template = "scripts/attestation.rendering.json.tmpl"
```

The build attestation has a parallel contract, `kind = "attestation.build"`, reading the pipeline's build outputs.

**The typewriter renders the attestations** — same discipline, same determinism, same content-addressing. The attestation is not a hand-written file; it is a rendered artifact of the typewriter, from a contract, checked against the same acceptance framework.

---

## 4. Signing (S2b)

Every attestation is signed. The signature binds the attestation to an identity.

| Mode | Default | Fallback | When the fallback applies |
|---|---|---|---|
| **Sigstore keyless** (cosign + Fulcio OIDC) | Yes, for GitHub-hosted runs | — | When the environment provides OIDC and Sigstore |
| **GPG signing** | — | Yes, for self-hosted or air-gapped | When keyless is unavailable; the key is declared and its rotation is a pin change |
| **Hardware token** (YubiKey) | — | Optional, for high-assurance signing | When the maintainer's signing key is hardware-backed |

The default for a GitHub-hosted repo is keyless — it's what Sigstore was designed for, and it eliminates the key-management burden. The fallback is GPG, with the key declared in `pinned-deps.toml` and its rotation recorded as a dependency change (the same pin discipline as `leanprover/lean4:v4.32.2`).

**The signing key is a pin.** A key change is a dependency change. The key fingerprint is in `pinned-deps.toml`; a change requires the same lockfile diff a toolchain change does.

**What signing establishes:** *who* attested the claim. It does not establish *that the claim is true*. A signed attestation from a compromised signer is a false claim with a valid signature; signature validity and claim truth are different properties.

---

## 5. Transparency log (S2c)

Every signed attestation is submitted to a transparency log. The log entry ID is recorded alongside the attestation.

| Mode | Default | Fallback |
|---|---|---|
| **Sigstore Rekor** (public log) | Yes, for open-source repos | — |
| **Self-hosted Trillian / Rekor** | — | Yes, for private or air-gapped |
| **Local append-only log** | — | Only as a fallback when neither public nor self-hosted is available, with the log itself content-addressed and its head signed |

The transparency log establishes **non-equivocation**: the signer cannot sign one attestation for one consumer and a different one for another without the log showing both. Without the log, signing is a private statement; with the log, it is a public one.

**The verifier must check the inclusion proof.** A signature without a verified log inclusion is a signature with no non-equivocation guarantee. The verification step (S2d) checks both: signature valid + log inclusion proof valid.

**Log availability is a residual.** If Rekor is down, the attestation can be signed but not logged. The pipeline's fail-closed behavior: *an attestation that is signed but not logged is `pending-log`, not `complete`.* The verification fails on `pending-log`, because the non-equivocation property is not established until the log inclusion is verified. This is the fail-closed discipline applied to the transparency layer.

---

## 6. Verification (S2d)

A consumer receives `(artifact, attestation, signature, log entry)`. The verification:

| Check | What it establishes |
|---|---|
| `subject.digest` matches the artifact's hash | The attestation is about *this* artifact, not a different one |
| Signature validates against the declared key | The attestation was signed by the declared signer |
| Log entry exists and inclusion proof validates | The attestation was logged before the consumer saw it |
| `predicate.buildDefinition` matches the declared source + lockfile | The build inputs are what the consumer expects |
| `predicate.runDetails.verification_instances` is non-empty and matches the expected instances | The build ran the verification the consumer expects |
| The attestation validates against in-toto Statement v1 | The format is what the consumer's tooling can parse |

**The verification is the second audit.** The first audit is the renderer (does the typewriter produce the file the contract specifies?); the second is the consumer (does the attestation establish what it claims?). The two-audit split from the chain's earlier turns applies here: the renderer's attestation and the consumer's verification are different claims, and both are checked.

**What a passing verification establishes:** the artifact was built from these inputs, by this builder, with these verification results, at this time, and the claim was made publicly (non-equivocation). What it does not establish: that the artifact is *correct*, that the source is *trustworthy*, that the verification results are *sufficient* for the consumer's use.

---

## 7. The attestation-of-attestation (S2e)

The recursive check. The typewriter's own files are rendered from `typewriter.av` (S1e). That rendering produces a receipt; S2 signs it into a rendering attestation. The attestation itself has a receipt (it was rendered from an attestation contract). **Does the attestation of the attestation chain end?**

The chain ends where the bootstrap ends. The typewriter's own rendering is attested by a receipt that is signed by the maintainer, not by the typewriter — because the typewriter cannot attest itself. The chain is:

```
typewriter's files  ← rendered by  ← typewriter (hand-written)
                                          ↑
                                    attested by
                                          ↑
                                   maintainer's signing key
                                          ↑
                                    declared in pinned-deps.toml
                                          ↑
                                      trusted by
                                          ↑
                                     the consumer
```

The chain's terminus is the maintainer's key. That's the trust root. S2e establishes that the chain is finite (not infinitely regressing) and names the terminus.

**Acceptance criterion:** the maintainer's key is declared in `pinned-deps.toml`; the attestation-of-attestation chain is documented; the consumer can trace any artifact's provenance to the terminus.

---

## 8. Cone-instance classification

S2 exercises the following instances from S0's taxonomy:

| Instance | What S2 checks | Where |
|---|---|---|
| **`attestation`** | The attestation exists, is signed, is logged, validates against in-toto v1 | S2a, S2b, S2c, S2d |
| **`canonical`** | The attestation's `predicate` body canonicalizes deterministically (RFC 8785 bound applies) | S2a |
| **`lean4` / `sqd` / `kuramoto`** | The `verification_instances` field records the results of these instances | S2d's check that the field is non-empty |
| **`cursor`** | The attestation contract is a cursor output (the typewriter positions which attestation goes where) | S2a |

The `mixed` instance applies when an attestation covers multiple verification instances in its `verification_instances` field. The `none` instance is never applicable to an attestation — every attestation checks at least `attestation` and `canonical`.

---

## 9. The residual register

| Residual | What it is | Status |
|---|---|---|
| **Signer identity** | The signature establishes the signer; the signer's honesty is a separate claim | Declared — the signer is trusted by the consumer, not by the chain |
| **Key compromise** | A compromised key produces valid signatures on false attestations | Declared — key rotation is a pin change; hardware tokens mitigate |
| **Log availability** | Rekor or self-hosted log down → attestation `pending-log`, verification fails | Declared — fail-closed on availability |
| **Log consistency** | The log itself can be compromised if the operator is adversarial | Declared — Rekor's gossip protocol is the mitigation; a private log requires the consumer's trust |
| **in-toto v1 conformance** | The attestation format is in-toto Statement v1; a format version change is a migration | Declared — format version in the schema |
| **Receipt-to-attestation faithfulness** | The mapping from the typewriter's receipt to the in-toto attestation is a template; its faithfulness is a residual | Not established — needs field-coverage check (same class as `lean_expected`) |
| **Verification-instance completeness** | The `verification_instances` field records what was verified; an empty field is a finding, not a pass | Established by check (S2d) |
| **Attestation-of-attestation chain termination** | The chain ends at the maintainer's key; the key's trust is the consumer's, not the chain's | Documented (S2e) |
| **Cross-version attestation compatibility** | A consumer reading an in-toto v1 attestation today must read a v2 attestation tomorrow | Not established — the migration policy is S3's or S7's work |
| **Sigstore dependency** | Sigstore keyless depends on Fulcio + Rekor availability; GPG depends on key distribution | Declared — the fallback is named |

The residual register is the honest boundary. Everything above it is S3–S8's work or the consumer's responsibility.

---

## 10. What S2 does not establish

| Claim | Why S2 doesn't establish it |
|---|---|
| That the artifact is correct | The attestation records *what was verified*; whether the verification was sufficient is the consumer's judgment |
| That the source is trustworthy | The attestation records the source commit; whether the source's authors are trustworthy is not established |
| That the signer is honest | The signature establishes who signed; the signer's honesty is the trust root |
| That the log operator is honest | Rekor's gossip protocol mitigates but doesn't eliminate log-operator adversariality |
| That the verification instances are sufficient | The field records what was verified; the *sufficiency* is a policy decision |
| That the chain verdict advances | It doesn't — `NOT_EVALUATED` is preserved |

---

## 11. Acceptance criteria

- **S2.1** — The attestation contract format exists as an `.av` schema; the rendering attestation and build attestation contracts validate against it.
- **S2.2** — The typewriter renders both attestation types; the renderings are byte-identical on two runs; the receipts are content-addressed.
- **S2.3** — Every rendering attestation is signed (Sigstore keyless by default, GPG as fallback) and logged (Rekor by default, self-hosted as fallback); the log inclusion proof is recorded.
- **S2.4** — The signature validates against the declared key; the key fingerprint is in `pinned-deps.toml`; a key rotation is recorded as a dependency change.
- **S2.5** — The verification job (S2d) checks: subject digest match, signature validity, log inclusion, build inputs, verification instances, in-toto v1 conformance.
- **S2.6** — The attestation-of-attestation chain terminates at the maintainer's key; the chain is documented; the consumer can trace any artifact to the terminus.
- **S2.7** — The residual register is published; every residual is declared; no residual is hidden.
- **S2.8** — A `pending-log` attestation fails verification (fail-closed test).

---

## 12. Failure modes specific to S2

| Failure | What it looks like | Countermeasure |
|---|---|---|
| **Attestation for the wrong artifact** | `subject.digest` doesn't match the artifact | S2d's first check |
| **Unsigned attestation** | Signature missing or invalid | S2d's second check |
| **Unlogged attestation treated as complete** | Log entry missing but verification passes | S2d's third check; `pending-log` fails closed |
| **Empty `verification_instances`** | Build attestation claims success but records no verification | S2d's fifth check |
| **Two-layer conflation** | One attestation claims both rendering and building | The `predicateType` distinguishes them; a conflated attestation fails the type check |
| **Key not pinned** | Signature validates against a key not in `pinned-deps.toml` | The pin check is part of verification |
| **Receipt-to-attestation field drop** | The attestation omits a receipt field | Field-coverage check (the same class as S1's field-coverage) |
| **Recursive chain not terminating** | "Who attests the attestation of the attestation?" with no answer | S2e's terminus documentation |
| **Log inconsistency** | Two different attestations for the same artifact, both logged | Rekor's gossip protocol detects; the consumer checks gossip |

---

## 13. Handoff to S3

S2's outputs feed S3 (reproducible builds):

| S2 output | S3 use |
|---|---|
| Build attestations | S3 rebuilds from the attested inputs and compares hashes |
| The `pinned-deps.toml` pins | S3's reproducibility check uses the same pins |
| The verification instances field | S3's reproducibility claims scope to the verified instances |
| The typewriter's determinism | S3's reproducibility extends to the rendered files |

The transition: S2 establishes *who* built *what* from *which inputs*; S3 establishes *whether the build is deterministic* given those inputs. The two are separate checks; both are needed for the chain to claim "this artifact is what it says it is."

---

## 14. One sentence

> *S2 turns the typewriter's unsigned receipts into signed, transparency-logged attestations — two layers (rendering attestation from the typewriter, build attestation from the pipeline, distinguished by `predicateType` and never conflated) — with Sigstore keyless as the default signing mode and GPG as the declared fallback, Rekor as the default transparency log and self-hosted Trillian as the fallback, fail-closed on `pending-log`, the attestation-of-attestation chain terminating at the maintainer's key (which is itself a pin), and the `verification_instances` field recording which cone-instances (lean4 / sqd / kuramoto) were run — so that a consumer can verify who built what from which inputs with which verification results, and the residual register names what S2 does not establish: signer honesty, key compromise, log operator honesty, receipt-faithfulness, and the chain verdict's `NOT_EVALUATED`.*

---

## Preserved line

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

S2 establishes signed, logged, verifiable attestations. It does not establish that the attested claims are correct, that the signer is honest, that the log operator is trustworthy, or that the verification instances are sufficient for any particular consumer's use. Those are residuals, declared. The chain verdict is unchanged because an attestation is a cryptographic fact about a build, not a governance verdict about whether the artifact should be used — the verdict changes when a Phase 7 package is supplied and evaluated under an authority, and no attestation, however signed, supplies that authority.


## Allowed Signing Modes (Amended)
- **ML-DSA-87 (default, local-first/sovereign):** NIST FIPS 204, `id-ml-dsa-87`, OID `2.16.840.1.101.3.4.3.19`.
  - **Key format & custody:** DER SubjectPublicKeyInfo / PEM (`keys/ml-dsa-87-public.pem`); private key held outside repo tree (production: OS Keychain, TPM 2.0, or password-encrypted at rest).
  - **Verification procedure:** Offline `openssl pkeyutl -verify -pubin -inkey keys/ml-dsa-87-public.pem -in <statement.json> -sigfile <statement.sig>` (requires OpenSSL 3.5+ or `oqs-provider`; `av verify-attestation` via Rust `ml-dsa` crate planned for OS-independent verification).
- **Sigstore keyless (Mode 1: Legacy/Federated Opt-In):** Fulcio/Rekor OIDC, used only when bridging to legacy CI/CD.
- **GPG (fallback):** Local keyring fallback.
