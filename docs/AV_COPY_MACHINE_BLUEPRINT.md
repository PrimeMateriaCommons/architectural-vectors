# AV Copy Machine Blueprint (Master)

**Claim class:** Master. Subordinate documents: `AV_ROADMAP.md`, `AV_TOOLING_PLAN.md`. **Current-chain verdict: `NOT_EVALUATED`.**

## 1. Overview

The `.av` (Artifact Verification) format is the canonical envelope for PIRTM specifications, verification verdicts, and release provenance. It is the anchor format consumed by the Copy Machine.

## 3. Phase Map

| Phase | Description | Status |
|---|---|---|
| Phase 1 | `prime-av-parser`, `prime-av-lockfile`, `prime-av-transport`, `gate-decide` | Implemented locally; CI evidence pending |
| Phase 2 | Root `artifacts.av/catalog.av` indexing all PIRTM sub-folders; CI/CD harnesses | Active |
| Phase 3 | `uor-addr` content-addressing (`sha256:<64hex>`) and `kappa-registry` publication via `av-sync` — `av-sync` calls the κ producer (`project_kappa.py`) and writes content-addressed entries into `kappa/` | Implemented |
| Milestone 1.5 | `docker.av` Toolchain Distribution | Implemented locally — `docker.av` envelope + OCI manifest 魏-label written; registry push pending P1-9 |

### 3.1 Current implementation status (ADR-0005, 15 tasks complete)

Production-grade implementation of the ADR-0005 fixed-point convention is **complete locally**. All production code lives under `apps/.av/crates/`; `scripts/record.sh` is the receipt writer. All builds pass with `--offline`. `NOT_EVALUATED` preserved; `chain_verdict` unchanged.

| Component | Path | Tests | Key functionality | Status |
|---|---|---|---|---|
| `prime-av-parser` | `apps/.av/crates/prime-av-parser/src/lib.rs` | 4 | `canonical_prebind_hash` (zero-anchor, canonical JSON, SHA-256); `.av` validation; forward-bind verification; stamp self-verification (`stamp(stamp(x)) == stamp(x)`) | ✅ local |
| `prime-av-lockfile` | `apps/.av/crates/prime-av-lockfile/src/lib.rs` | 4 | `av.lock` pinning; digest binding; tamper detection; serde roundtrip | ✅ local |
| `prime-av-transport` | `apps/.av/crates/prime-av-transport/src/lib.rs` | 4 | cross-boundary integrity verification (digest recompute + compare); fail-closed | ✅ local |
| `gate-decide` | `apps/.av/crates/gate-decide/src/main.rs` | 6 | ACCEPT/HALT (exit 0/1), usage error (exit 2), codes 3/4 reserved; fail-closed on non-contractive tensors, unstable Q-SQD bounds | ✅ local |
| `record.sh` | `scripts/record.sh` | — | receipt writer (temp → fsync → rename; byte-idempotent) | ✅ local |
| `project_kappa.py` (ADR-0004 κ producer) | `apps/.av/scripts/project_kappa.py` | — | `.av` → `.kappa` projection (RFC 8785 JCS); `claim_kappa`/`theory_kappa` recompute; `source_hash` content-binding via `md_canon.py`; zero writeback; 23 fail-closed rejections | ✅ local |
| `av-sync` (ADR-0009 Phase 3) | `apps/.av/library/crates/av-sync/src/main.rs` | — | `uor-addr` κ-label computation (`sha256:<64hex>` of canonicalized artifact bytes); `kappa-registry` publication into `kappa/`; calls κ producer, does not compute κ-label itself | ✅ local |
| `catalog.av` (ADR-0008 Phase 2) | `apps/.av/catalog.av` | — | indexes all 15 PIRTM sub-folders at `.av/` root | ✅ local |

**ADR tally:** §3.1 records ADR-0004 (κ producer), ADR-0007 (Phase 1 crates), ADR-0008 (root catalog) as implemented with evidence. The full ledger (§3.2 of the consolidated ADR report) tallies 12 ADRs; this document rows the 8 with recorded evidence detail — the remaining ADRs' evidence class is unrecorded here.

**Supporting changes:** workspace `Cargo.toml` lists all four crate members; `.av` component files and `manifest.json` paths are already correct — no path churn.

### 3.2 REA pass on `apps/.av` — endpoint surface reconciliation

A third-party reverse-engineering pass (REA CLI v7.2.0) ran over the `.av` tree (`rea analyze .av --json`). Complete Evidence (61 MB, evidence ID `ev_98f8e…`, record SHA-256 `009e256…`) is retained next to the `.av` tree as `.av-rea-complete-evidence.json`; a budget-limited summary (`.av-rea-summary.json`) and diagnostics (`.av-rea-diagnostics.log`) sit beside it. The 19 endpoint surface items were classified against `server.ts` and `dist/`:

| Endpoint | Class | Source-confirmed served | Location |
|---|---|---|---|
| `/health` | literal path | ✓ | `server.ts:289` (GET) |
| `/dag` | literal path | ✓ | `server.ts:358` (GET) |
| `/api/attestations` | literal path | ✓ | `server.ts:473,495` (POST, GET) |
| `/api/domains` | literal path | ✓ | `server.ts:584` (GET) |
| `/avmail/health` | literal path | ✓ | `server.ts:341` (GET) |
| `/avmail/relay` | literal path | ✓ | `server.ts:854` (POST) |
| `/avmail/auth/nonce` | literal path | ✓ | `server.ts:801` (POST) |
| `/avmail/auth/verify` | literal path | ✗ — client call target only | `dist/ui/keycustody.js` |
| `/avmail/inbox/${address}` | template pattern | — | `src/mail/federation.ts` |
| `http://127.0.0.1:${port}${requestPath}` | URL template | — | `dist/runtime/nodeExtractor.js` ×2 |
| `${host}/avmail/relay` | template pattern | — | `dist/ui/mailclient.js` |
| `/api/federation/anchor` | candidate (constructs-request) | — | `src/server.ts` |
| `owner` | candidate (constructs-request) | — | `dist/ui/keycustody.js` |
| `/health` | candidate (constructs-request, outbound) | — | `src/server.ts` |
| `this.rpcUrl` | candidate (constructs-request) | — | `dist/ui/console.js` |

**Expected-surface list:** four API routes (`/api/domains`, `/api/attestations`, `/dag`, `/health`) + four mail routes (`/avmail/health`, `/avmail/relay`, `/avmail/auth/nonce`, `/avmail/auth/verify`) = 8 named routes. Of those, **7 are source-confirmed served**; **`/avmail/auth/verify` is present only as a client-side call target** — not a server route. The expected-surface list is inferred from client calls / REA graph observation, not from a declared route contract; `/avmail/auth/verify` being client-only is therefore expected, not a gap. The "8 named routes" count should read as "7 served routes + 1 client-side call target."

**REA blind-spot class (limitation line):** a path appearing in both an outbound call and a listener may have only one relation joined — `/health` proves it (served at line 289; REA's graph recorded only the outbound-candidate relation; the registers-listener relation was not joined across the inventory/semantic ID-space gap). One line for REA's limitations: *"a route registered as both listener and outbound call target may appear as candidate-only."*

**Closed sub-items:** evidence persistence (61 MB copied out of REA's 7-day TTL cache to a permanent location next to `.av`); findings classification (1,110 = static application graph inventory, not a finding set); inline JS gap (confirmed live; `dist` is the shipped artifact; unknown node `parse-html-inline-scripts:apps/prime-server/dist/ui/index.html` line 69); `eval: true` Worker (static template literal `WASM_WORKER_CODE`, 0 influence relations, untrusted values passed as `workerData` — named string-evaluation surface, not a finding; REA's `eval(` scan pattern missed `Worker({eval:true})`, a surface-vs-semantics blind spot).

**Unchanged:** verdict-schema `FAIL`; selfhost residuals; `NOT_EVALUATED`.

**Attribution decision (closed):** REA evidence is **content-addressed only** (evidence ID + record hash = integrity; no signature = no attribution). It is **diagnostic-only**: the `.av` chain's signed record (`artifacts.av`, S0–S9 attestations) does not cite the REA evidence, and the chain does not treat REA output as load-bearing. If the chain later cites a REA pass, that requires one signing operation (ML-DSA-87 over the evidence, or the evidence ID in a signed manifest). Declared here as diagnostic-only so the attribution question is not left open.

**Evidence persistence note:** the complete 61 MB Evidence is a **local artifact** — it was copied out of REA's 7-day TTL cache to a permanent location next to `.av` (`apps/.av-rea-complete-evidence.json`) but is not committed to the repo. The repo-committed record of the pass is the budget-limited summary (`apps/.av-rea-summary.json`, 13 KB) and diagnostics (`apps/.av-rea-diagnostics.log`); the complete Evidence can be re-projected from its evidence ID `ev_98f8e…` if needed.

**Evidence class:** crate tests pass offline (`--offline` build). **Not** CI evidence (no GitHub Actions run cited), **not** cross-arch determinism (P1-8), **not** end-to-end execution of typewriter → printaxiom cone → kernel-compile → crate (§9).

**ADR hygiene:** no `prism`, `lexlean`, `prismpm`, or `.holo` references in any ADR.

## 4.1 Addressing terminology (normative)

REA attribution is content-addressed only (diagnostic-only decision, §3.2).

| Concept | Term | Definition | Status |
|---|---|---|---|
| Source content hash | `source_hash` | SHA-256 of the source of record | Forward bind |
| Anchor self-address | `anchor_kappa` | Fixed-point stamp (ADR-0005) | Reverse bind |
| Registry content address | `uor-addr` κ-label (`sha256:<64hex>`) | Content address used by `kappa-registry` / `uor-addr` | **Distinct from `anchor_kappa` unless an ADR equates them** |
| Proof hash | `holo_hash` | SLSA proof hash; zero sentinel `000…0` when no `.holo` proof exists (ADR-0069) | Distinct from anchor address |
| Lockfile | `av.lock` | Pins `.av` inputs | Distinct from `manifest.json` |
| Manifest | `manifest.json` | Pins toolchain / env / artifacts for the Copy Machine | Distinct from `av.lock` |

**Addressing question — resolved.** `uor-addr` κ-label is **distinct** from `anchor_kappa` (ADR-0009 D2). The κ-label is the registry content address; `anchor_kappa` is the ADR-0005 fixed-point stamp. Do not conflate them. `holo_hash` remains the SLSA proof hash with the zero sentinel (ADR-0069).

## 6. Gates

| Gate | Check | Green means |
|---|---|---|
| `make all` | pinned shell + audit + test scripts | pipeline entry, exit 0 |
| `audit.sh` | toolchain / manifest / required files | exit 0, per-check list |
| `audit.sh --self-test` | negative controls | a deliberately broken input is refused |
| `make test` | test suite | pass count |
| `make bench` | ms thresholds | each stage under its gate |
| `determinism.yml` | amd64 vs arm64 `manifest.json` `diff -u` | identical bytes → determinism claim |
| `gate-decide` | ACCEPT / HALT (ADR-0064) + tensor contract checks | `0 = ACCEPT`, `1 = HALT`, `2 = usage error`; codes `3/4` reserved, not implemented; fail-closed on non-contractive tensors and unstable Q-SQD bounds |

## 9. Master extension — typewriter, printaxiom cone, evidence crate, polyglot crate

This section is the Master's extension of the Rust execution into the full Copy Machine. It is **specified, not yet executed end-to-end**.

## 10. Residual register (Master)

| Residual | What it is | Blocker |
|---|---|---|
| **P1-8** | arm64 cross-arch CI run against HEAD | CI/ops |
| **P1-9** | `sig` → image digest binding | Registry/ops |
| **ADR-0010 — registry push** | Local half closed: `docker.av` envelope + OCI manifest 魏-label written. Open half: registry push + `imagetools inspect` digest binding; `pirtm install --toolchain` pulls by digest pin (`@sha256:<hex>`), not mutable tag. | Registry/ops |
| **anchor_kappa fixed-point convention** | ADR-0005 implementation complete locally (15 tasks; 4+4+4+6 tests; offline build passes; code under `apps/.av/crates/`; `record.sh` at `scripts/record.sh`). Residual closed at the local level; CI and cross-arch evidence remain open (P1-8). | CI/ops (CI half) |
| **Terminology reconciliation** | Resolved: `uor-addr` κ-label ≠ `anchor_kappa` (ADR-0009 D2); `holo_hash` is the SLSA proof hash (ADR-0069). Remaining doc work is mechanical, not a decision. | Closed |
| **Schema oracle** | `.av` conformance is parser round-trip only | Tooling |
| **Attribution mode** | REA evidence is content-addressed, not signed — diagnostic-only decision recorded (§3.2); signing deferred | REA owner |
| **`/avmail/auth/verify` classification** | Client call target only; not a server route; not a gap (expected-surface list is inferred from client calls, not a declared contract) | Closed |
| **REA blind-spot limitation** | Listener/outbound ID-space join — `/health` proof; limitation line to add to REA docs | REA owner |
| **Compiled unit file** | `verify_and_lower_module` returns a struct printed to stdout | pirtm-adapters |
| **Catalog `"verified"` derivation** | catalog status is a manual mark | Tooling |
| **`HOLO_HASH_FILE` in CI** | attestation check not yet exercised | gate-decide owner |
| **Typewriter → printaxiom cone → kernel compile → crate** | specified (§9), not executed end-to-end | Tooling / pirtm-adapters |
| **Lockfile vs manifest** | `av.lock` pins `.av` inputs; `manifest.json` pins toolchain/env/artifacts | Documented (§4.1) |

## 11. What the blueprint does not establish

- **Not a proof of the source's truth** — the source is the human's intent; the Copy Machine copies it.
- **Not a proof of the anchor's semantic correctness** — the anchor's contract declares its scope; the copy machine verifies the binding, not the meaning.
- **Not cross-arch determinism** until the arm64 `diff -u` is recorded (P1-8).
- **Not the chain verdict** — `NOT_EVALUATED` is preserved.
- **Not that the copy machine is correct beyond the checks that run** — the checks are the evidence; the residual register is the boundary.
- **Not that a green gate means the source is right** — a green gate means the copy is bound and the checks passed.
- **Not a schema oracle** — parser round-trip is not independent schema validation (Layer 2).
- **Not a reconciliation of `.av` addressing terms** — resolved: `uor-addr` κ-label ≠ `anchor_kappa` (ADR-0009 D2); `holo_hash` is SLSA proof hash (ADR-0069).
- **Not that the typewriter / printaxiom cone / kernel-compile / crate path is executed** — §9 is specified, not executed end-to-end.
- **Not that the Rust CI matrix establishes cross-arch determinism** — the OS matrix is not an architecture matrix.
- **Not that ADR-0009 D2 was re-litigated here** — it is cited as decided; the Master does not reopen it.
- **Not that ADR-0004's `.kappa` output is registry-verified end-to-end** — the producer emits; the publication path is ADR-0009 Phase 3; the two are connected by name, not by a cited run.
- **Not that ADR-0010 is verified end-to-end** — the envelope and 魏-label are local artifacts; the registry push, `imagetools inspect` binding, and digest-pin install are not evidenced (P1-9). "Implemented locally" is not "distributed".
- **Not that offline builds are CI evidence** — `--offline` pass is a local build fact.
- **Not that every expected-surface route is served** — `/avmail/auth/verify` is a client-side call target only; 7 of 8 named routes are source-confirmed served.
- **Not that REA's candidate list is complete** — the listener/outbound ID-space join is a known blind spot (`/health` is the proof).
- **Not that attribution is signed** — attribution is content-addressed only (diagnostic-only decision, §3.2).

---

**Preserved line:**

> **Current-chain verdict: `NOT_EVALUATED`. This is not `Absent`, `Claimed`, `Witnessed`, or `Impassable`.**

REA pass attribution (closed): diagnostic-only — content-addressed integrity only, not signed, not cited by the chain's signed record.


---

## Open items (boundary)

- **P1-8** — arm64 cross-arch CI run; the amd64-vs-arm64 `manifest.json` `diff -u` is the determinism evidence. Not established.
- **ADR-0010** — implemented locally: `docker.av` envelope + OCI manifest 魏-label written; registry push and digest binding open (P1-9).

- **ADR-0002 closure** — "substantially implemented" via `evaluate_kuramoto`; end-to-end tri-state wiring not evidenced.
- **`.holo` hygiene scope** — note says no `.holo` in ADRs; roadmap Milestone 1.5 says "proven by `.holo` SLSA proof." Confirm scope or rename.
- **Token hygiene decision** — `prism/av/1`, `holo_hash`, `.holo` are load-bearing in the Blueprint; purge requires replacement terms not yet specified.
- **Attribution mode** — closed as diagnostic-only (§3.2). REA evidence is content-addressed, not signed; the `.av` chain's signed record does not cite it. Signing deferred pending a future cite decision.
- **REA blind-spot limitation** — add the candidate-only limitation line to REA's docs (`/health` is the proof).

**Current-chain verdict: `NOT_EVALUATED`.**
