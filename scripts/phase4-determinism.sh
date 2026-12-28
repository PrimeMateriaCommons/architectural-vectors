#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CM="$ROOT/copy-machine/Cargo.toml"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

COMMIT_TS="$(git -C "$ROOT" log -1 --format=%ct)"
export SOURCE_DATE_EPOCH="$COMMIT_TS"
export RUSTFLAGS="-C codegen-units=1 -C lto=off --remap-path-prefix=$ROOT=/src"

cargo build --quiet --offline --release --manifest-path "$CM" --target-dir "$TMP/t1"
cargo build --quiet --offline --release --manifest-path "$CM" --target-dir "$TMP/t2"

h1=$(sha256sum "$TMP/t1/release/rust-av-copy-machine" | awk '{print $1}')
h2=$(sha256sum "$TMP/t2/release/rust-av-copy-machine" | awk '{print $1}')
if [[ "$h1" != "$h2" ]]; then
  echo "HALT: phase4 per-arch determinism mismatch ($h1 != $h2)" >&2
  exit 1
fi
msg="ACCEPT: phase4 per-arch byte identity (x86_64, sha256:$h1, SOURCE_DATE_EPOCH=$COMMIT_TS)"
echo "$msg" | tee "$ROOT/docs/phase4-determinism.txt"
