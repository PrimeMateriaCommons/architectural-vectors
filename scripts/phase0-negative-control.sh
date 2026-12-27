#!/usr/bin/env bash
# Phase 0 exit criterion 5: pipeline-level fail-closed on malformed .tex.
# Asserts exit code 1 (HALT) and no output published.
set -euo pipefail

ROOT="${ARCHI_VECTORS_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
CM="$ROOT/copy-machine"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

fail_closed() {
  local name="$1" tex="$2"
  local out="$TMP/out-$name"
  set +e
  ( cd "$CM" && cargo run --offline --quiet -- phase0 "$tex" --out "$out" ) >/dev/null 2>&1
  local rc=$?
  set -e
  if [[ $rc -ne 1 ]]; then
    echo "HALT: negative control '$name' exited $rc (expected 1)" >&2
    return 1
  fi
  if [[ -d "$out" && -n "$(ls -A "$out" 2>/dev/null || true)" ]]; then
    echo "HALT: negative control '$name' published output despite HALT" >&2
    return 1
  fi
  echo "ACCEPT: negative control '$name' failed closed (exit 1, no output)"
}

write_case() {
  local name="$1" body="$2"
  local p="$TMP/$name.tex"
  printf '%s' "$body" > "$p"
  printf '%s' "$p"
}

fail_closed empty-id      "$(write_case empty-id      $'#printaxiom\nstatement: x\n')"
fail_closed missing-stmt  "$(write_case missing-stmt  $'#printaxiom axiom_x\naxioms: propext\n')"
fail_closed dup-id        "$(write_case dup-id        $'#printaxiom axiom_a\nstatement: x\n#printaxiom axiom_a\nstatement: y\n')"
fail_closed bad-target    "$(write_case bad-target    $'#printaxiom axiom_a\nstatement: x\ntargets: cobol\n')"
fail_closed dup-axiom     "$(write_case dup-axiom     $'#printaxiom axiom_a\nstatement: x\naxioms: propext, propext\n')"
fail_closed unknown-field "$(write_case unknown-field $'#printaxiom axiom_a\nstatement: x\nbogus: y\n')"
fail_closed no-blocks     "$(write_case no-blocks     $'% nothing here\n')"

echo "ACCEPT: all 7 negative controls failed closed"
exit 0
