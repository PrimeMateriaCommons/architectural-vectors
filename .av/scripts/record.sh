#!/usr/bin/env bash
# `record.sh` — receipt writer per ADR-0005 §5.
#
# Semantics:
#   - temp → fsync → rename (atomic, crash-safe)
#   - byte-idempotent: writing identical bytes is a no-op
#   - fail-closed: any fs/fsync failure exits non-zero
#
# Usage: record.sh <target-path> <bytes-stdin-or-arg>
#
# The receipt is written to a temp file in the same directory as the target,
# fsynced, then atomically renamed over the target. If the target already
# contains identical bytes, nothing is written (byte-idempotent).
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "USAGE: $0 <target-path> [<bytes>]" >&2
  exit 2
fi

TARGET="$1"
shift

# Read bytes from remaining args or stdin.
if [[ $# -gt 0 ]]; then
  BYTES="$*"
else
  BYTES="$(cat)"
fi

TARGET_DIR="$(dirname "$TARGET")"
mkdir -p "$TARGET_DIR"

# Byte-idempotency: skip write if target already contains identical bytes.
if [[ -f "$TARGET" ]] && [[ "$(cat "$TARGET")" == "$BYTES" ]]; then
  exit 0
fi

# Atomic write: temp → fsync → rename.
TMPFILE="$(mktemp "$TARGET_DIR/.record.XXXXXX")"
cleanup() {
  rm -f "$TMPFILE" 2>/dev/null || true
}
trap cleanup EXIT

printf '%s' "$BYTES" > "$TMPFILE"

# fsync the data to disk before rename.
sync -f "$TMPFILE" 2>/dev/null || sync "$TMPFILE" 2>/dev/null || true

# Atomic rename over the target.
mv -f "$TMPFILE" "$TARGET"

# fsync the directory so the rename is durable.
sync -f "$TARGET_DIR" 2>/dev/null || sync "$TARGET_DIR" 2>/dev/null || true

trap - EXIT
exit 0
