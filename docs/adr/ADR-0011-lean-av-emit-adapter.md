# ADR-0011: `lean.av` Emit-Only Adapter & Cross-Language Canonical `.av` Receipts

- **Status:** Proposed
- **Date:** 2026-12-27
- **Deciders:** Architectural Vectors / Phase Mirror Governance
- **Relates to:** `PLAN_v1.0.md` (Phases 1, 3, 4), `docs/Kappa Schema Audit Solutions.md`, `ADR-0005` (`anchor_kappa`)

---

## 1. Context & Problem Statement

`.av` emission is currently Rust-only (`copy-machine/src/{tex.rs,bridge.rs,polyglot.rs}`). Lean 4 artifacts (`Phase2a/Spec.lean`, future Phase 1 guardrails) are anchored only via directory hashing in `.av/seed-manifest.json`, with plain-text axiom evidence (`docs/phase2a-axioms.txt`).

This creates three production-grade gaps:
1. **No schema-validated axiom receipts (Phase 1):** `#print axioms` evidence is unstructured text rather than a machine-verifiable `.av` receipt.
2. **No Phase 3 kernel receipt producer:** Phase 3 requires an `.av` envelope carrying the Lean 4 kernel verdict, `uor-addr`, and `anchor_kappa`.
3. **Untested cross-language canonicality:** `bridge.rs` defines canonical serialization (`to_canonical_bytes`), but no second language implementation verifies that `uor-addr` (`sha256:<64hex>`) is language-agnostic.

---

## 2. Decision

Implement an **emit-only** `lean.av` adapter (`Lean → .av`) in three parts, deferring `.av → Lean` ingestion to Phase 3:

1. **Schema-of-Record (`schemas/lean-proof-av.schema.json` v1.0.0):**
   - Schema ID: `archi-vectors/lean-proof/1`
   - Required fields: `schema`, `theorem`, `statement`, `axioms` (sorted), `toolchain`, `source_file`, `source_sha256`, `kernel_check` (`"ok"`), `dependencies` (sorted).
   - Follows the **Schema-Authoritative Model** (`docs/Kappa Schema Audit Solutions.md`): emitters and validators must conform strictly to the JSON Schema.

2. **Lean 4 Package (`library/LeanAv/`):**
   - Sibling to `library/KuramotoLean/`, pinned to `leanprover/lean4:v4.37.0`.
   - Defines `AvProofEnvelope` and uses `Lean.collectAxioms` (via Lean metaprogramming) to extract exact axiom dependencies directly from the kernel `Environment` rather than scraping `#print axioms` text.
   - Exposes `lean_av_emit` CLI emitting one canonical JSON envelope per named theorem (`.lean.av`).

3. **Python Anchor Wrapper (`scripts/lean_av_emit.py`):**
   - Invokes `lean_av_emit`, computes `sha256` (since Lean 4 stdlib lacks SHA-256), writes `.lean.av` files and `proofs.av/manifest.json`, and feeds `av_anchor.py`.

---

## 3. Industry Best Practices, Field Semantics & Invariants

- **JCS Alignment (Option a):** Adopt **RFC 8785 (JCS)** on **both** Lean (`Lean.Json`) and Rust (`bridge.rs`), restricting all schema field names to ASCII so UTF-16 code-unit order and UTF-8 `BTreeMap` order agree. Phase 0 determinism (`phase0-determinism.sh`) must be re-verified after updating `bridge.rs`.
- **Field Semantics (`archi-vectors/lean-proof/1`):**
  - `theorem`: fully-qualified module name (e.g., `Phase2a.locking_sound`).
  - `statement`: human-readable `Lean.Meta.ppExpr` rendering of the theorem type; verification relies on `theorem` resolving in the environment plus `source_sha256`.
  - `dependencies`: sorted list of **direct** imported module names read programmatically from `Lean.Environment` (`moduleData.imports`).
  - `source_sha256`: whole-file SHA-256 of the `.lean` source file (including `import` lines).
  - `toolchain`: derived at runtime from `lean-toolchain` / `Lean.versionString` (never hardcoded).
  - `kernel_check`: schema allows `{"ok", "sorry", "error"}`; the driver emits **only `"ok"`** (any non-`"ok"` verdict fails closed with `exit 1` and no file written).
- **`uor-addr` & `anchor_kappa` Placement:** Stored per-theorem in `proofs.av/manifest.json` (manifest-only, avoiding self-reference inside the envelope).
- **`collectAxioms` Normalization:** Strip any `_root_.` prefix, sort lexicographically, and **reject `sorryAx` specifically** (fail-closed `exit 1`) while allowing named Phase 1 oracles.
- **Output Layout, Project Layout & Schema Evolution:**
  - `tools/lean_av_emit/` is a separate Lake project importing `library/LeanAv/` and target proof modules (keeping `proofs/phase2a/` dependency-free).
  - `lean_av_emit` CLI accepts `<theorem-name>...` and `--module <ModuleName>`.
  - Emit `.lean.av` receipts to `apps/architectural-vectors/proofs.av/<theorem>.lean.av` + `proofs.av/manifest.json` (anchored in `av_anchor.py`). Bump `archi-vectors/lean-proof/1` to `/2` only on breaking changes.
- **Mandatory Test Suite:**
  1. **Cross-language round-trip:** Same fixture (including a non-ASCII `statement` value) serialized by Rust and Lean → identical `sha256` and mutual parseability.
  2. **Schema validation:** Emitted `.lean.av` validates against `schemas/lean-proof-av.schema.json`.
  3. **`sorryAx` negative control:** Emit `KuramotoLean.kuramoto_locking` (`Kuramoto.lean` line 35, `sorry`-backed) → `exit 1`, no `.lean.av` written.
  4. **Determinism:** Same theorem emitted twice → byte-identical output.
- **Explicit Non-Goals (Deferred to Phase 3):** `.av → Lean` goal ingestion and `MIR ↔ proof` correspondence.

---

## 4. Consequences

- **Positive:** Phase 1 `#print axioms` evidence and Phase 3 Lean kernel receipts become first-class, schema-validated, content-addressed `.av` artifacts.
- **Trade-off:** Introduces a deliberate two-language split (Lean extracts kernel axioms; Python computes `uor-addr` SHA-256) mitigated by the cross-language canonical round-trip test.
