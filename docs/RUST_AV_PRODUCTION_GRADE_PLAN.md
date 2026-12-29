# rust-av `.av` Production-Grade Deployment Plan

**Scope:** `rust-av/rust-main` → `.av`-native polyglot compiler  
**Parent plan:** `docs/RUST_AV_PLAN.md` (phases 1–3 complete)  
**Authored:** 2026-12-06  
**Status:** Draft  
**Blocking gates:** CI matrix first run (macOS + Windows), schema oracle, tensor-correspondence (T2), catalog derivation

**Commit:** `edb1ca829` contains the 30 tests, the four `.av` crates, the scripts, and the four closed documentation dispositions.

All three phases of `RUST_AV_PLAN.md` are implemented and verified locally:

| Phase | Artifact | Status | Tests |
|-------|----------|--------|-------|
| 1 | `.av` emission (`av-emit`, `emit-av.sh`) | Complete, exit 0 | prime-av-parser 10 |
| 2 | Polyglot descriptor (`pirtm-core-verify`, `polyglot-emit.sh`) | Complete, exit 0 | pirtm_core 2 |
| 3 | Lockfile + gating (`av-lock-pin`, `gate-decide`, `build-av.sh`) | Complete, exit 0 | gate-decide 3, prime-av-lockfile 15 |

**Pipeline execution order:** `build-av.sh` chains Phase 1 → Phase 3 → Phase 2: `.pirtm → .av → av.lock → .polyglot`. The table lists phases 1, 2, 3 by logical domain; execution order is 1 → 3 → 2.


## 2. Gaps to production grade (three layers, work order)

### Layer 1 — Enforcement (cheapest, first)

The CI workflow exists but has not run on GitHub Actions. macOS and Windows paths are unverified; path separators and shell quoting in `build-av.sh` are named risks.

| Item | Criterion | Owner |
|------|-----------|-------|
| CI matrix first run | Ubuntu + macOS + Windows pass; artifacts verified per platform | rust-av tooling owner (CI/ops) |
| `HOLO_HASH_FILE` in CI | Attestation check exercised (not deferred) on platforms with `.holo` proof files | gate-decide owner |
| Workflow path hardcoding | Absolute `/run/media/...` paths replaced with repo-relative or env-var-driven paths | rust-av tooling owner |

### Layer 2 — Format (schema oracle)

`.av` conformance is currently tested only by `prime_av_parser::parse` round-trip (parser validates what the parser wrote). A separate schema oracle catches parser bugs that accept schema-invalid files.

| Item | Criterion | Owner |
|------|-----------|-------|
| `.av` JSON-schema validator | Rejects schema-invalid `.av` files independent of `prime_av_parser::parse` | Tooling |
| Corpus negative tests | Negative corpus files validated against schema | Tooling |
| Schema ↔ parser alignment | Schema constraints match parser behavior (hand-verified) | Tooling |

### Layer 3 — Content (tensor-correspondence, T2)

The `.av` carries `TensorValue::String(payload_path)` — a reference to `payload.bin`, not computed tensors. `verify_and_lower_module` returns a `PrismModuleDescriptor` struct printed to stdout; nothing writes a compiled unit file to `polyglot_target`. The content gap is two-part:

| Item | Criterion | Owner |
|------|-----------|-------|
| Compiled unit file produced | `verify_and_lower_module` (or new `polyglot-lower` stage) writes a file to `polyglot_target` | pirtm-adapters |
| Payload existence check | Pipeline confirms the referenced payload file exists before gating | pirtm-adapters |
| Tensor-to-source correspondence | T2 data table verifies computed tensors match `.pirtm` source | Trust track T2 |

## 3. Supporting decisions (documented in ADR-0069)

- **`holo_hash` zero sentinel:** `000…0` when no `.holo` proof exists; `prime_av_parser` accepts the 64-char hex shape; `pirtm verify` accepts as single-layer pin; `av-lock-pin` writes zero `holo_hash`; catalog accepts as registered entry.
- **`"verified"` catalog status:** Manual mark, unrecorded basis; kept until a consumer derives it.
- **Exit code convention:** `0 = ACCEPT`, `1 = HALT`, `2 = usage error`; codes `3/4` reserved (schema mismatch / missing file), not implemented.
- **`--attestation-digest`:** Optional by default (`$HOLO_HASH_FILE` unset defers with a clear message); exercised when the env var points at a `.holo` proof file.
- **Compiled unit:** Not produced as a file in current scope; `verify_and_lower_module` returns a struct printed to stdout; `polyglot_target` names where it would live.

## 4. Success criteria (production grade)

| Criterion | Evidence |
|-----------|----------|
| CI matrix green on all 3 platforms | GitHub Actions pass/fail per platform |
| Schema oracle rejects invalid `.av` | Negative corpus tests fail on invalid files |
| Compiled unit file exists at `polyglot_target` | `verify_and_lower_module` writes output |
| T2 tensor-correspondence passes | Payload tensors match `.pirtm` source |
| Catalog derives `"verified"` from gate output | Production-grade target: `pirtm verify` sets status from gate/lockfile output; current disposition is manual marks |
| Attestation check exercised in CI | `HOLO_HASH_FILE` set on platforms with `.holo` files |

## 5. Next actions (ordered)

1. **Commit the plan and ADR** — `docs/RUST_AV_PRODUCTION_GRADE_PLAN.md` and `docs/adr/ADR-0069-rust-av-av-production-grade-deployment.md`.
2. **CI matrix first run** — push commit, collect per-platform results (ubuntu/macos/windows).
3. **Fix CI workflow paths** — replace absolute `/run/media/...` paths with repo-relative or env-var-driven paths.
4. **Schema oracle** — JSON-schema validator + negative corpus tests.
5. **Compiled unit file stage** — `verify_and_lower_module` writes to `polyglot_target` (ADR-tracked future stage).
6. **T2 data table** — tensor-correspondence check against `.pirtm` source.
7. **Catalog derivation** — `pirtm verify` derives `"verified"` from gate/lockfile output.
8. **`HOLO_HASH_FILE` in CI** — attestation check exercised where `.holo` proof files exist.

---

*This plan tracks work remaining after commit edb1ca829. Code-actionable residuals from phases 1–3 are closed; the remaining items are gating, schema, content, and derivation work.*

*Valid = Markdown lints clean (markdownlint), internal cross-references resolve, rendered with no errors, YAML front-matter parses.*
