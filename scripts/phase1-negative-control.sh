#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/bad-table.json" <<'JSON'
{
  "schema_version": "1.0",
  "draft": false,
  "targeted_controls_enumerated": true,
  "oracle_budget_max_ratio": 0.10,
  "controls": [
    {"control_id": "SA-11", "profile": "NIST-SP-800-53-Rev5-High", "disposition": "oracle", "rationale": "untrusted", "reviewer_signoff": "Reviewer"}
  ]
}
JSON

set +e
python3 "$ROOT/guardrails/validate_mapping_table.py" "$TMP/bad-table.json" >/dev/null 2>&1
rc=$?
set -e
if [[ "$rc" -ne 1 ]]; then
  echo "FAIL: phase1 negative control exited $rc (expected 1)" >&2
  exit 1
fi
echo "ACCEPT: phase1 negative control failed closed (exit 1, no kappa/ publication)"
