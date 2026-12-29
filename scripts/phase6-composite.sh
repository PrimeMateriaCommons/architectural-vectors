#!/usr/bin/env bash
# Phase 6 criterion M0 — polyglot composite against polyglot.rs (Rust/Python/JS).
#
# Asserts:
#   1. phase0 emits a polyglot tree for examples/phase0/axiom_assoc.tex
#   2. Per-language build/run succeeds (Rust: cargo test --offline; Python: import; JS: require)
#   3. Cross-language: AXIOM_ID, STATEMENT, AXIOMS identical across all three
#   4. Composite manifest: per-language uor_addr (JCS [{path,sha256}] sorted by path)
#      + composite_uor_addr (JCS [{lang,uor_addr}] sorted by lang)
#   5. Negative control 1 (build failure): break python syntax → cross-check exits 1
#   6. Negative control 2 (semantic mismatch): corrupt JS STATEMENT → cross-check exits 1
#   7. Determinism: two clean runs → identical composite_uor_addr
set -euo pipefail

ROOT="${ARCHI_VECTORS_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
CM="$ROOT/copy-machine"
TEX="${1:-$ROOT/examples/phase0/axiom_assoc.tex}"

die() { echo "HALT: $*" >&2; exit 1; }
say() { echo "$*"; }

read_expected_from_av() {
  local avfile="$1"
  python3 - "$avfile" <<'PY'
import json, sys
with open(sys.argv[1], 'rb') as f:
    d = json.load(f)
print(d["axiom_id"]); print(d["statement"]); print(json.dumps(d["axioms"]))
PY
}

composite_manifest() {
  local axiom_root="$1"
  python3 - "$axiom_root" <<'PY'
import hashlib, json, os, sys
root = sys.argv[1]

def canon_sha256(items):
    s = json.dumps(items, sort_keys=True, separators=(',', ':'), ensure_ascii=False)
    return hashlib.sha256(s.encode('utf-8')).hexdigest()

def lang_uor_addr(lang_dir):
    entries = []
    for dp, _, fs in os.walk(lang_dir):
        for f in fs:
            p = os.path.join(dp, f)
            entries.append({"path": os.path.relpath(p, lang_dir),
                            "sha256": hashlib.sha256(open(p,'rb').read()).hexdigest()})
    entries.sort(key=lambda e: e["path"])
    return canon_sha256(entries)

langs = ["js", "python", "rust"]
per_lang = {}
for l in langs:
    d = os.path.join(root, l)
    if not os.path.isdir(d):
        print(f"missing language dir: {d}", file=sys.stderr); sys.exit(1)
    per_lang[l] = lang_uor_addr(d)

composite = [{"lang": l, "uor_addr": per_lang[l]} for l in sorted(per_lang)]
composite_addr = canon_sha256(composite)

manifest = {
    "schema": "av/polyglot/composite/1",
    "per_language": per_lang,
    "sorted_composite": composite,
    "composite_uor_addr": composite_addr,
}
out = os.path.join(root, "composite.manifest.json")
with open(out, 'w') as f:
    json.dump(manifest, f, sort_keys=True, separators=(',', ':'), ensure_ascii=False)
    f.write('\n')
print(composite_addr)
PY
}

check_rust() {
  local dir="$1"
  ( cd "$dir" && cargo test --offline --quiet ) || return 1
}

check_python() {
  local axiom_root="$1" axiom_id="$2"
  python3 -c "
import sys; sys.path.insert(0, '$axiom_root/python')
import ${axiom_id}_pb as m
assert m.proposition() == m.STATEMENT
assert m.AXIOM_ID and m.AXIOMS
"
}

check_js() {
  local dir="$1"
  node -e "
const m = require('$dir/js');
if (!m.AXIOM_ID || !m.STATEMENT || !m.AXIOMS || !m.proposition) process.exit(1);
if (m.proposition() !== m.STATEMENT) process.exit(1);
"
}

extract_rust() {
  local dir="$1"
  python3 - "$dir/src/lib.rs" <<'PY'
import re, sys, json
src = open(sys.argv[1]).read()
g = lambda pat: (re.search(pat, src) or [None, None])[1]
axiom_id  = g(r'pub const AXIOM_ID: &str = "([^"]*)"')
statement = g(r'pub const STATEMENT: &str = "((?:\\.|[^"])*)"')
statement = statement.replace('\\"', '"').replace('\\\\', '\\').replace('\\n', '\n').replace('\\t', '\t')
am = re.search(r'pub const AXIOMS: &\[&str\] = &\[([^\]]*)\]', src)
axioms = [a.strip().strip('"') for a in am.group(1).split(',') if a.strip()]
print(json.dumps({"AXIOM_ID": axiom_id, "STATEMENT": statement, "AXIOMS": axioms}))
PY
}

extract_python() {
  local axiom_root="$1" axiom_id="$2"
  python3 -c "
import sys, json; sys.path.insert(0, '$axiom_root/python')
import ${axiom_id}_pb as m
print(json.dumps({'AXIOM_ID': m.AXIOM_ID, 'STATEMENT': m.STATEMENT, 'AXIOMS': list(m.AXIOMS)}))
"
}

extract_js() {
  local dir="$1"
  node -e "
const m = require('$dir/js');
console.log(JSON.stringify({AXIOM_ID: m.AXIOM_ID, STATEMENT: m.STATEMENT, AXIOMS: m.AXIOMS.slice()}));
"
}

run_composite() {
  local out="$1"
  rm -rf "$out"; mkdir -p "$out"

  ( cd "$CM" && cargo run --offline --quiet -- phase0 "$TEX" --out "$out" )
  local axiom_root="$out/axiom_assoc"
  [[ -d "$axiom_root" ]] || die "phase0 did not emit $axiom_root"

  local composite_addr
  composite_addr=$(composite_manifest "$axiom_root")
  say "composite_uor_addr=$composite_addr"

  mapfile -t expected < <(read_expected_from_av "$axiom_root/.av/proposition.av")
  local exp_id="${expected[0]}" exp_stmt="${expected[1]}"
  say "expected: id=$exp_id"

  check_rust "$axiom_root/rust"       || die "rust check failed"
  check_python "$axiom_root" "$exp_id" || die "python check failed"
  check_js "$axiom_root"              || die "js check failed"

  local rust_j py_j js_j
  rust_j=$(extract_rust "$axiom_root/rust")
  py_j=$(extract_python "$axiom_root" "$exp_id")
  js_j=$(extract_js "$axiom_root")

  python3 - <<PY
import json, sys
rust = json.loads(r'''$rust_j'''); py = json.loads(r'''$py_j'''); js = json.loads(r'''$js_j''')
for k in ("AXIOM_ID", "STATEMENT", "AXIOMS"):
    if not (rust[k] == py[k] == js[k]):
        print(f"cross-language mismatch on {k}: rust={rust[k]!r} py={py[k]!r} js={js[k]!r}", file=sys.stderr)
        sys.exit(1)
PY
  say "ACCEPT: cross-language equality"

  echo "$composite_addr"
}

neg_ctrl_build() {
  local out; out=$(mktemp -d)
  ( cd "$CM" && cargo run --offline --quiet -- phase0 "$TEX" --out "$out" )
  echo 'syntax error {{{' >> "$out/axiom_assoc/python/axiom_assoc_pb/__init__.py"
  if check_python "$out/axiom_assoc" axiom_assoc >/dev/null 2>&1; then
    die "neg_ctrl_build: broken python passed"
  fi
  rm -rf "$out"
  say "ACCEPT: neg_ctrl_build failed closed"
}

neg_ctrl_semantic() {
  local out; out=$(mktemp -d)
  ( cd "$CM" && cargo run --offline --quiet -- phase0 "$TEX" --out "$out" )
  sed -i 's/const STATEMENT = ".*";/const STATEMENT = "CORRUPTED";/' \
      "$out/axiom_assoc/js/index.js"
  local rust_j py_j js_j
  rust_j=$(extract_rust "$out/axiom_assoc/rust")
  py_j=$(extract_python "$out/axiom_assoc" axiom_assoc)
  js_j=$(extract_js "$out/axiom_assoc")
  set +e
  python3 - <<PY
import json, sys
rust = json.loads(r'''$rust_j'''); py = json.loads(r'''$py_j'''); js = json.loads(r'''$js_j''')
for k in ("AXIOM_ID", "STATEMENT", "AXIOMS"):
    if not (rust[k] == py[k] == js[k]): sys.exit(1)
sys.exit(0)
PY
  local rc=$?
  set -e
  rm -rf "$out"
  [[ $rc -eq 1 ]] || die "neg_ctrl_semantic: cross-language check did not fail (got $rc)"
  say "ACCEPT: neg_ctrl_semantic failed closed (cross-language check exit 1)"
}

check_c() {
  local dir="$1"
  cc -fsyntax-only -I "$dir/c/include" "$dir/c/src/$(basename "$dir"/c/src/*.c)" >/dev/null 2>&1 || return 1
}

check_wasm() {
  local dir="$1"
  wasm-tools validate "$dir/wasm"/*.wat >/dev/null 2>&1 || return 1
}

check_go() {
  local dir="$1"
  ( cd "$dir/go" && go vet ./... >/dev/null 2>&1 )
}

check_ts() {
  local dir="$1"
  local tsc
  tsc=$(command -v tsc || echo "$dir/ts/node_modules/.bin/tsc")
  ( cd "$dir/ts" && "$tsc" --noEmit --strict --allowJs index.js index.d.ts >/dev/null 2>&1 )
}

check_json() {
  local dir="$1"
  python3 -m json.tool "$dir/data"/*.json >/dev/null 2>&1
}

check_tex() {
  local dir="$1"
  grep -q '\\documentclass{article}' "$dir/tex"/*.tex >/dev/null 2>&1 || return 1
}

check_m45() {
  local dir="$1"
  check_c "$dir"   || { echo "c check failed" >&2; return 1; }
  check_wasm "$dir" || { echo "wasm check failed" >&2; return 1; }
  check_go "$dir"  || { echo "go check failed" >&2; return 1; }
  check_ts "$dir"  || { echo "ts check failed" >&2; return 1; }
  check_json "$dir"|| { echo "json check failed" >&2; return 1; }
  check_tex "$dir" || { echo "tex check failed" >&2; return 1; }
  say "ACCEPT: m45 per-language build checks (cc -fsyntax-only, wasm-tools validate, go vet, tsc --noEmit, json.tool, tex structural)"
}

determinism() {
  local o1 o2 a1 a2
  o1=$(mktemp -d); o2=$(mktemp -d)
  a1=$(run_composite "$o1" | tail -1)
  a2=$(run_composite "$o2" | tail -1)
  rm -rf "$o1" "$o2"
  [[ "$a1" == "$a2" ]] || die "determinism: $a1 != $a2"
  say "ACCEPT: determinism (composite_uor_addr=$a1)"
}

TMP=$(mktemp -d)
ADDR=$(run_composite "$TMP" | tail -1)
rm -rf "$TMP"
say "ACCEPT: phase6 composite M0 (composite_uor_addr=$ADDR)"

# M4/M5: extra-language composite with c/wasm/go/ts/json/tex targets
EXTRA_TEX="${M45_TEX:-$ROOT/examples/phase0/axiom_assoc_m45.tex}"
if [[ -f "$EXTRA_TEX" ]]; then
  EMIT=$(mktemp -d)
  ( cd "$CM" && cargo run --offline --quiet -- phase0 "$EXTRA_TEX" --out "$EMIT" ) || die "M45: phase0 emit failed"
  ROOT_AX="$EMIT/axiom_assoc"
  [[ -d "$ROOT_AX" ]] || die "M45: phase0 did not emit axiom_assoc"
  check_m45 "$ROOT_AX" || die "M45: per-language build checks failed"
  python3 "$ROOT/scripts/composite_m45_crosslang.py" "$ROOT_AX" || die "M45: cross-language equality failed"
  say "ACCEPT: m45 cross-language equality"
  rm -rf "$EMIT"
else
  say "SKIP: m45 fixture not present at $EXTRA_TEX"
fi

neg_ctrl_build
neg_ctrl_semantic
determinism
say "ACCEPT: phase6-composite passed"
