#!/usr/bin/env bash
# verify-clone.sh — gate: reproducible on fresh clone.
set -euo pipefail
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
git clone --depth 1 . "$TMP/clone" >/dev/null 2>&1 || { echo "HALT: clone failed"; exit 1; }
cd "$TMP/clone"
python3 scripts/av_anchor.py --verify >/dev/null 2>&1 || { echo "HALT: verify failed on fresh clone"; exit 1; }
echo "verify-clone: PASS"