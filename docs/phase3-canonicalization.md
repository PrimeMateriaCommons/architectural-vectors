# Phase 3 Canonicalization & Chain-of-Custody Specification

**Status:** Active (Phase 3)  
**Rustc Driver Policy:** `rust-main/` is an unbuilt `rustc` source checkout; Phase 3 first-pass MIR capture uses installed `rustc` (`1.100.1`) with `--rustc <path>` override for `rust-main` stage1.  
**Kernel Receipt Scope:** Capture-receipt consistency (`(MIR_sha256, source_sha256, flags, target_layout)` in receipt body; `receipt_sha256`, `uor-addr`, `anchor_kappa` in `mir.av/manifest.json`, no self-reference). `source ↔ MIR` faithfulness is named oracle **`SA-11`** (matching `guardrails/control-mapping-table.json`).

## 1. Field-Level Pins

- **MIR Level:** `rustc -C opt-level=2 --emit=mir` (optimized MIR; `uor-addr` is valid within the pinned `toolchain`).
- **`flags` Canonicalization:** Sorted list of compiler-behavior flags (`-C opt-level=2`, `-C codegen-units=1`, `--edition 2021`, etc.) with absolute paths stripped; `toolchain` recorded separately.
- **`target_layout`:** `target_triple` + `layout_sha256` + `layout_json` from `rustc --print target-layout`.
- **`source_sha256`:** Whole-file SHA-256 for single `.rs` files; `av_anchor.py` sorted `relpath:sha256` directory hash for multi-file crates.
- **`kernel_check`:** `"ok"` for capture-receipt consistency; `oracle: "SA-11"` documents the `source ↔ MIR` trust assumption.

## 2. Per-Stage Canonical I/O

| Stage | Input | Output | Canonical Rule |
|---|---|---|---|
| `av-scan` | OSCAL / `.tex` / crate source | Canonical JSON IR | RFC 8785 JCS (ASCII keys, sorted, `\n`) |
| `av-compile` | Source + flags + target layout | Optimized MIR + metadata | Fixed byte order, no timestamps, no abs paths |
| `av-gen` | MIR + `.av` envelope + Lean receipt | `.av` evidence crate + `mir.av/manifest.json` | JCS + `uor-addr` (`sha256:<64hex>`) |
| `av-sync` | `uor-addr` chain + Lean receipt | `kappa/` registry entry (`κ-label`) | Fail-closed: refuses `kappa/` unless chain + receipt validate |

## 3. Two-Host Re-Hash Criterion

Running the same input on two independent hosts (or two clean directories on a single host via `scripts/phase3-rehash.sh`) must produce identical `uor-addr` (`sha256:<64hex>`) for every stage output.
