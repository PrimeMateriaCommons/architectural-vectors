#!/usr/bin/env bash
set -euo pipefail

# Minimal S0-level repository audit script for apps/.av
AV_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "Auditing ${AV_DIR}"
test -f "${AV_DIR}/keys/ml-dsa-87-public.pem"
test -f "${AV_DIR}/docs/FEDERATION-PROTOCOL.md"
echo "Audit checks passed."
