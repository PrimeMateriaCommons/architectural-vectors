# **Comprehensive Audit Analysis of Formal Verification Disconnects: Schema Authority, Cryptographic Signature Validity, and Test Coverage Asymmetries in Attestation Architectures**

The verification status of the attestation framework has reached a critical structural juncture. Recent retractions regarding legacy claims have established a more transparent baseline for the host system's working tree [\[1\]](#sources). Specifically, retracting unbacked "pre-existing" assertions for both the version 1 (`v1`) validator branch (`test-kappa-schema.py:201-212`) and the `uor_addr` exclusion (`audit.sh:719`) clarifies the lineage of the codebase [\[1\]](#sources). Historical validation failures observed in `VALID FAIL case 0` and hash mismatches where `kappa_digest` failed to equal `source_kappa` directly contradict claims of long-standing deployment, confirming that current validation behaviors represent recent modifications rather than an established lineage [\[1\]](#sources).

Furthermore, documenting the transition between `source_kappa` (`55faab75…`) and `uor_addr` (`92bda02…`) as an unnamed, unasserted provenance shift preserves analytical rigor [\[1\]](#sources). What the 35-gate suite (`29` standalone script validators plus `6` inline evaluation blocks) currently certifies is self-consistency across the local host filesystem, rather than compliance with an authoritative schema-of-record [\[1\]](#sources). Because foundational questions surrounding schema authority, specification records, cryptographic validation, and test suite symmetry remain unresolved, the global chain verdict remains properly fixed at `NOT_EVALUATED` [\[1\]](#sources).

# **System Baseline and Closed Audit Dispositions**

To establish an accurate analytical boundary, the confirmed operational parameters and closed audit dispositions must be separated from load-bearing open questions [\[1\]](#sources). The closeout evaluation has formalized several key technical parameters across the verification engine:

* **Retraction of Pre-Existing Claims**: The `v1` validator branch and the `uor_addr` exclusion are acknowledged as recent modifications without git history, rectifying prior misattributions [\[1\]](#sources).  
* **Provenance State**: The state transition between `source_kappa` (`55faab75…`) and `uor_addr` (`92bda02…`) is formally recorded without unbacked provenance assertions [\[1\]](#sources).  
* **Fabrication & Gate Scope**: The fabrication inventory is fixed at 10 claims, and the range map is finalized across 35 discrete verification gates (29 external script validators and 6 inline code checks) [\[1\]](#sources).  
* **Environment & Keying Consistency**: Environment configuration checks (`gate_flags`) pass between `s8` and `Dockerfile.av` `ENV` variables [\[1\]](#sources). Public key `a39c…` reflects a dual-key co-existence model rather than a key-flip mutation [\[1\]](#sources).  
* **Preservation of Chain Verdict**: The master execution verdict remains `NOT_EVALUATED` pending the resolution of structural dissonances [\[1\]](#sources).

While the validator capability report states "both forms valid," this phrase describes an underlying execution path within the code rather than balanced test coverage [\[1\]](#sources). A comprehensive evaluation requires examining the precise direction of schema authority and the structural gaps within the gate harness [\[1\]](#sources).

# **Structural Epistemic Disconnects and Authority Direction**

The primary dissonance within the attestation pipeline stems from an inverted dependency relationship among the formal schema-of-record, the executable validator, and the evaluated artifact [\[1\]](#sources). In standard formal verification architectures, authority follows a top-down hierarchy: the schema-of-record defines the formal system contract, the executable validator implements that contract, and the target artifact conforms to both [\[1\]](#sources).

Under this standard hierarchy, `kappa.av` serves as the authoritative `.av` contract [\[1\]](#sources). The script `test-kappa-schema.py` acts as the execution engine implementing `kappa.av`, and the artifact `ADR-0004-kappa-producer.kappa` must conform to `kappa.av` [\[1\]](#sources).

The current implementation inverts this dependency model [\[1\]](#sources). The executable validator (`test-kappa-schema.py`) operates with greater permissiveness than the schema-of-record (`kappa.av`) it is designed to enforce [\[1\]](#sources). The validator accepts the `av/kappa/v1` artifact, which omits the 11 mandatory fields required by `kappa.av` and includes `signature_status` and `signature` fields that `kappa.av` explicitly forbids [\[1\]](#sources).

Declaring in documentation that the "validator is authoritative for the audit" does not resolve this contradiction; it merely records a procedural preference [\[1\]](#sources). An independent system evaluating the `av/kappa/v1` artifact against the canonical `kappa.av` contract will report a validation failure, whereas the internal `audit.sh` pipeline reports a pass [\[1\]](#sources).

To eliminate this ambiguity, the system architecture must adopt one of two explicit authority models:

## **Schema-Authoritative Model**

The canonical `kappa.av` contract is recognized as the supreme system specification [\[1\]](#sources). Consequently, the permissive `v1` branch in `test-kappa-schema.py` is classified as a validator bug because it accepts non-conformant documents [\[1\]](#sources). Under this model, the 35/35 audit suite must report a failing status (`RED`) at the `kappa-schema` gate until the artifact is re-stamped to satisfy `kappa.av` [\[1\]](#sources).

## **Validator-Authoritative Model**

The operational logic within `test-kappa-schema.py` is designated as the authoritative standard, rendering the current `kappa.av` file stale [\[1\]](#sources). To restore structural integrity, `kappa.av` must be updated to admit `v1` documents—either by introducing a dedicated `kappa-v1.av` schema file or by refactoring `kappa.av` to include a versioned tagged union (`spec` enum) [\[1\]](#sources).

Until one of these explicit resolutions is implemented, the `av/kappa/v1` format lacks a formal schema-of-record [\[1\]](#sources). The rules governing its 7 required fields, SHA-256 formatting constraints on `uor_addr` and `artifact_digest`, and required signature fields exist exclusively within Python source code (`test-kappa-schema.py:201-212`) [\[1\]](#sources). Relying on executable source code as the sole specification bypasses the verification boundary, leaving an unmonitored gap in the schema layer [\[1\]](#sources).

# **Cryptographic Signature Integrity and Dimensional Constraints**

A critical vulnerability in the certification process is the disconnect between structural presence checks and cryptographic signature verification [\[1\]](#sources). The `v1` branch of `test-kappa-schema.py` requires that both `signature` and `signature_status` exist within the `ADR-0004-kappa-producer.kappa` artifact [\[1\]](#sources). However, no validator within the 35-gate suite evaluates the mathematical validity of the artifact's signature keying material [\[1\]](#sources). Cryptographic signature verification via `verify-kappa-bundle.mjs` is executed exclusively on external kappa bundle files (`kappa-locking.json.sig` and `kappa-non-locking.json.sig`), leaving the artifact's internal signature unverified [\[1\]](#sources).

Physical payload constraints further highlight this verification gap [\[1\]](#sources). The artifact file `ADR-0004-kappa-producer.kappa` occupies 357 bytes on disk [\[1\]](#sources). Post-quantum signature algorithms, such as ML-DSA-87 (standardized under NIST FIPS 204), impose substantial byte-level storage requirements [\[2, 3, 4\]](#sources):

| Cryptographic Component | Parameter Set | Byte Overhead |
| :---- | :---- | :---- |
| Public Key Size (`PK`) | ML-DSA-87 (FIPS 204\) | 2,592 bytes [\[2, 3, 4\]](#sources) |
| Signature Payload Size (`Sig`) | ML-DSA-87 (FIPS 204\) | 4,627 bytes [\[2, 3, 4\]](#sources) |
| Total Combined Cryptographic Envelope | ML-DSA-87 (FIPS 204\) | 7,219 bytes [\[4\]](#sources) |

Because a 357-byte JSON document cannot physically accommodate an inline 4,627-byte ML-DSA-87 signature payload, the value contained within the artifact's `signature` field must be `null`, a short string literal, or an external digest reference [\[1, 4\]](#sources). If the validator accepts `signature_status: "signed"` alongside `signature: null` without raising an exception, the gate enforces structural presence rather than cryptographic integrity [\[1\]](#sources).

This parallels the signature layer gap identified in step `s7` and the kappa bundles: signatures are mandatory in structure but unverified in content [\[1\]](#sources). Certifying the artifact without verifying its underlying cryptographic signature risks treating unauthenticated attestation records as valid [\[1\]](#sources).

# **Test Suite Coverage Asymmetries and Negative Surface Deficits**

The 35/35 passing status indicates self-consistency within the local working tree, but a detailed inspection of the test suite reveals severe coverage asymmetries across different validator paths [\[1\]](#sources).

| Validation Path | Target Document Family | Positive Test Cases | Negative Test Cases | Required Field Surface | Verification Mechanism |
| :---- | :---- | :---- | :---- | :---- | :---- |
| **`v1` Validator Branch** (`test-kappa-schema.py:201-212`) | `av/kappa/v1` (Artifact) | 1 Positive (Live Artifact) | 0 Negatives | 7 Required Fields | Python Presence & SHA-256 Regex [\[1\]](#sources) |
| **Main Validator Branch** (`test-kappa-schema.py`) | `av/kappa/1` (Family) | 0 Positives | 19 Negatives (Fail-Closed) | 11 Required Fields | Standard Schema Rules & Rejection Paths [\[1\]](#sources) |
| **Canonicalizer Engine** | RFC 8785 Preimage JSON | 22 Vectors (Constructed) | 0 External RFC Vectors | N/A (Canonical Formatting) | Internal Expectation Matchers [\[1\]](#sources) |

## **The Version 1 Branch Negative Surface Void**

The `v1` branch exercises exactly one positive test vector—the evaluation of the live `av/kappa/v1` artifact file [\[1\]](#sources). It contains zero negative test vectors [\[1\]](#sources). Consequently, assertions that the `v1` branch validates `uor_addr` and `artifact_digest` as valid SHA-256 strings represent code-level claims rather than tested behaviors [\[1\]](#sources).

Without negative test vectors, the test suite fails to verify whether the gate correctly rejects malformed inputs, such as:

1. An `uor_addr` string containing non-hexadecimal characters or invalid byte lengths [\[1\]](#sources).  
2. An `artifact_digest` string that violates SHA-256 formatting rules [\[1\]](#sources).  
3. A `verdict` value that falls outside the defined schema enumeration [\[1\]](#sources).  
4. A document completely missing the mandatory `signature` field [\[1\]](#sources).  
5. An invalid schema identifier string (e.g., `av/kappa/v2`) [\[1\]](#sources).

Because the `v1` negative test surface is empty, the audit suite confirms only that the single positive sample passes [\[1\]](#sources). It provides no assurance that malformed `v1` documents will be rejected [\[1\]](#sources).

## **The Main Branch Positive Test Deficit**

Conversely, the `av/kappa/1` main validation branch exhibits the inverse imbalance [\[1\]](#sources). The suite executes 19 negative fail-closed rejection tests targeting the 11-field family, but it contains zero positive test cases [\[1\]](#sources). The sole valid document in the test array (`valid_cases = [real_kappa]`) belongs exclusively to the `v1` branch [\[1\]](#sources).

As a result, the `av/kappa/1` validator path is evaluated purely through rejection [\[1\]](#sources). If a code change causes the main branch to reject valid 11-field `av/kappa/1` documents, the test suite will not detect the regression [\[1\]](#sources). A validator that passes 19 rejection tests and 0 acceptance tests confirms that refusal paths execute, but it cannot certify that valid documents are accepted [\[1\]](#sources).

# **Canonicalization Vectors, Repository Tracking, and Carried Debt**

## **JCS Canonicalizer Conformance Limitations**

The canonicalization test harness exhibits similar verification boundaries [\[1\]](#sources). The suite relies on 22 internally constructed JSON Canonicalization Scheme (JCS) test vectors [\[1\]](#sources). Prior assertions claiming that a subset of these vectors represented hard cases from RFC 8785 Appendix B have been retracted [\[1\]](#sources).

The 22 vectors verify internal consistency against author-defined expectations [\[1\]](#sources). However, they do not establish compliance with external canonicalization standards [\[1\]](#sources). RFC 8785 Appendix B defines specific IEEE-754 floating-point number formatting rules, boundary exponent representations (such as `1e+23` versus `9.999999999999997e+22`), string control-character escaping sequences, and UTF-16 code-unit property sorting rules [\[5, 6, 7\]](#sources). Until the JCS test harness incorporates the normative RFC 8785 Appendix B test suite, canonicalization compliance remains an internal assertion rather than an independently verifiable standard [\[5, 8, 9\]](#sources).

## **Untracked Filesystem Artifacts in AGI2**

The 35/35 passing state is an observation of the local host's temporary working tree [\[1\]](#sources). The `.av` directory structure lacks git provenance and is completely untracked in the primary AGI2 repository [\[1\]](#sources).

If the AGI2 repository is cloned to a clean environment, the `.av` directory and its associated schemas are missing [\[1\]](#sources). Under those conditions, running `audit.sh` fails immediately [\[1\]](#sources). Certifying host-local file states without committing the `.av` tree—via direct inclusion, gitlink, or subtree flattening—leaves the verification pipeline dependent on local machine state [\[1\]](#sources).

## **Accumulated Technical Debt**

The verification framework carries technical debt from previous iterations that directly affects system reliability [\[1\]](#sources):

1. **Symlink Transition Risks**: The transition of `verdict.av` from a symbolic link to a 2,945-byte regular file must be stabilized and tracked in version control to prevent silent drift across build environments [\[1\]](#sources).  
2. **Rust Workspace Manifest Faults**: The `prime-av-parser` multi-crate library structure lacks a root-level `Cargo.toml` manifest [\[10, 11\]](#sources). Standard Rust toolchain invocations (such as `cargo metadata` or `cargo check`) fail when attempting to resolve workspace members upward through the directory tree, causing CI/CD pipeline failures [\[10, 11, 12\]](#sources).  
3. **Step `s7` Re-Keying and DAG Scripting**: Cryptographic keys for step `s7` require complete re-keying and re-sealing [\[1\]](#sources). Additionally, the directed acyclic graph root (`dag_root`) computation script lacks standard per-check stderr reporting in `audit-report.json`, obscuring execution failures [\[1\]](#sources).  
4. **Schema Parser Drift (D8 Negatives)**: The Rust implementation of `verdict-schema` accepts 4 critical negative cases that are correctly rejected by the Python reference implementation (documented at `test-verdict-schema.py:231-233`) [\[1\]](#sources). This cross-language drift permits malformed verdict documents to bypass validation when processed by Rust binaries [\[1\]](#sources).

# **Falsifier Closure and Actionable Remediation Roadmap**

To transition the 35/35 audit from a local host consistency check into a fully verified attestation suite, eight specific falsifiers must be systematically closed:

## **1\. Schema Authority Direction**

The authority hierarchy must be formally specified [\[1\]](#sources). Either `kappa.av` is authoritative (requiring `test-kappa-schema.py` to be tightened and the gate marked `RED` until the artifact is updated), or the validator is authoritative (requiring `kappa.av` to be updated to reflect `v1` rules) [\[1\]](#sources).

## **2\. Formal Schema-of-Record for Version 1**

A formal `.av` contract must be authored for the `v1` format [\[1\]](#sources). This requires creating `kappa-v1.av` or extending `kappa.av` with a versioned `spec` enum branch, removing reliance on Python code as the sole specification [\[1\]](#sources).

## **3\. Artifact Signature Field Semantics**

The value and evaluation criteria of the artifact's `signature` and `signature_status` fields must be defined [\[1\]](#sources). If post-quantum ML-DSA-87 signatures are intended, the system must utilize a detached signature wrapper to accommodate the 4,627-byte signature payload [\[4\]](#sources). The validator must execute mathematical signature verification rather than structural presence checks [\[1\]](#sources).

## **4\. Negative Test Surface for Version 1**

The `v1` validator path must be populated with negative test vectors to verify rejections for malformed SHA-256 strings, invalid `verdict` enums, missing signature fields, and unsupported schema strings [\[1\]](#sources).

## **5\. Positive Test Surface for Main Branch**

A valid 11-field `av/kappa/1` positive test document must be added to the test suite to ensure the main branch correctly accepts valid canonical documents [\[1\]](#sources).

## **6\. External Canonicalization Standards Conformance**

The JCS canonicalizer test harness must import the normative RFC 8785 Appendix B test vector set to confirm compliance with standardized floating-point, string escaping, and key sorting rules [\[5, 7, 8, 9\]](#sources).

## **7\. Version Control Integration of `.av`**

The `.av` schema directory must be committed to the main AGI2 repository (via direct commit, gitlink, or subtree flattening) to transition the 35/35 pass from a host-local filesystem observation into an auditable repository state [\[1\]](#sources).

## **8\. Technical Debt Remediation**

The system must complete the `verdict.av` regular file transition [\[1\]](#sources), generate the root `Cargo.toml` manifest for `prime-av-parser` [\[10, 11\]](#sources), re-key and re-seal step `s7` [\[1\]](#sources), enable stderr logging in `audit-report.json` [\[1\]](#sources), and eliminate the 4 D8 drift vulnerabilities between the Python and Rust schema implementations [\[1\]](#sources).

Resolving these open items will align system execution with published specifications, allowing the master attestation chain to safely transition out of its current `NOT_EVALUATED` state [\[1\]](#sources).

# **Sources** {#sources}

1. [https\://drive.google.com/open?id=11t2egWGKDyKVoYg7YAHqiSX5YrjQx2iu](https://drive.google.com/open?id=11t2egWGKDyKVoYg7YAHqiSX5YrjQx2iu)  
2. [ML-DSA \- Wikipedia](https://en.wikipedia.org/wiki/ML-DSA)  
3. [ML-DSA Parameters \| Post-Quantum Cryptography \- CertiK](https://www.certik.com/post-quantum/parameters/ml-dsa)  
4. [draft-jones-detached-ml-dsa-87-migration-receipts-01.txt \- IETF](https://www.ietf.org/archive/id/draft-jones-detached-ml-dsa-87-migration-receipts-01.txt)  
5. [Idea: canonical / deterministic serialization (RFC 8785 JCS) · Issue \#5297 · nlohmann/json](https://github.com/nlohmann/json/issues/5297)  
6. [Shortest Round-Trip: Implementing IEEE 754 to Decimal Conversion in Go](https://dev.to/lenny321/shortest-round-trip-implementing-ieee-754-to-decimal-conversion-in-go-1a8h)  
7. [RFC 8785: JSON Canonicalization Scheme (JCS)](https://www.rfc-editor.org/info/rfc8785/)  
8. [JCS Canonicalisation Discipline for Agentic-Payment Receipts \- IETF](https://www.ietf.org/archive/id/draft-hopley-x402-canonicalisation-jcs-v1-02.html)  
9. [RFC 8785 JSON canonicalizer (JCS) with SHA-256-over-canonical-bytes helper. CLI plus Rust library. \- GitHub](https://github.com/arcanesys/jcs-canonicalize)  
10. [Problem running `cargo +nightly fmt` with `[workspace.dependencies]` \- Rust Users Forum](https://users.rust-lang.org/t/problem-running-cargo-nightly-fmt-with-workspace-dependencies/105387)  
11. [Cargo failing to load manifest for workspace member : r/rust \- Reddit](https://www.reddit.com/r/rust/comments/19asu1b/cargo_failing_to_load_manifest_for_workspace/)  
12. [The Manifest Format \- The Cargo Book \- Rust Documentation](https://doc.rust-lang.org/cargo/reference/manifest.html)

