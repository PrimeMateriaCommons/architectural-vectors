#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
python3 "$ROOT/guardrails/validate_mapping_table.py" "$ROOT/guardrails/control-mapping-table.json"
echo "ACCEPT: phase1 positive control (compliant mapping table accepted, exit 0)"
