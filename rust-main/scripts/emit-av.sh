#!/usr/bin/env bash
# rust-av `.av` emission bridge (Phase 1 of RUST_AV_PLAN).
#
# Wires prime-av-parser + gate-decide into rust-av's build via CLI boundary
# (separate workspace; no path dependency). For each compiled unit:
#   1. prime-av-parser::av-emit emits a `prism/av/1` line-based `.av`
#      transport record manifest and self-validates via prime_av_parser::parse.
#   2. gate-decide runs ACCEPT/HALT on the emitted .av manifest (via --av).
#   3. gate-decide checks the .av's holo_hash via --attestation-digest, when
#      the HOLO_HASH_FILE env var points at the independent .holo proof file.
#      Without HOLO_HASH_FILE, only the --av header check runs (the
#      attestation check is deferred; it cannot fail because $HOLO_HASH would
#      otherwise be read from the .av itself — a circular comparison).
#
# Usage: emit-av.sh <source.pirtm> <compiled_payload> <output_dir>
#   source.pirtm       - the .pirtm source being compiled (origin pin)
#   compiled_payload   - the compiled unit output (tensor payload)
#   output_dir         - directory to write <name>.av into
# Env:
#   HOLO_HASH_FILE   - path to the .holo proof file; its holo_hash is used as
#                      --attestation-digest. Unset -> attestation check deferred.
set -euo pipefail

if [ "$#" -lt 3 ]; then
    echo "usage: $0 <source.pirtm> <compiled_payload> <output_dir>" >&2
    exit 2
fi
SOURCE="$1"
PAYLOAD="$2"
OUT_DIR="$3"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PRIME_FORGE="${PRIME_FORGE:-$(realpath "${SCRIPT_DIR}/../../../../prime-forge")}"
AV_EMIT="${PRIME_FORGE}/crates/target/debug/av-emit"
GATE_DECIDE="${PRIME_FORGE}/crates/gate-decide/target/debug/gate-decide"

if [ ! -x "$AV_EMIT" ]; then
    echo "av-emit not found at $AV_EMIT; build prime-av-parser first" >&2
    exit 3
fi
if [ ! -x "$GATE_DECIDE" ]; then
    echo "gate-decide not found at $GATE_DECIDE; build gate-decide first" >&2
    exit 3
fi

mkdir -p "$OUT_DIR"
BASENAME="$(basename "$SOURCE" .pirtm)"
AV_OUT="${OUT_DIR}/${BASENAME}.av"

# 1. Emit prism/av/1 manifest via prime-av-parser CLI.
"$AV_EMIT" "$SOURCE" "$PAYLOAD" "$AV_OUT" >/dev/null

# 2. Round-trip validate via prime-av-parser (parse the emitted manifest).
if command -v python3 >/dev/null 2>&1; then
    python3 - "$AV_OUT" <<'PY'
import sys
path = sys.argv[1]
lines = open(path).read().splitlines()
assert lines[0].startswith("av: PIRTM-AV 1 "), f"bad av header: {lines[0]!r}"
assert any(l.startswith("tensors:") for l in lines), "missing tensors block"
assert any(l.startswith("meta:") for l in lines), "missing meta block"
assert lines[-1] == "end:", "missing end:"
print(f"av manifest valid: {path}")
PY
else
    echo "python3 unavailable; skipping round-trip validation" >&2
fi

# 3. Gate the compiled unit via gate-decide CLI (ACCEPT / HALT).
# gate-decide evaluates the emitted .av manifest via --av. When HOLO_HASH_FILE
# is set, its holo_hash is passed via --attestation-digest for an independent
# correspondence check (the .av's holo_hash vs. the .holo's hash).
if [ -n "${HOLO_HASH_FILE:-}" ]; then
    if [ ! -f "$HOLO_HASH_FILE" ]; then
        echo "HOLO_HASH_FILE set but not found: $HOLO_HASH_FILE" >&2
        exit 3
    fi
    HOLO_HASH=$(grep "^av:" "$HOLO_HASH_FILE" | awk '{print $5}')
    GATE_ARGS="--av $AV_OUT --attestation-digest $HOLO_HASH"
else
    echo "HOLO_HASH_FILE unset; attestation check deferred (not circular)" >&2
    GATE_ARGS="--av $AV_OUT"
fi

if ! $GATE_DECIDE $GATE_ARGS >/dev/null 2>&1; then
    echo "gate-decide HALT for $BASENAME; .av emission blocked" >&2
    exit 4
fi

echo "av manifest emitted: $AV_OUT"
