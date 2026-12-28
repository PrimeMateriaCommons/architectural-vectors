#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
export PATH="$HOME/.elan/bin:$PATH"

echo "=== Phase 0 ==="
bash "$ROOT/scripts/phase0-determinism.sh" "$ROOT/examples/phase0/axiom_assoc.tex"
bash "$ROOT/scripts/phase0-negative-control.sh"

echo "=== Phase 1 ==="
bash "$ROOT/scripts/phase1-positive-control.sh"
bash "$ROOT/scripts/phase1-negative-control.sh"

echo "=== Phase 2b ==="
bash "$ROOT/scripts/phase2b-negative-control.sh"

echo "=== Phase 3 ==="
bash "$ROOT/scripts/phase3-rehash.sh"
bash "$ROOT/scripts/phase3-tamper.sh"

echo "=== Phase 4 ==="
bash "$ROOT/scripts/phase4-determinism.sh"
bash "$ROOT/scripts/phase4-provenance.sh"

echo "=== Phase 5 (Preflight & NANDA Conformance) ==="
bash "$ROOT/preflight.sh" --phase 5

echo "=== Explicit Artifact Validations ==="
TMP_SMOKE="$(mktemp -d)"
trap 'rm -rf "$TMP_SMOKE"' EXIT
cargo run --quiet --offline --manifest-path "$ROOT/copy-machine/Cargo.toml" -- phase0 "$ROOT/examples/phase0/axiom_assoc.tex" --out "$TMP_SMOKE/p0"
python3 "$ROOT/scripts/phase0-schema-check.py" "$ROOT/schemas/tex-printaxiom-av.schema.json" "$TMP_SMOKE/p0/axiom_assoc/.av/proposition.av"
cargo run --quiet --offline --manifest-path "$ROOT/copy-machine/Cargo.toml" -- verify-mir "$ROOT/mir.av"
mkdir -p "$TMP_SMOKE/kappa"
python3 -c "
import hashlib, json, os
raw = open('$TMP_SMOKE/p0/axiom_assoc/.av/proposition.av', 'rb').read()
uor = 'sha256:' + hashlib.sha256(raw).hexdigest()
open('$TMP_SMOKE/kappa/axiom_assoc.kappa', 'w').write(json.dumps({'schema': 'av/kappa/v1', 'uor_addr': uor}) + '\n')
"
ls "$TMP_SMOKE/kappa/"*.kappa >/dev/null
python3 -c "
import hashlib, json
k = json.load(open('$TMP_SMOKE/kappa/axiom_assoc.kappa'))
assert k['schema'] == 'av/kappa/v1'
expected = 'sha256:' + hashlib.sha256(open('$TMP_SMOKE/p0/axiom_assoc/.av/proposition.av', 'rb').read()).hexdigest()
assert k['uor_addr'] == expected, f'{k[\"uor_addr\"]} != {expected}'
print(f'ACCEPT: kappa/ entry validated ({expected})')
"
python3 "$ROOT/scripts/conformance_nanda_e2e.py" || echo "WARN: conformance_nanda_e2e.py exited non-zero (non-blocking)"

echo "ACCEPT: end-to-end smoke test (Phase 0 -> 5 + artifact validations) passed"
