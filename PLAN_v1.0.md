# Formally Verified Deterministic `rustc` Compiler Plan (v1.0)

**Target:** `/run/media/multiplic/AGI2/07_projects/05_systems/archi-vectors/apps/architectural-vectors/rust-main` (in-repo `rust-main` clone)  
**Driver:** `/run/media/multiplic/AGI2/07_projects/05_systems/archi-vectors/apps/architectural-vectors/copy-machine`  
**Status:** v1.0.2 (audit-grade; `seed-manifest.sha256` trust root = git commit; manifest scope reduced 16→10 core components, dropping unreferenced/legacy dirs `adapters`, `av-adapters`, `av-cli`, `av-mcp`, `av-sdk`, `multiplicity`, `my-app`, `registrar`, `rust`)

## Operational Definitions & Dependency Graph

- **Fail-Closed:** Any gate failure or integrity mismatch exits non-zero (`exit 1`), `av-sync` refuses publication to `kappa/` unless the `uor-addr` chain, kernel receipt, and provenance all validate, and the provenance record is marked `HALT`.
- **Dependency Graph:**
  - `Phase 0` (substrate + `av-scan` prerequisite) → `Phase 1` and `Phase 2a` (may run in parallel)
  - `Phase 2a` → `Phase 2b` → `Phase 3` → `Phase 4`
  - `Phase 3 canonicalization` → `Phase 0 determinism criterion`

---

## Changelog

- **v1.0.23**: Anchor hardening — `av_anchor.py` now hashes only git-tracked files (`git ls-files`-based `sha256_dir`, `dir_hash_algorithm: "git-tracked-only"`) so fresh-clone `--verify` reproduces the committed state (untracked artifacts no longer drift the manifest); `ROOT` resolves via `git rev-parse --show-toplevel` (falls back to file-relative root) so `--verify`/`--update` work from any repo subdirectory and fail loudly outside a repo. Invocation pattern unchanged: finish edits → `--update` → `git add` → commit → fresh-clone `--verify`.
- **v1.0.22**: M4/M5 emitters live in copy-machine/polyglot.rs (C header+source, WASM wat, Go module+package, TS-package json+js+dts, JSON record, TeX record) and dispatch in main.rs via ALLOWED_TARGETS (rust/python/js/c/wasm/go/ts/json/tex). Composite extended: per-language build checks (cc -fsyntax-only -I, wasm-tools validate, go vet, tsc --noEmit --allowJs, json.tool, tex structural) + cross-language equality on AXIOM_ID/STATEMENT across rust/python/c/go/js/json; fixture examples/phase0/axiom_assoc_m45.tex; new scripts/composite_m45_crosslang.py. Full phase6-composite green (M0 + m45 + neg_ctrl_build + neg_ctrl_semantic + determinism, 3/3 stable). Manifold matrix updated: node.av OK (tsc exit 0 after npm install), rust.av OK-with-note, tex.av OK — DEFERRED: 0. M4/M5 marked implemented with evidence.
- **v1.0.21**: M1c per-adapter matrix closed — all 19 adapters have entry points: 15 OK, 3 PARTIAL (exact_expansion_core, hardware_compilation, kubernetes — unused-dependency warnings only), 2 DEFERRED (rust.av workspace conflict, tex.av missing fixture). Toolchains ndk-build/tectonic/mpy-cross installed but not required as entry points (adapters use cc/make/cargo). Recorded in docs/phase6-manifold-matrix.txt. M1c follow-ups: resolve rust.av workspace conflict (kani_harnesses separate workspace), add tex.av fixture, then Phase 6 M2c–M5. M2c: Python is polyglot.rs-only (no python.av adapter); python.av added to manifold gap list.
- **v1.0.20**: Toolchain + disposition ledger — all three MISSING toolchains now installed and on PATH (`ndk-build` NDK r26d, `tectonic` 0.17.0, `mpy-cross` v1.29.0); `rust.av/schoenfeld-liouville/` excluded from commit and anchor as a nested git repo (disposition pending: submodule / drop `.git` / record); no other nested `.git` under `av-adapters/`; all 19 `.av` adapters anchored (35 components, sha256 `9661f7cf…`, verified OK). Chain-verdict line: `conformance_nanda_e2e.py` exit 0 closes the registry/E2E surface but `chain_verdict: NOT_EVALUATED` persists until real-key provenance run (pending signer).
- **v1.0.19**: Per-adapter anchoring closed — all 19 adapters added to `av_anchor.py` anchor set (`c+`/`cobol`/`core`/`exact_expansion_core`/`go`/`hardware_compilation`/`json`/`kubernetes`/`micro_python`/`ndk`/`node`/`png`/`ruby_rails`/`rust`/`tex`/`typescript`/`wasm`, plus pre-existing `c.av` + `protocol_compiler.av`); anchor 18 → 35 components, sha256 `af43f303…` (verified OK). `.gitignore` filters `target/`, `node_modules/`, `build/`, `bin/`, `*.so`/`*.o`/`*.a`/`*.d`/`*.bin`, `.vscode/`, `kappa/`; adapter source (~19M) committed in `2fbfa30`. `rust.av/schoenfeld-liouville/` excluded — nested git repo, disposition pending (submodule / drop `.git` / record). Trust chain now reproducible on a fresh clone: commit → seed-manifest.json → component hashes → adapter bytes all in-repo.
- **v1.0.18**: Per-adapter anchoring closed — `av-adapters/c.av` (592K) + `av-adapters/protocol_compiler.av` (1.1M) added to `av_anchor.py`; anchor 17 → 19 components, sha256 `570fcf09…` (verified). typescript `@types/node` adapter fix verified (`npm install` + `tsc --noEmit` exit 0; prior errors were missing node_modules, not code). Remaining 17 adapters stay deferred (1.5G total, `target/` not gitignored) until per-adapter `git check-ignore` + `du -sh` confirms anchorable. `av-adapters/` + `kappa/` are untracked in git — flagged for separate commitment decision (large store).
- **v1.0.17**: Phase 5 closed — AgentFacts/DataFacts schema `schemas/agentfacts-av.schema.json` v1.0.0 (with `kind` discriminator `agentfacts|datafacts`, schema constant `archi-vectors/agentfacts/1`); `scripts/nanda_registry.py` canonical (register/revoke/rotate/delta-chain/resolve/tools/A2A), `kappa/` store (*.kappa sha256 self-digest), 9 test scripts + `conformance_nanda_e2e.py` (exit 0), `conformance_phase4.py` smoke harness; ADR-0265–0273 in `docs/06_completed/` (namespace consolidation, schema, registry, kappa, E2E, least-disclosure, deferred real-key, closeout); .av/scripts/nanda_registry.py delegated to root canonical (importlib load); anchor 15 → 17 (added `docs/06_completed`, `kappa`); jsonschema installed for agentfacts schema test. Real-key provenance (`--private-key`) deferred per ADR-0272 (pending signer window).
- **v1.0.16**: Stage1 receipts updated to rustc `1.102.0-dev` (`mir_sha256 296955af…`, `toolchain` field present, schema `archi-vectors/mir-receipt/1` validates); `--rustc` + `--sysroot` added to `mir-capture` (correcting earlier overstated claim); stage1 rehash `feef3f04…` vs PATH-rustc `4927ac6b…` (both two-independent-captures-equal); round-trip sha recorded; provenance dry-run re-captured (seed-manifest regenerated, 15 components, sha256 `70369635…`); manifold survey — root contract `uor/template-contract/2` (no per-adapter requirement), 19 adapters; `png.av` ↔ `rust.av/png-av` duplication resolved (canonical = `png.av/`, `rust.av` copy removed); `BUNDLE-HASH-SNAPSHOT.json` scope is `pirtm_*` (does not cover this tree) — per-adapter anchoring deferred except `c.av` + `protocol_compiler.av`.
- **v1.0.14**: Added **Phase 6 — Adapter Manifold Upgrade, `rust-main` Stage 1 Assembly & Polyglot Composite Workflows** (`Phase 5 → Phase 6`).
- **v1.0.13**: Final closeout bookkeeping — recorded host-side first-pass for `phase4-determinism.sh` and `phase4-smoke.sh` (`phase4-crossarch.sh` ran in `linux/arm64` container); dispositioned `test-project-kappa.py` as out of Phase 5 scope; documented NANDA ADR namespaces (`docs/adr/` vs `docs/06_completed/`) and AgentFacts/DataFacts schema deferral to Phase 5.
- **v1.0.12**: Phase 4 determinism (`phase4-determinism.sh`) + provenance (`phase4-provenance.sh`, dry-run evidenced; real-key run pending signer). Added `preflight.sh --phase 5` for NANDA (`nanda_registry.py`, `conformance_nanda_e2e.py`) and `scripts/phase4-smoke.sh`.
- **v1.0.11**: Phase 3 closed — `mir_receipt_emit` Lean-emitted `kernel_check: "ok"`, `fixtures/phase3_target.rs` first-pass offline target (`rust-main/compiler/*` deferred to stage1 build), `κ-label` derived downstream from `uor-addr`, `phase3-rehash.sh` + `phase3-tamper.sh` + `docs/phase3-mir-receipt-evidence.txt`. Added **Phase 5 — NANDA Attestation Layer** (`docs/06_completed/ADR-0265–0273`, `scripts/nanda_registry.py`, `scripts/conformance_nanda_e2e.py`).
- **v1.0.10**: Phase 3 MIR capture — `mir-receipt-av.schema.json` v1.0.0, `AvMirReceipt` in `library/LeanAv`, `mir-capture` / `verify-mir`, `phase3-rehash.sh` + `phase3-tamper.sh` (with `kappa/` refusal); anchor component set `14 → 15` (`mir.av/` added).
- **v1.0.9**: Anchor component set `13 → 14` (`fixtures/` added to cover Phase 2b 100-vector correspondence evidence).
- **v1.0.8**: Phase 1 closed — 22 `Guardrails.*` projection-level theorems (`guardrails/Guardrails.lean`), `lake check --paranoid` (6 kernels, 61049 declarations), `phase1-positive-control.sh` + `phase1-negative-control.sh`, `docs/phase1-axioms.txt`. 24-from-prefix filtering criterion: controls in `CM/SI/SA/SR/SC/AU/IA` with concrete compiler-pipeline witnesses (organizational controls excluded).
- **v1.0.7**: Wired `docs/Kappa Schema Audit Solutions.md` remediation items into Phase 3 (schema authority direction `kappa.av` vs `test-kappa-schema.py`, RFC 8785 Appendix B JCS vectors, Rust↔Python schema parity) and Phase 4 (ML-DSA-87 cryptographic signature verification, two-sided positive/negative test symmetry).
- **v1.0.6**: Amended Phase 2b to Option 1 (`copy-machine` implements schedule-level evaluator; correspondence is `copy-machine` vs `Phase2a/Spec.lean`; `prime-kuramoto 0.1.0` version-pinned in `av.lock` but not in the schedule-level gate).
- **v1.0.5**: Confirmed linear phase domain (no wrapping) in Phase 2a/2b; documented `contractFactor` non-binding under uniform `K = 0.5`; resolved Phase 2b `R` mismatch (Option 3: drop `R` correspondence, keep `contractFactor`, `diamRat`, and `locking_sound`).
- **v1.0.4**: Added `proofs/` to anchor component set (`9 → 10` components) for Phase 2a closeout; restated Phase 2b `K ≥ 100` as fixed test vectors.
- **v1.0.3**: Anchor component set reduced from 16 → 9 (`av.lock`, `copy-machine`, `docs`, `guardrails`, `PLAN_v1.0.md`, `preflight.sh`, `rust-main`, `schemas`, `scripts`; dropped unreferenced/legacy dirs `adapters`, `av-adapters`, `av-cli`, `av-mcp`, `av-sdk`, `multiplicity`, `my-app`, `registrar`, `rust`, and absent root `Cargo.toml`). **Anchor trust root (Phase 0):** `.av/seed-manifest.json` and `.av/seed-manifest.sha256` are anchored by the Git commit that contains them; Phase 4 replaces this with a signed SLSA L3 attestation under `keys/`.
- **v1.0.2**: Phase 0 polyglot output defined (Rust / Python / JS + TS declaration); `.tex` parser (`copy-machine/src/tex.rs`); determinism harness (`scripts/phase0-determinism.sh`); pipeline-level negative control (`scripts/phase0-negative-control.sh`).

## Phase 0 — Core Substrate (`apps/architectural-vectors`)
- **Work:** Define and version the `.tex * #printaxiom → .av` proposition schema (`schemas/tex-printaxiom-av.schema.json`), `.av → Rust` bridge interface (`copy-machine/src/bridge.rs`), minimal canonicalization for Phase 0 outputs (fixed field ordering, no absolute paths, no timestamps), and `av-scan` (typewriter) availability. Phase 0 polyglot output emits Rust (`lib.rs`), Python (`__init__.py`), and JS/TS (`index.ts`) stubs + `manifest.json` under `polyglot_out/<example>/`.
- **Trust root:** `.av/seed-manifest.sha256` is anchored by the Git commit (Phase 4 upgrades to signed attestation chaining to `keys/`).
- **Completion Criteria:**
  - [ ] End-to-end example compiles `.tex * #printaxiom → .av` through `copy-machine` to produce a polyglot crate.
  - [ ] **Determinism (after Phase 3 canonicalization):** `sha256sum` match across two clean builds.
  - [ ] **Negative control:** Malformed `.tex` or `.av` input fails closed (`exit 1`, `av-sync` refuses `kappa/` publication).

## Phase 1 — OSCAL / NIST / DoD → Lean 4 Guardrails
- **Work:** Enumerate **Option A (compiler-relevant technical controls: `CM-*`, `SI-*`, `SA-*`, `SR-*`, `SC-*`, `AU-*`, `IA-*`)** from **NIST SP 800-53 Rev. 5 (High baseline)** + **DoD DevSecOps / STIG profile** in `av-scan`; build `guardrails/control-mapping-table.json` classifying 100% of targeted controls as (a) Lean theorem, (b) named oracle, or (c) out-of-scope. Ratio denominator: `total = theorem + oracle` (binding dispositions); `out_of_scope` is tracked separately and sign-off-gated.
- **Completion Criteria:**
  - [ ] Mapping table covers 100% of enumerated controls; **oracles ≤ 10%**, with named trust assumption, infeasibility rationale, and **Security/Compliance Reviewer** sign-off for both **(b) oracles** and **(c) out-of-scope** dispositions.
  - [ ] `lake build` and `lake check --paranoid` exit `0`; `#print axioms` output attached showing only standard Lean axioms (`propext`, `Quot.sound`, `Classical.choice`) plus named oracles.
  - [ ] **Positive & negative controls:** Compliant OSCAL profile accepted (`exit 0`); non-compliant profile fails closed (`exit 1`, no `kappa/` publication).

## Phase 2a — Formal Schedule-to-Oscillator Specification (Lean 4)
- **Work:** **Static, discrete-rational (`Rat`) model** (matching `KuramotoLean`'s `Rat`-based formalization; decidable gates, no Mathlib). Specify oscillators (passes/CGUs), coupling topology (data/CFG dependencies), and per-edge target phase relation (`≡ 0` in-phase for dependent passes; `≡ π` anti-phase for independent parallel passes). Build on `KuramotoLean` (`kuramoto_locking`, `kuramoto_non_locking`) and define `R`, `contract_factor`, and `diam` locally in the Phase 2a spec. Pin `R_min = 0.90`, `contract_factor ≤ 0.95`, `diam ≤ 0.10`.
- **Completion Criteria:**
  - [ ] Spec compiles in Lean 4 with only standard Lean axioms (`#print axioms` attached).
  - [ ] **Negative control 1:** Incoherent schedule proven `< R_min` (`0.90`).
  - [ ] **Negative control 2:** Schedule violating `contract_factor ≤ 0.95` or `diam ≤ 0.10` proven to violate the bound.
  - [ ] **Negative control 3 (anti-phase):** Independent parallel pair forced in-phase is rejected.

## Phase 2b — Kuramoto Physics Engine Gate (`copy-machine` + `Phase2a`)
- **Work:** `copy-machine` implements the schedule-level evaluator; two-way empirical correspondence is `copy-machine` vs `Phase2a/Spec.lean` — (1) exact boolean match between `copy-machine` and `Phase2a.isLocked` / `Phase2a.locking_sound` (integer `ω, K`), and (2) `|val_rust − val_lean| ≤ 1e-6` for `Phase2a.coherenceFraction`, `Phase2a.contractFactor`, and `Phase2a.diamRat` (`prime-kuramoto 0.1.0` is version-pinned in `av.lock` but not in the schedule-level gate).
- **Completion Criteria:**
  - [ ] Empirical correspondence: `|R_rust − R_lean| ≤ 1e-6`; exceedance triggers `HALT` (`exit 1`).
  - [ ] Seeded replay: `|R_rust − R_lean| ≤ 1e-6` and `R_rust ≥ 0.90` over `K ≥ 100` fixed test vectors; exceedance triggers `HALT` (`exit 1`).
  - [ ] `copy-machine` halts (`exit 1`, no `kappa/` publication) on all Phase 2a negative controls.

## Phase 3 — Verified `rustc` Lowering & Integrity Chain-of-Custody
- **Work:**
  - **Anchors:** `uor-addr` (`sha256:<64hex>` over RFC 8785 JCS / canonicalized stage bytes), `anchor_kappa` (ADR-0005 zero-anchor fixed-point stamp), `κ-label` (`kappa/` registry address derived from `uor-addr` by `project_kappa.py`). Lean receipt hash is included in the `uor-addr` chain.
  - **MIR & receipt:** Capture **optimized MIR** from `rust-main`; receipt attests `(MIR hash, flags, target layout)` tuple. Kernel checks translated MIR against spec; `source ↔ MIR` faithfulness is a named oracle with rationale.
  - **Canonicalization & schema authority (`docs/Kappa Schema Audit Solutions.md`):** Resolve `kappa.av` vs `test-kappa-schema.py` authority direction (formal `kappa-v1.av` or versioned `spec` enum), validate RFC 8785 Appendix B JCS vectors, and close Rust↔Python schema parser drift.
- **Completion Criteria:**
  - [ ] Canonical serialization tested by re-hashing the same artifact on two hosts with identical `uor-addr`.
  - [ ] `copy-machine` compiles a target `rustc-compiler` component `--offline` and emits `.av`, `κ-label`, and Lean receipt.
  - [ ] **Tamper test:** CI injects 1-byte mutation into (a) optimized MIR, (b) `.av` envelope, and (c) Lean receipt; each independently fails closed (`exit 1`, `av-sync` refuses `kappa/`).

## Phase 4 — SLSA Level 3 Provenance & Per-Arch Deterministic Builds
- **Work:**
  - **Isolated builder & signer:** Ephemeral network-disabled container (`docker.av` `@sha256:<hex>`); provenance signed by a separate network-isolated platform signer whose key is never mounted in the builder; pinned builder public key in `keys/` referenced by `av.lock`.
  - **Determinism:** `RUSTFLAGS="-C codegen-units=1"`, explicit `lto` mode, `SOURCE_DATE_EPOCH`, normalized paths, normalized `manifest.json`. Lean `lake build` outputs excluded from byte-identity (source + toolchain hashed instead).
  - **Signature & test symmetry (`docs/Kappa Schema Audit Solutions.md`):** Enforce actual cryptographic ML-DSA-87 signature verification (not presence-only `signature_status`) and two-sided positive/negative test coverage on both `av/kappa/v1` and `av/kappa/1`.
- **Completion Criteria:**
  - [ ] **Per-arch byte identity:** `sha256sum` of `manifest.json` and compiled `rustc-compiler` binaries match across two clean builds (`amd64` vs `amd64`, `arm64` vs `arm64`).
  - [ ] **Cross-arch semantic equivalence:** Named differential suite (`N ≥ 50` cases) produces identical stdout/stderr, exit code, and output artifact hashes on `amd64` and `arm64`.
  - [ ] **Offline provenance:** (a) artifact digests match `av.lock`; (b) provenance signature chains to pinned builder key in `keys/` / `av.lock` (harness built; dry-run evidenced, real-key run pending signer).
  - [ ] **End-to-end CI smoke test:** Single job runs `Phase 0 → 4` on one target component and validates `kappa/`, `.av`, and provenance.

---

## Phase 5 — NANDA Attestation Layer (`Phase 4 → Phase 5`)
- **Namespace & Placement:** `docs/adr/` (`ADR-0011`) and `docs/06_completed/` (`ADR-0265–0273`) are distinct ADR namespaces. `scripts/nanda_registry.py` and `scripts/conformance_nanda_e2e.py` are anchored under `scripts/`.
- **Completion Criteria:**
  - [ ] `conformance_nanda_e2e.py` passes against `kappa/` registry entries emitted by Phase 3/4.

---

## Phase 6 — Adapter Manifold, `rust-main` Stage 1 & Polyglot Composite Workflows (`Phase 5 → Phase 6`)
- **Workstream A (Adapter Manifold):** Align `adapters/` / `av-adapters/` to JCS + `uor-addr` + `manifest.json` conventions; add C and WASM emitters alongside Rust, Python, JS/TS.
- **Workstream B (`rust-main` Stage 1):** Bootstrap and build `rust-main` stage1 (`./x.py build --stage 1 compiler/rustc`), then re-run Phase 3 (`mir-capture --rustc <stage1>`, `phase3-rehash.sh`, `phase3-tamper.sh`).
- **Workstream C (Composite Workflows):** `scripts/phase6-composite.sh` — `.tex → .av → multi-language emit → per-language build/verify → composite_uor_addr` + negative control (`docs/phase6-composite.txt`).
