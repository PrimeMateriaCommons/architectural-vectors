# Flake AV Integration Plan — Production-Grade Baseline

**Scope:** `07_projects/05_systems/archi-vectors/` (`crates/kappa.av`, `apps/kappa-registry`, `apps/rea.av`)

**chain_verdict:** `NOT_EVALUATED` (preserved; no chain execution yet)

## Phase Dependency Graph
- `Phase 1` ← `Phase 0`
- `Phase 2` ← `Phase 0`
- `Phase 3` ← `Phase 1, Phase 2`
- `Phase 4` ← `Phase 3`
- `Phase 5` ← `Phase 0, Phase 1`

## Phases & Fail-Closed Completion Criteria

### Phase 0 — Foundation, Hygiene & Key Provisioning
- **Tasks:** Track all flake files in Git; pin `nixpkgs` to stable release; dedupe via `follows`; commit `flake.lock`; eliminate impure fetchers; wire `nixfmt`, `statix`, `deadnix` into `checks.<system>` and `.githooks/pre-commit`; provision dedicated Ed25519 Nix cache signing key (`nix-store --generate-binary-cache-key`, distinct from `av1:` name key, stored in `sops-nix`/`agenix`, never `/nix/store`).
- **Completion & Negative Tests:**
  - `nix flake check --all-systems --no-build` exits `0` | **Negative:** malformed `flake.nix` or untracked file exits non-zero.
  - Zero impure fetchers | **Negative:** `grep` for `builtins.fetchurl|builtins.fetchGit|builtins.fetchTarball` fails the gate.
  - Operator cache key provisioned | **Negative:** missing key secret or `accept-flake-config = true` with `trusted-users` fails config check.

### Phase 1 — Reproducibility & Supply-Chain Integrity
- **Tasks:** Cold-store reproducibility check for `packages.default`; pin builder toolchain; document binary-cache trust (`accept-flake-config = false`, explicit `trusted-public-keys`); gate `flake.lock` updates via PR + CI.
- **Completion & Negative Tests:**
  - Cold-store rebuilds match output paths | **Negative:** non-deterministic delta without named residual fails gate.

### Phase 2 — Testing & CI
- **Tasks:** Consolidate `checks.<system>`; author `nix/tests/*.test.nix` (`pkgs.testers.runNixOSTest` for `apps/kappa-registry` service, build+unit for `crates/kappa.av` and `apps/rea.av`); fast checks on PR, full VM tests on `main`; secret scanner in CI.
- **Completion & Negative Tests:**
  - All declared systems covered | **Negative:** unbuildable target without named residual in `residual-register` fails CI.
  - Secret scanner active | **Negative:** staged `.env` or private key fails CI.

### Phase 3 — SBOM & SLSA Provenance
- **Tasks:** Export CycloneDX 1.5 + SPDX 2.3 SBOMs per closure via `sbomnix`; target **SLSA L2** (hosted GitHub Actions builder) for standard releases and **SLSA L3** (hardened ephemeral VM + `laut` builder-attributed signing) for sovereign builds; run closure vulnerability scan.
- **Completion & Negative Tests:**
  - Scan failure blocks release | **Negative:** simulated scanner failure records `scanned: false` and exits non-zero.

### Phase 4 — Deployment, Rollback & Operations
- **Tasks:** Rollback drill (`nixos-rebuild switch --rollback`); risky changes gated by `nixos-rebuild test` + auto-rollback; canary → probe → tag; secrets via `sops-nix`/`agenix` in `/run/secrets` (never `/nix/store`).
- **Completion & Negative Tests:**
  - Secrets absent from `/nix/store` | **Negative:** store grep for secret material fails gate.
  - Never refresh `flake.lock`, channel, bootloader, and `stateVersion` in one commit | **Negative:** PR diff touching ≥2 of 4 fails gate.

### Phase 5 — Hardening, Governance & Sovereign Posture
- **Tasks:** Single audited mirror/intake for external inputs; sovereign devices trust **only** operator cache key (staged removal of `cache.nixos.org` after mirror seeding); residualize open items with named blocker + closure command.
- **Completion & Negative Tests:**
  - Operator cache only | **Negative:** `cache.nixos.org` present in sovereign `nix.settings.substituters` fails assertion.
  - Single intake point | **Negative:** flake input bypassing mirror fails gate.
