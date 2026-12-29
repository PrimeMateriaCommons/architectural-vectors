#!/usr/bin/env bash
set -euo pipefail

AV_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ARCHI_ROOT="$(cd "${AV_ROOT}/../.." && pwd)"

SUBPROJECTS=(
  "${ARCHI_ROOT}/crates/kappa.av"
  "${ARCHI_ROOT}/apps/kappa-registry"
  "${ARCHI_ROOT}/apps/rea.av"
)

echo "[flake-gate] Checking flake.nix and flake.lock across subprojects..."
for dir in "${SUBPROJECTS[@]}"; do
  if [[ ! -f "${dir}/flake.nix" || ! -f "${dir}/flake.lock" ]]; then
    echo "[flake-gate] FAIL: missing flake.nix or flake.lock in ${dir}" >&2
    exit 1
  fi
  if grep -rnE "builtins\.(fetchurl|fetchGit|fetchTarball)" "${dir}/flake.nix" >/dev/null 2>&1; then
    echo "[flake-gate] FAIL: impure fetcher detected in ${dir}/flake.nix" >&2
    exit 1
  fi
done

ALLOW_NO_NIX="${1:-}"
if command -v nix >/dev/null 2>&1; then
  for dir in "${SUBPROJECTS[@]}"; do
    echo "[flake-gate] Running nix flake check --no-build in ${dir}..."
    (cd "${dir}" && nix flake check --all-systems --no-build)
  done
elif [[ "${ALLOW_NO_NIX}" == "--allow-no-nix" ]]; then
  echo "[flake-gate] WARN: nix binary not on PATH; static checks only (--allow-no-nix)."
else
  echo "[flake-gate] FAIL: nix binary not on PATH (pass --allow-no-nix to run static checks only)." >&2
  exit 1
fi

APP_MANIFESTS=(
  "${ARCHI_ROOT}/apps/av-adapters/Cargo.toml"
  "${ARCHI_ROOT}/apps/av-cli/Cargo.toml"
  "${ARCHI_ROOT}/apps/av-mcp/ui/package.json"
)

echo "[flake-gate] Checking non-flake app manifests (av-adapters, av-cli, av-mcp)..."
for manifest in "${APP_MANIFESTS[@]}"; do
  if [[ ! -f "${manifest}" ]]; then
    echo "[flake-gate] FAIL: missing manifest ${manifest}" >&2
    exit 1
  fi
done

echo "[flake-gate] PASS"
echo "FLAKE GATE PASS: 6/6 (3 flake subprojects + 3 app manifests)"
