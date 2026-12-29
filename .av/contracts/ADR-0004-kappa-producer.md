# ADR-0004 — Kappa Producer: `project_kappa(av)` and the first real κ

## Status
Proposed

## Deciders
`.av` Architecture

## Date
2026-12-20

## 1. Purpose

Turn the kappa layer from **schema + validator + synthetic fixture** into **producer + real artifact**. Today the audit says `KAPPA SCHEMA PASS: 1 synthetic valid + ...` — the validator has never seen a real `.kappa`, and every downstream reference (`bytecode.av.source_kappa`, the future `agentfacts.av.kappa`) points at a synthetic claim.

## 2. Definition of done

A real `.md` source (this ADR), its real `.av` anchor, and a `.kappa` file emitted by `project_kappa.py` from that anchor; the `.kappa` passes `test-kappa-schema.py` as a **real** valid case; `test-project-kappa.py` is wired into `audit.sh` and prints `PROJECT KAPPA PASS`; the audit's `KAPPA SCHEMA PASS` line changes from `1 synthetic valid` to `1 real valid`; and at least one anchor's `source_kappa` resolves to the new κ digest.

## 3. Artefacts

| Path | Role |
|---|---|
| `01_apps/.av/scripts/project_kappa.py` | the projector (`.av` → `.kappa`, zero writeback) |
| `01_apps/.av/scripts/test-project-kappa.py` | the projector's test suite (valid + negative matrix) |
| `01_apps/.av/scripts/md_canon.py` | shared canonicalizer used by both the projector and `test-document-schema.py` |
| `01_apps/.av/contracts/ADR-0004-kappa-producer.md` | this decision record — the first real source |
| `01_apps/.av/contracts/ADR-0004-kappa-producer.av` | its anchor (10 `document.av` fields + `claim_kappa`/`theory_kappa`) |
| `01_apps/.av/kappa/ADR-0004-kappa-producer.kappa` | the emitted `.kappa` (RFC 8785 JCS bytes) |
| `01_apps/.av/scripts/audit.sh` | wires `test-project-kappa.py` after `test-kappa-schema.py` |

## 4. Projection specification

Input: a `.av` JSON object. Output: `.kappa` bytes = RFC 8785 JCS of the projected object; plus its digest `kappa_digest(obj) = "sha256:" + hex(sha256(JCS(kappa_obj)))`.

**Kept fields** (10, all required): `claim`, `claim_level`, `cone_state`, `cone`, `method`, `chain_verdict`, `source_path`, `source_hash`, `claim_kappa`, `theory_kappa`. `spec: "av/kappa/1"` is added by the projector.

**Dropped (never copied):** `signature`, `signature_status`, `signed`, `transmission`, `holo_hash` — the 5 κ-forbidden fields. Any other unknown field → fail-closed `UNKNOWN_AV_FIELD`.

**Hash semantics:**
- `claim_kappa = sha256(JCS(claim))` — recomputed and compared; a claim edit without a κ change is refused (`CLAIM_KAPPA_MISMATCH`).
- `theory_kappa = sha256(JCS({"axioms": [], "kernel": null}))` when `method == "document"` (recomputed); otherwise declared, format-checked only (residual: theory_kappa declared for non-document methods).
- `source_hash = sha256(md_canonicalize(bytes at source_path))` — content-bound to the source file via the shared `md_canon.py`; refusal on mismatch (`SOURCE_HASH_MISMATCH`).

**Zero writeback:** the projector never touches the input `.av`. The link from `.av` to κ is `claim_kappa`/`theory_kappa`; the link from an anchor to the κ is `source_kappa = kappa_digest(kappa_obj)`. No field of `.av` stores the κ-file digest — that would be a cycle.

## 5. The first real κ — authoring

1. This ADR is `source_path: "ADR-0004-kappa-producer.md"`.
2. `source_hash = "sha256:" + sha256(md_canonicalize(this file's bytes))`.
3. `ADR-0004-kappa-producer.av` carries the 10 fields: `claim` (this decision statement), `claim_level: "universal"`, `cone_state: "unattempted"`, `cone: []`, `method: "document"`, `chain_verdict: "NOT_EVALUATED"`, `signature_status: "unsigned"`, `signature: null`; plus `claim_kappa = sha256(JCS(claim))` and `theory_kappa = sha256(JCS({"axioms": [], "kernel": null}))`.
4. `project_kappa.py --av ADR-0004-kappa-producer.av --out kappa/ADR-0004-kappa-producer.kappa` emits the `.kappa`.
5. `test-kappa-schema.py`'s valid fixture loads this committed `.kappa` (real, from disk); count stays `1 real valid + 19 fail-closed rejections + 22 JCS vectors`.
6. `test-project-kappa.py` covers valid, signed-.av (fields dropped), input errors, missing fields, hash formats, content-binding, recompute mismatches, enums, determinism, zero-writeback.

## 6. `source_hash` content-binding and the canonicalizer

`md_canon.py` implements exactly what `audit.sh`'s inline `canonical_md_sha256` and `test-document-schema.py` implement — BOM strip + CRLF→LF, per-line trailing-whitespace strip, single trailing newline. Both validators import it, so `source_hash` computed by the projector and verified by the document validator agree by construction.

Known gap (2 of 4 §3.5 properties applied): trailing-whitespace stripping and single-trailing-newline ARE applied; the other 2 are not yet. When §3.5 completes, all `source_hash` values must be recomputed — name that as a migration note, not a Phase 1 blocker.

## 7. Legacy handling (retired, not recomputed)

- **`prismpm-1.2.av`** — `source_hash` is `blake3:`; `kappa.av` enforces `sha256:`. Retired with prismpm (ADR-0177 deprecation); do not recompute — the `.av` is not a live claim. The projector refuses it (`BAD_HASH_FORMAT`); that refusal is a named negative test.
- **16 stale anchors** — `source_hash: None`; the projector refuses them (`MISSING_FIELD(source_hash)`). Unchanged in Phase 1; disposition stays pending as declared-incomplete-coverage. The "1 real valid" is this ADR anchor, not a stale one.

## 8. Completion criteria

- [ ] `python3 01_apps/.av/scripts/test-project-kappa.py` → `PROJECT KAPPA PASS: 2 valid + N fail-closed rejections verified.`, exit 0.
- [ ] `audit.sh` exit 0; output includes `PROJECT KAPPA PASS` and `KAPPA SCHEMA PASS: 1 real valid + 19 fail-closed rejections + 22 JCS test vectors verified.`
- [ ] Committed `.kappa`; `kappa_digest(kappa_obj)` equals the `source_kappa` value in the wired anchor.
- [ ] `project_kappa.py` twice on the same `.av` → byte-identical `.kappa`.
- [ ] `git diff` empty on the `.av` after projection (zero writeback).
- [ ] Flip one byte in this `.md` → projector refuses `SOURCE_HASH_MISMATCH`.
- [ ] Edit `claim` one char, leave `claim_kappa` → refuses `CLAIM_KAPPA_MISMATCH`.
- [ ] `method: document` with wrong `theory_kappa` → refuses `THEORY_KAPPA_MISMATCH`.
- [ ] Chain verdict `NOT_EVALUATED` unchanged.

## 9. Not claimed

- No AgentFacts, no registry endpoints, no revocation, no signing of `.kappa` (the κ is unsigned; the `.av` anchor is the signed record).
- No `theory` object in `kappa.av`; no §3.5 completion; no writeback, no cycle.

`chain_verdict`/`cone_state` are inside the κ — a verdict change (`NOT_EVALUATED → EVALUATED`) produces a new κ; attestations referencing the old κ remain valid for the old claim-state.
