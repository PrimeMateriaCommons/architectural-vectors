#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CM="$ROOT/copy-machine/Cargo.toml"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/sample.rs" <<'RS'
#![no_std]
pub fn add(a: i32, b: i32) -> i32 { a + b }
RS

cargo run --quiet --offline --manifest-path "$CM" -- mir-capture "$TMP/sample.rs" --out "$TMP/out1" "$@"
cargo run --quiet --offline --manifest-path "$CM" -- mir-capture "$TMP/sample.rs" --out "$TMP/out2" "$@"

h1=$(sha256sum "$TMP/out1/target.mir.av" | awk '{print $1}')
h2=$(sha256sum "$TMP/out2/target.mir.av" | awk '{print $1}')
if [[ "$h1" != "$h2" ]]; then
  echo "HALT: phase3 rehash mismatch ($h1 != $h2)" >&2
  exit 1
fi
msg="ACCEPT: phase3 rehash deterministic (sha256:$h1)"
echo "$msg" | tee "$ROOT/docs/phase3-rehash.txt"
