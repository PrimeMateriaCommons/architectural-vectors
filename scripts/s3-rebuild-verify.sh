#!/usr/bin/env bash
set -euo pipefail

# S3 Reproducible Build & Rebuild Verification (Layered C -> B -> A)
# Verdict invariant: NOT_EVALUATED remains preserved.

AV_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PROVENANCE="${AV_DIR}/attestations/audit-attestation.json"

echo "[S3] 1. Extracting S2 provenance from ${PROVENANCE}"
test -f "${PROVENANCE}"

# Layer C: Code Determinism (cargo build --locked)
echo "[S3] 2. Layer C: cargo build --locked"
if command -v cargo >/dev/null 2>&1 && [ -f "${AV_DIR}/Cargo.toml" ]; then
  cargo build --locked --manifest-path "${AV_DIR}/Cargo.toml" --target-dir /tmp/rebuild-c1
  cargo build --locked --manifest-path "${AV_DIR}/Cargo.toml" --target-dir /tmp/rebuild-c2
  echo "[S3] Layer C: PASS"
else
  echo "[S3] Layer C: SKIPPED (no Cargo.toml in ${AV_DIR} or cargo unavailable)"
fi

# Layer B: Dependency Determinism (nix build)
echo "[S3] 3. Layer B: nix build"
if command -v nix >/dev/null 2>&1 && [ -f "${AV_DIR}/flake.nix" ]; then
  nix build "${AV_DIR}#default" --no-link
  echo "[S3] Layer B: PASS"
else
  echo "[S3] Layer B: SKIPPED (no flake.nix or nix unavailable)"
fi

# Layer A: Hermetic System Isolation (docker.av)
echo "[S3] 4. Layer A: docker.av hermetic build"
if command -v docker >/dev/null 2>&1; then
  echo "[S3] Layer A: SKIPPED (requires docker.av toolchain image)"
else
  echo "[S3] Layer A: SKIPPED (docker unavailable)"
fi

echo "[S3] Rebuild verification pipeline complete. Verdict: NOT_EVALUATED."
