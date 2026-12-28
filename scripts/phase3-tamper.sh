#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CM="$ROOT/copy-machine/Cargo.toml"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/sample.rs" <<'RS'
pub fn add(a: i32, b: i32) -> i32 { a + b }
RS

cargo run --quiet --offline --manifest-path "$CM" -- mir-capture "$TMP/sample.rs" --out "$TMP/base"
cargo run --quiet --offline --manifest-path "$CM" -- verify-mir "$TMP/base"

for target in target.mir target.mir.av manifest.json; do
  cp -r "$TMP/base" "$TMP/mut_$target"
  python3 -c "
p = '$TMP/mut_$target/$target'
b = bytearray(open(p, 'rb').read())
b[0] ^= 0x01
open(p, 'wb').write(b)
"
  set +e
  cargo run --quiet --offline --manifest-path "$CM" -- verify-mir "$TMP/mut_$target" >/dev/null 2>&1
  rc=$?
  set -e
  if [[ "$rc" -ne 1 ]] || [[ -d "$TMP/mut_$target/kappa" ]]; then
    echo "FAIL: tamper on $target exited $rc or published to kappa/" >&2
    exit 1
  fi
  echo "ACCEPT: tamper on '$target' failed closed (exit 1, no kappa/ publication)"
done
echo "ACCEPT: all 3 Phase 3 tamper controls failed closed"
