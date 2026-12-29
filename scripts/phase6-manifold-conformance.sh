#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ADAPTERS="$ROOT/av-adapters"
ROOT_REQ=("AGENTS.md" "VERIFICATION.md" "template-contract.json" "template.lock")

echo "=== Manifold Root Contract (uor/template-contract/2) ==="
for f in "${ROOT_REQ[@]}"; do
  if [ ! -e "$ADAPTERS/$f" ]; then
    echo "FAIL: missing root contract file $f"
    exit 1
  fi
done
schema=$(python3 -c "import json; print(json.load(open('$ADAPTERS/template-contract.json')).get('schema',''))")
if [ "$schema" != "uor/template-contract/2" ]; then
  echo "FAIL: root template-contract.json schema=$schema (expected uor/template-contract/2)"
  exit 1
fi
echo "OK: root contract $schema verified"

echo "=== Per-Adapter Inventory ==="
count=0
for dir in "$ADAPTERS"/*.av; do
  [ -d "$dir" ] || continue
  name="$(basename "$dir")"
  count=$((count + 1))
  echo "OK  $name"
done
echo "---"
echo "Summary: root_contract=ok adapters=$count"
