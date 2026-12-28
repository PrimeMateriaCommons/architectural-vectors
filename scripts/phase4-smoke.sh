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

echo "=== Phase 5 (Preflight) ==="
bash "$ROOT/preflight.sh" --phase 5

echo "ACCEPT: end-to-end smoke test (Phase 0 -> 5) passed"
