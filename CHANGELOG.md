# AV SDK Changelog

Condensed from repo `PLAN_v1.0.md` (archi-vectors `apps/architectural-vectors`).

## 1.0.0-rc1 (this release)

- Cut from commit `6e1faa19`+`ccf48c7d` (repo `apps/architectural-vectors`).
- `scripts/build-release.sh` + `scripts/verify-sdk.sh` (deterministic tarball, sorted manifest, optional ML-DSA signature).
- SDK core excludes `rust-main/`, `av-adapters/` (separate bundle), `target/`, `node_modules/`, `kappa/`, `.git`.

## v1.0.23 — Anchor hardening

- `av_anchor.py` hashes only git-tracked files (`git ls-files`-based `sha256_dir`, `dir_hash_algorithm: "git-tracked-only"`) so fresh-clone `--verify` reproduces the committed state.
- `ROOT` resolves via `git rev-parse --show-toplevel` (falls back to file-relative root); `--verify`/`--update` work from any repo subdirectory.
- Invocation pattern: finish edits → `--update` → `git add` → commit → fresh-clone `--verify`.

## v1.0.22 — M4/M5 emitters + composite extension

- `copy-machine/polyglot.rs`: C header+source, WASM wat, Go module+package, TS-package json+js+dts, JSON record, TeX record emitters; dispatch in `main.rs` via `ALLOWED_TARGETS` (rust/python/js/c/wasm/go/ts/json/tex).
- `scripts/composite_m45_crosslang.py`: cross-language `AXIOM_ID`/`STATEMENT` equality across rust/python/c/go/js/json.
- `scripts/phase6-composite.sh`: `check_m45` (cc -fsyntax-only -I, wasm-tools validate, go vet, tsc --noEmit --allowJs, json.tool, tex structural) + M45 fixture run (`examples/phase0/axiom_assoc_m45.tex`).
- Full phase6-composite green: M0 + m45 + neg_ctrl_build + neg_ctrl_semantic + determinism (3/3 stable).
- Manifold matrix: node.av OK (tsc exit 0 after npm install), rust.av OK-with-note, tex.av OK — DEFERRED: 0.

## v1.0.22 (anchor set) — Polyglot emitters

- `c_header`, `c_source`, `wasm_wat`, `go_package`, `ts_package_json`, `json_record`, `tex_record` emitters added to `polyglot.rs`; 14 tests pass, 0 warnings.

## v1.0.21 — M1c per-adapter matrix closed

- All 19 adapters have entry points: 15 OK, 3 PARTIAL (exact_expansion_core, hardware_compilation, kubernetes — unused-dependency warnings only), 2 DEFERRED (rust.av workspace conflict, tex.av missing fixture). → Both DEFERRED resolved by v1.0.22.
- Toolchains ndk-build/tectonic/mpy-cross installed but not required as entry points (adapters use cc/make/cargo).

## v1.0.20 — Toolchain + disposition ledger

- `ndk-build` NDK r26d, `tectonic` 0.17.0, `mpy-cross` v1.29.0 installed and on PATH.
- `rust.av/schoenfeld-liouville/` excluded as nested git repo; all 19 `.av` adapters anchored (35 components).
- `chain_verdict: NOT_EVALUATED` persists until real-key provenance run (pending signer).

## v1.0.19 — Per-adapter anchoring closed

- All 19 adapters added to `av_anchor.py` anchor set; anchor 18 → 35 components.
- `rust.av/schoenfeld-liouville/` nested git repo exclusion recorded (disposition pending).

## v1.0.18 — Per-adapter anchoring started

- `av-adapters/c.av` + `av-adapters/protocol_compiler.av` added; anchor 17 → 19 components.
- typescript `@types/node` adapter fix verified (`npm install` + `tsc --noEmit` exit 0).

## v1.0.17 — Phase 5 closed (NANDA attestation)

- AgentFacts/DataFacts schema v1.0.0; `scripts/nanda_registry.py` canonical; `kappa/` store; `conformance_nanda_e2e.py` exit 0; ADR-0265–0273 closeout.
- Real-key provenance pending signer → `chain_verdict: NOT_EVALUATED`.

## v1.0.16 — Stage 1 receipts

- rustc `1.102.0-dev` stage1 receipts; `--rustc`/`--sysroot` on `mir-capture`; stage1 rehash round-trip equal; provenance dry-run re-captured (seed-manifest, 15 components).
