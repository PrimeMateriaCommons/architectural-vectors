# `rust-av` Transformation Plan (Polyglot `.av` Compiler)

## Objective

Transform `/run/media/multiplic/AGI/prismagi/mount/PIRTM/rust-av` from a standard Rust clone into an **`.av`-native polyglot compiler** that integrates `pirtm-adapters` and `rustc_codegen_pirtm` to emit verified `.av` artifacts (`prism/av/1`) alongside target binaries.

## Architecture

1. **Frontend & Codegen (`rust-av` + `rustc_codegen_pirtm`)**:
   - Hook `rustc_codegen_pirtm` into `rust-av` so every compilation unit emits both target IR and a canonical `prism/av/1` manifest.
2. **Polyglot Target Emission (`pirtm-adapters`)**:
   - Route compiled units through `/run/media/multiplic/AGI/prismagi/mount/PIRTM/pirtm-adapters` to generate polyglot bindings (Rust, Python, JS/TS, C, WASM).
3. **Locking & Gating (`av.lock` + `gate-decide`)**:
   - Pin inputs/outputs in `av.lock` via `prime-av-lockfile`.
   - Gate every build through `crates/gate-decide` (`ACCEPT` / `HALT`, ADR-0064).
4. **Cataloging (`artifacts.av/catalog.av`)**:
   - Register `rust-av` releases and polyglot outputs in `/run/media/multiplic/AGI/prismagi/mount/PIRTM/artifacts.av/catalog.av`.

## Phases

- **Phase 1**: Inventory `rust-av` workspace and wire `rustc_codegen_pirtm` + `prime-av-parser`.
- **Phase 2**: Integrate `pirtm-adapters` for polyglot target emission.
- **Phase 3**: Enforce `gate-decide` + `av.lock` in `rust-av` CI/CD and register in `artifacts.av/catalog.av`.
