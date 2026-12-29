#!/usr/bin/env bash
# rust-av `.av` polyglot build orchestration (Phase 1 + 2 + 3 of RUST_AV_PLAN).
#
# Chains: .pirtm source -> av-emit (.av manifest) -> gate-decide (ACCEPT/HALT)
#         -> av-lock-pin (av.lock post-build pin) -> pirtm-core-verify
#         -> .polyglot output
#
# All crates live in separate workspaces; integration is via CLI boundary, no
# path dependencies.
#
# Usage: build-av.sh <source.pirtm> <compiled_payload> <descriptor.json> <output_dir>
set -euo pipefail

if [ "$#" -lt 4 ]; then
    echo "usage: $0 <source.pirtm> <compiled_payload> <descriptor.json> <output_dir>" >&2
    exit 2
fi

SOURCE="$1"
PAYLOAD="$2"
DESCRIPTOR="$3"
OUT_DIR="$4"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# Resolve workspace roots relative to script dir (works on all platforms)
PRIME_FORGE="${PRIME_FORGE:-$(realpath "${SCRIPT_DIR}/../../../../prime-forge")}"
PIRTM_ADAPTERS="${PIRTM_ADAPTERS:-$(realpath "${SCRIPT_DIR}/../../../../pirtm-adapters")}"
export PRIME_FORGE PIRTM_ADAPTERS

# Phase 1: emit .av manifest + gate-decide gating.
"$SCRIPT_DIR/emit-av.sh" "$SOURCE" "$PAYLOAD" "$OUT_DIR"

BASENAME="$(basename "$SOURCE" .pirtm)"
AV_MANIFEST="${OUT_DIR}/${BASENAME}.av"

# Phase 2.5: pin the release in av.lock via prime-av-lockfile.
"$SCRIPT_DIR/av-lock-pin.sh" "$AV_MANIFEST" "rust-av" "0.1.0" "rust-av" "${OUT_DIR}/av.lock"

# Phase 2: polyglot target generation via pirtm-adapters.
"$SCRIPT_DIR/polyglot-emit.sh" "$DESCRIPTOR" "$AV_MANIFEST" "$OUT_DIR"

echo "rust-av .av polyglot build complete: $OUT_DIR"
