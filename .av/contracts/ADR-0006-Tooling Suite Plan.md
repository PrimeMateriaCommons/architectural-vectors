# `.av` Tooling Suite Plan (Scanners, Compilers, Generators, Universal Ingestion)

**Claim class:** Target architecture / plan. Subordinate to `AV_COPY_MACHINE_BLUEPRINT.md` (Master). `av-scan`, `av-compile`, `av-gen`, and `av-sync` are planned unless a status line says otherwise. This document does not establish execution evidence or chain verdict. **Current-chain verdict: `NOT_EVALUATED`.**

## Vision

Every artifact produced or ingested in PIRTM—whether source code, formal proof, documentation, image, PDF, audio (`.mp3`), or video (`.mp4`)—**is intended to be** normalized into a deterministic, verifiable `.av` envelope (`prime/av/1`), pinned in `av.lock`, gated by `gate-decide`, and cataloged in [artifacts.av/catalog.av](../artifacts.av/catalog.av).

In Master terms (see `AV_COPY_MACHINE_BLUEPRINT.md` §1, §9):
- `av-scan` is the **typewriter** — the OCR / normalization front-end that emits the source of record.
- The **printaxiom-cone check** surfaces gaps during generation; a surfaced gap is a residual, not a pass.
- `av-compile` / `av-gen` feed the **Rust compile against the Lean 4 kernel**, producing an **evidence crate**.
- `av-sync` is the **AV-adapter packaging** stage that packages any polyglot composition into a **polyglot crate** the same way.

## Scope boundary (normative)

`av-scan` ingestion of PDF / image / audio / video does **not** violate the Copy Machine's “source-only” invariant (Master §2.7). The Copy Machine hashes `docs/adr/*.tex` sources and does not compile PDFs; `av-scan` is a separate ingestion path that emits **anchors**, not compiled artifacts.

## Tooling Roadmap

| Tool | Role | Inputs | Outputs | Governing ADR | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `av-scan` | Universal OCR & Media Scanner (Master: **typewriter**) | Any file (`.txt`, `.md`, `.pdf`, `.png`, `.mp3`, `.mp4`, `.rs`, `.lex.tex`) | Canonical `prism/av/1` envelope + extracted text/metadata + SHA-256/BLAKE3 | [ADR-0065](adr/ADR-0065-av-universal-ingestion-ocr-scanner.md) | Planned |
| `av-compile` | `.av` Compiler (feeds kernel compile) | `prism/av/1` + `av.toml` | LexLean 1.2 (`.lex.tex`), Rust (`rustc_codegen_pirtm` / `gate-decide`), `.prism/` | [ADR-0066](adr/ADR-0066-av-compiler-and-generator-pipeline.md) | Planned |
| `av-gen` | `.av` Polyglot & CI Generator | `prism/av/1` + `pirtm-adapters` | Polyglot bindings, `run_tests.py`, `run-tests.sh`, `.github/workflows/verify-test.yml`, `REPORT.md` | [ADR-0066](adr/ADR-0066-av-compiler-and-generator-pipeline.md) | Planned |
| `av-sync` | Packaging & Registry Sync (Master: **AV-adapter packaging**) | `av.toml`, `av.lock`, `prismpm`, `artifacts.av/catalog.av` | Updated `av.lock`, `.holo` packages, `uor-addr` κ-labels, `kappa-registry` entries | [ADR-0067](adr/ADR-0067-av-corpus-lock-and-registry-sync.md) | Planned |

## Execution Phases

1. **Phase 1 — Universal Ingestion (`av-scan`, the typewriter)**: Planned. Build the modality-agnostic scanner (text/AST, PDF/image OCR, `.mp3`/`.mp4` audio/video transcription & perceptual/byte hashing) emitting deterministic `prism/av/1` JSON. The printaxiom-cone check surfaces gaps during generation (Master §1.1, §9).
2. **Phase 2 — Compilation & Generation (`av-compile`, `av-gen`)**: Planned. Lower `prism/av/1` into LexLean 1.2 modules, Rust `gate-decide` evaluators, and `prime-kuramoto`-style test/benchmark/CI harnesses. Rust compiles the anchor against the Lean 4 kernel into a self-contained evidence crate (Master §9).
3. **Phase 3 — Corpus Lock & Registry (`av-sync`)**: Planned. Automate `av.toml` / `av.lock` updates, `uor-addr` content-addressing, and `artifacts.av/catalog.av` registration. AV adapters package any polyglot composition into a polyglot crate the same way (Master §9).

## Relation to the Master

- `av-scan` = **typewriter** (Master §1.1, §9).
- `av-compile` / `av-gen` feed the **kernel compile → evidence crate** stage (Master §9).
- `av-sync` = **AV-adapter packaging → polyglot crate** (Master §9).
- `av.lock` is distinct from `manifest.json` (Master §4.1).
- `uor-addr` κ-label is distinct from `anchor_kappa` unless an ADR equates them (Master §4.1).
- The Rust execution phases are inside the Master (§3, §8), not a peer plan.

## Does not establish

- Chain verdict (`NOT_EVALUATED` preserved).
- That any tool in this plan is executed — all four are **Planned**.
- Cross-arch determinism (amd64 vs arm64) — Master residual **P1-8**.
- Independent `.av` schema conformance — Master §8 Layer 2 / residual **Schema oracle**.
- That `anchor_kappa` = `uor-addr` κ-label — open question in Master §4.1.
