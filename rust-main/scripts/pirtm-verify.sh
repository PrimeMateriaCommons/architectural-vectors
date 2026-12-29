#!/usr/bin/env bash
# pirtm verify - derive catalog status from gate-decide + av.lock + polyglot
#
# Usage: pirtm-verify <av_manifest.av> <av.lock> <polyglot.descriptor> <catalog.av>
# Reads gate-decide ACCEPT + av.lock post-build + polyglot status:verified
# Outputs the derived catalog entry with status: verified
set -euo pipefail

if [ "$#" -lt 4 ]; then
    echo "usage: $0 <av_manifest.av> <av.lock> <polyglot.descriptor> <catalog.av>" >&2
    exit 2
fi

AV_MANIFEST="$1"
AV_LOCK="$2"
POLYGLOT="$3"
CATALOG="$4"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PRIME_FORGE="${PRIME_FORGE:-$(realpath "${SCRIPT_DIR}/../../../prime-forge")}"
GATE_DECIDE="${PRIME_FORGE}/crates/gate-decide/target/debug/gate-decide"

if [ ! -x "$GATE_DECIDE" ]; then
    echo "gate-decide not found at $GATE_DECIDE" >&2
    exit 3
fi

# 1. Verify gate-decide ACCEPT on .av manifest
if ! "$GATE_DECIDE" --av "$AV_MANIFEST" >/dev/null 2>&1; then
    echo "gate-decide HALT on $AV_MANIFEST; catalog status: indexed" >&2
    exit 1
fi

# 2. Verify av.lock has post-build state
LOCK_STATE=$(grep '"state"' "$AV_LOCK" | sed 's/.*"state": *"\([^"]*\)".*/\1/' || echo "")
if [ "$LOCK_STATE" != "post-build" ]; then
    echo "av.lock state is '$LOCK_STATE', expected 'post-build'; catalog status: indexed" >&2
    exit 1
fi

# 3. Verify polyglot has status: verified
POLY_STATUS=$(grep '^status:' "$POLYGLOT" | sed 's/.*status: *\([^ ]*\).*/\1/' || echo "")
if [ "$POLY_STATUS" != "verified" ]; then
    echo "polyglot status is '$POLY_STATUS', expected 'verified'; catalog status: indexed" >&2
    exit 1
fi

# 4. Extract hashes from .av manifest
AV_CONTENT=$(cat "$AV_MANIFEST")
CONTENT_HASH=$(echo "$AV_CONTENT" | awk '/^av:/{print $4}')
HOLO_HASH=$(echo "$AV_CONTENT" | awk '/^av:/{print $5}')
SOURCE_HASH=$(echo "$AV_CONTENT" | awk '/^av:/{print $6}')

# 5. Compute manifest_hash = SHA-256 of .av file (matches av.lock source.manifest_hash)
MANIFEST_HASH=$(sha256sum "$AV_MANIFEST" | awk '{print $1}')

# 6. Extract manifest_hash from av.lock
LOCK_MANIFEST_HASH=$(grep '"manifest_hash"' "$AV_LOCK" | sed 's/.*"manifest_hash": *"\([^"]*\)".*/\1/' || echo "")

# 7. Verify consistency
if [ "$MANIFEST_HASH" != "$LOCK_MANIFEST_HASH" ]; then
    echo "Hash mismatch: .av manifest_hash=$MANIFEST_HASH vs av.lock=$LOCK_MANIFEST_HASH; catalog status: indexed" >&2
    exit 1
fi

# 7. All checks passed - derive verified catalog entry
BASENAME=$(basename "$AV_MANIFEST" .av)
cat > "$CATALOG" <<CATALOGEOF
{
  "name": "$BASENAME",
  "version": "0.1.0",
  "source": "rust-av",
  "content_hash": "$CONTENT_HASH",
  "holo_hash": "$HOLO_HASH",
  "source_hash": "$SOURCE_HASH",
  "manifest_hash": "$MANIFEST_HASH",
  "status": "verified",
  "verified_at": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "gate_decide": "ACCEPT",
  "av_lock_state": "post-build",
  "polyglot_status": "verified"
}
CATALOGEOF

echo "Catalog entry derived: $CATALOG (status: verified)"
exit 0
