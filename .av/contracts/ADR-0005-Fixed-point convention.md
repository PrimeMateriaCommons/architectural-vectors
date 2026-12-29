
**Fixed-point convention (ADR-0005):**
- `canonical_prebind_hash(av_data)`: zero `av_data["anchor_kappa"] = ""`, then canonical JSON (sorted keys, compact separators), SHA-256.
- `source_hash`: excluded from the `.av` hash; `anchor_kappa`: excluded from the `.md` hash — the field being computed is not an input to its own computation.
- Self-verification: `stamp(stamp(x)) == stamp(x)`.

**Forward bind** `.av → .md`: `source_hash` matches across `.md`, `.av`, `manifest.json`.
**Reverse bind** `.md → .av`: `anchor_kappa` — the fixed-point stamp.
If either is empty, the binding is one-directional and the residual says so.

### 4.1 Addressing terminology (normative)

| Concept | Term | Definition | Status |
|---|---|---|---|
| Source content hash | `source_hash` | SHA-256 of the source of record | Forward bind |
| Anchor self-address | `anchor_kappa` | Fixed-point stamp (ADR-0005) | Reverse bind |
| Registry content address | `uor-addr` κ-label (`sha256:<64hex>`) | Content address used by `kappa-registry` / `uor-addr` | **Distinct from `anchor_kappa` unless an ADR equates them** |
| Proof hash | `holo_hash` | SLSA proof hash; zero sentinel `000…0` when no `.holo` proof exists (ADR-0069) | Distinct from anchor address |
| Lockfile | `av.lock` | Pins `.av` inputs | Distinct from `manifest.json` |
| Manifest | `manifest.json` | Pins toolchain / env / artifacts for the Copy Machine | Distinct from `av.lock` |

**Open question (blocking a final reconciliation):** is `anchor_kappa` the same value as the `uor-addr` κ-label, or are they distinct fields? The Master does not assume equality. Until an ADR says otherwise, they are distinct.

---

## 5. The record and the receipt

| Artifact | Role | Property |
|---|---|---|
| `manifest.json` | toolchain pins, env, artifacts, hashes | the record of what was built and with what |
| `av.lock` | `.av` input pins | the record of which anchors were consumed |
| `record.sh` | receipt writer | temp → fsync → rename; byte-idempotent |
| `audit.sh` | gate — `--check-toolchain`, `--check-manifest`, `--require` | exit 0 = green; `--self-test` = negative controls |
| `audit-report.json` | per-check result | `overall: pass` and the per-check list |
| `test-harness.py` | human-readable report | tests + bench gates |
| evidence crate | self-contained kernel-compiled artifact | carries anchor + binding + compilation record |

---

## 6. Gates

| Gate | Check | Green means |
|---|---|---|
| `make all` | pinned shell + audit + test scripts | pipeline entry, exit 0 |
| `audit.sh` | toolchain / manifest / required files | exit 0, per-check list |
| `audit.sh --self-test` | negative controls | a deliberately broken input is refused |
| `make test` | test suite | pass count |
| `make bench` | ms thresholds | each stage under its gate |
| `determinism.yml` | amd64 vs arm64 `manifest.json` `diff -u` | identical bytes → determinism claim |
| `gate-decide` | ACCEPT / HALT (ADR-0064) | `0 = ACCEPT`, `1 = HALT`, `2 = usage error`; codes `3/4` reserved (schema mismatch / missing file), not implemented |

---

## 7. Determinism — the claim and its evidence

- **Claim:** same source + same pins → same bytes across architectures.
- **Evidence:** the `diff -u` of the amd64 and arm64 `manifest.json` in `determinism.yml`.
- **Not evidence:** a same-host rebuild (that is reproducibility, not cross-arch determinism).
- **Bench gates** are per-machine baselines — CI runners need their own baselines or a relative threshold.

---

## 8. Production-grade layers (the former `RUST_AV_PRODUCTION_GRADE_PLAN.md`)

**Scope:** `rust-av/rust-main` → `.av`-native polyglot compiler, folded into the Master.
**Commit:** `edb1ca829` contains the 30 tests, the four `.av` crates, the scripts, and the four closed documentation dispositions.
**Local status:** all three Rust phases implemented and verified locally (exit 0); **CI evidence pending; cross-arch not established.**

### Layer 1 — Enforcement (cheapest, first)

The CI workflow exists but has not run on GitHub Actions. macOS and Windows paths are unverified; path separators and shell quoting in `build-av.sh` are named risks.

| Item | Criterion | Owner | Status |
|---|---|---|---|
| CI matrix first run | Ubuntu + macOS + Windows pass; artifacts verified per platform | rust-av tooling owner (CI/ops) | Pending |
| `HOLO_HASH_FILE` in CI | Attestation check exercised (not deferred) on platforms with `.holo` proof files | gate-decide owner | Pending |
| Workflow path hardcoding | Absolute `/run/media/...` paths replaced with repo-relative or env-var-driven paths | rust-av tooling owner | Pending |
| **Cross-arch determinism gap** | The CI matrix is Ubuntu + macOS + Windows; it does **not** satisfy the amd64-vs-arm64 `manifest.json` `diff -u` claim. Cross-arch remains **P1-8**. | rust-av tooling owner / Copy Machine owner | **Open** |

### Layer 2 — Format (schema oracle)

`.av` conformance is currently tested only by `prime_av_parser::parse` round-trip (parser validates what the parser wrote). A separate schema oracle catches parser bugs that accept schema-invalid files.

| Item | Criterion | Owner | Status |
|---|---|---|---|
| `.av` JSON-schema validator | Rejects schema-invalid `.av` files independent of `prime_av_parser::parse` | Tooling | Pending |
| Corpus negative tests | Negative corpus files validated against schema | Tooling | Pending |
| Schema ↔ parser alignment | Schema constraints match parser behavior (hand-verified) | Tooling | Pending |

### Layer 3 — Content (tensor-correspondence, T2)

The `.av` carries `TensorValue::String(payload_path)` — a reference to `payload.bin`, not computed tensors. `verify_and_lower_module` returns a `PrismModuleDescriptor` struct printed to stdout; nothing writes a compiled unit file to `polyglot_target`. The content gap is two-part:

| Item | Criterion | Owner | Status |
|---|---|---|---|
| Compiled unit file produced | `verify_and_lower_module` (or new `polyglot-lower` stage) writes a file to `polyglot_target` | pirtm-adapters | Pending |
| Payload existence check | Pipeline confirms the referenced payload file exists before gating | pirtm-adapters | Pending |
| Tensor-to-source correspondence | T2 data table verifies computed tensors match `.pirtm` source | Trust track T2 | Pending |

### Supporting decisions (ADR-0069)

- **`holo_hash` zero sentinel:** `000…0` when no `.holo` proof exists; `prime_av_parser` accepts the 64-char hex shape; `pirtm verify` accepts as single-layer pin; `av-lock-pin` writes zero `holo_hash`; catalog accepts as registered entry.
- **`"verified"` catalog status:** Manual mark, unrecorded basis; kept until a consumer derives it.
- **Exit code convention:** `0 = ACCEPT`, `1 = HALT`, `2 = usage error`; codes `3/4` reserved (schema mismatch / missing file), not implemented.
- **`--attestation-digest`:** Optional by default (`$HOLO_HASH_FILE` unset defers with a clear message); exercised when the env var points at a `.holo` proof file.
- **Compiled unit:** Not produced as a file in current scope; `verify_and_lower_module` returns a struct printed to stdout; `polyglot_target` names where it would live.

### Success criteria (production grade)

| Criterion | Evidence | Status |
|---|---|---|
| CI matrix green on all 3 platforms | GitHub Actions pass/fail per platform | Pending |
| Schema oracle rejects invalid `.av` | Negative corpus tests fail on invalid files | Pending |
| Compiled unit file exists at `polyglot_target` | `verify_and_lower_module` writes output | Pending |
| T2 tensor-correspondence passes | Payload tensors match `.pirtm` source | Pending |
| Catalog derives `"verified"` from gate output | `pirtm verify` sets status from gate/lockfile output; current disposition is manual marks | Pending |
| Attestation check exercised in CI | `HOLO_HASH_FILE` set on platforms with `.holo` files | Pending |
| **Cross-arch determinism** | amd64 vs arm64 `manifest.json` `diff -u` in `determinism.yml` | **P1-8, pending** |

### Next actions (ordered)

1. **Commit the Master** — this Blueprint; fold `RUST_AV_PRODUCTION_GRADE_PLAN.md` into it (this revision).
2. **CI matrix first run** — push commit, collect per-platform results (ubuntu/macos/windows).
3. **Fix CI workflow paths** — replace absolute `/run/media/...` paths with repo-relative or env-var-driven paths.
4. **Schema oracle** — JSON-schema validator + negative corpus tests.
5. **Compiled unit file stage** — `verify_and_lower_module` writes to `polyglot_target` (ADR-tracked future stage).
6. **T2 data table** — tensor-correspondence check against `.pirtm` source.
7. **Catalog derivation** — `pirtm verify` derives `"verified"` from gate/lockfile output.
8. **`HOLO_HASH_FILE` in CI** — attestation check exercised where `.holo` proof files exist.
9. **Cross-arch run (P1-8)** — arm64 CI run against HEAD; the `diff -u` result is the determinism evidence.

---

## 9. Master extension — typewriter, printaxiom cone, evidence crate, polyglot crate

This section is the Master's extension of the Rust execution into the full Copy Machine. It is **specified, not yet executed end-to-end**.

| Stage | Role | Input | Output | Status |
|---|---|---|---|---|
| **typewriter** | OCR / normalization front-end | `.md`, `.tex`, `.lean`, image/PDF/audio/video OCR data, any source | source of record | Specified; `av-scan` is the named tool |
| **printaxiom-cone check** | Gap surfacing during generation | source of record | surfaced gaps → residuals | Specified |
| **R1 `av-emit`** | `.pirtm → .av` | source of record | `.av` anchor | Implemented locally |
| **R3 `av-lock-pin`** | `.av → av.lock` | `.av` anchor | `av.lock` pin | Implemented locally |
| **R2 `polyglot-emit`** | `.av → .polyglot` | `.av` + `av.lock` | polyglot descriptor | Implemented locally |
| **kernel compile** | Rust compiles anchor against Lean 4 kernel | `.av` + pins | evidence crate | Specified; `verify_and_lower_module` returns struct only (Layer 3 gap) |
| **AV-adapter packaging** | Packages any polyglot composition into a crate | evidence crate + adapter | polyglot crate | Specified; `av-sync` is the named tool |

**Scope boundary (normative):** the Copy Machine's “source-only” invariant (§2.7) is not violated by typewriter ingestion. The typewriter emits a **source of record**; the Copy Machine hashes that source and does not compile PDFs. `av-scan` (typewriter tool) is a separate ingestion path that emits anchors, not compiled artifacts.

---

## 10. Residual register (Master)

| Residual | What it is | Blocker |
|---|---|---|
| **P1-8** | arm64 cross-arch CI run against HEAD — the `diff -u` result is the determinism evidence; a CI run whose commit predates the Dockerfile does not count | CI/ops |
| **P1-9** | `sig` → image digest binding — registry push + `imagetools inspect`; provenance materials include the `docker.av` digest | Registry/ops |
| **SBOM/provenance for current Dockerfile** | the CI run that verified it is stale relative to the current Dockerfile | CI/ops |
| **bench gates are machine-specific** | CI runners need their own baselines or a relative threshold | CI/ops |
| **anchor_kappa fixed-point convention** | recorded in ADR-0005; verify the implementation matches the record | Tooling |
| **Schema oracle** | `.av` conformance is parser round-trip only; an independent JSON-schema validator + negative corpus is a gap (Layer 2) | Tooling |
| **Cross-arch gap in RUST_AV CI matrix** | Ubuntu + macOS + Windows matrix does **not** satisfy the amd64-vs-arm64 determinism claim; cross-arch remains P1-8 | rust-av tooling owner |
| **Compiled unit file** | `verify_and_lower_module` returns a struct printed to stdout; nothing writes to `polyglot_target` (Layer 3) | pirtm-adapters |
| **Payload existence check** | pipeline does not yet confirm referenced `payload.bin` exists before gating (Layer 3) | pirtm-adapters |
| **T2 tensor-correspondence** | computed tensors vs `.pirtm` source not yet verified (Layer 3) | Trust track T2 |
| **Catalog `"verified"` derivation** | catalog status is a manual mark; no consumer derives it from gate/lockfile output (ADR-0069) | Tooling |
| **`HOLO_HASH_FILE` in CI** | attestation check not yet exercised on platforms with `.holo` proof files (Layer 1) | gate-decide owner |
| **Workflow path hardcoding** | absolute `/run/media/...` paths in CI workflow | rust-av tooling owner |
| **Terminology reconciliation** | `anchor_kappa` vs `uor-addr` κ-label vs `holo_hash` — distinct unless an ADR equates them; open question in §4.1 | ADR needed |
| **Typewriter → printaxiom cone → kernel compile → crate** | specified (§9), not executed end-to-end | Tooling / pirtm-adapters |
| **Lockfile vs manifest** | `av.lock` pins `.av` inputs; `manifest.json` pins toolchain/env/artifacts; distinct artifacts — must not be conflated | Documented (§4.1) |

---

## 11. What the blueprint does not establish

- **Not a proof of the source's truth** — the source is the human's intent; the Copy Machine copies it.
- **Not a proof of the anchor's semantic correctness** — the anchor's contract declares its scope; the copy machine verifies the binding, not the meaning.
- **Not cross-arch determinism** until the arm64 `diff -u` is recorded (P1-8).
- **Not the chain verdict** — `NOT_EVALUATED` is preserved.
- **Not that the copy machine is correct beyond the checks that run** — the checks are the evidence; the residual register is the boundary.
- **Not that a green gate means the source is right** — a green gate means the copy is bound and the checks passed.
- **Not a schema oracle** — parser round-trip is not independent schema validation (Layer 2).
- **Not a reconciliation of `.av` addressing terms** — `anchor_kappa`, κ-label, and `holo_hash` are distinct unless an ADR says otherwise.
- **Not that the typewriter / printaxiom cone / kernel-compile / crate path is executed** — §9 is specified, not executed end-to-end.
- **Not that the Rust CI matrix establishes cross-arch determinism** — the OS matrix is not an architecture matrix.

---

## 12. The design position

The Copy Machine is the inversion the thread has been building: the source is the human's intent (or the typewriter's normalized record of it); the printaxiom cone surfaces the gaps while generating; the anchor is the copy; the binding is the proof of the copy; the Rust kernel compile is the evidence crate; the AV adapters package any polyglot composition into a crate the same way; the receipt is the record. The name does not say more than the artifact — the anchor is an anchor, not a proof; the copy machine is a copy machine, not an oracle.

---

**Preserved line:**

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**
