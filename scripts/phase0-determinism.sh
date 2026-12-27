#!/usr/bin/env bash
# Phase 0 exit criterion 4: byte-identical output across two clean builds.
# Usage: scripts/phase0-determinism.sh <input.tex>
set -euo pipefail

ROOT="${ARCHI_VECTORS_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
CM="$ROOT/copy-machine"
TEX="${1:?usage: phase0-determinism.sh <input.tex>}"

OUT1="$(mktemp -d)"
OUT2="$(mktemp -d)"
trap 'rm -rf "$OUT1" "$OUT2"' EXIT

run_once() {
  local out="$1"
  ( cd "$CM" && cargo run --offline --quiet -- phase0 "$TEX" --out "$out" )
}

run_once "$OUT1"
run_once "$OUT2"

tree_digest() {
  ( cd "$1" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum )
}

D1="$(tree_digest "$OUT1")"
D2="$(tree_digest "$OUT2")"

if [[ "$D1" != "$D2" ]]; then
  echo "HALT: phase0 determinism violation" >&2
  diff <(printf '%s\n' "$D1") <(printf '%s\n' "$D2") >&2 || true
  exit 1
fi
echo "ACCEPT: phase0 deterministic ($(printf '%s\n' "$D1" | wc -l) files)"
exit 0
