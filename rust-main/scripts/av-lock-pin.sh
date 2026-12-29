#!/usr/bin/env bash
# rust-av av.lock pinning bridge (Phase 3 of RUST_AV_PLAN).
#
# Wires prime-av-lockfile into rust-av's build via CLI boundary (separate
# crate; no path dependency). Pins a `.av` release into `av.lock` with
# post-build state, manifest_hash, content_hash and holo_hash, then
# self-validates via prime_av_lockfile::validate_av_lock.
#
# Usage: av-lock-pin.sh <av_manifest.av> <content.name> <content.version>
#          <content.source> <av.lock>
set -euo pipefail

if [ "$#" -lt 5 ]; then
    echo "usage: $0 <av_manifest.av> <content.name> <content.version> \
          <content.source> <av.lock>" >&2
    exit 2
fi
AV_MANIFEST="$1"
CNAME="$2"
CVERSION="$3"
CSOURCE="$4"
LOCK_PATH="$5"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PRIME_FORGE="${PRIME_FORGE:-$(realpath "${SCRIPT_DIR}/../../../../prime-forge")}"
AV_LOCK_PIN="${PRIME_FORGE}/crates/target/debug/av-lock-pin"

if [ ! -x "$AV_LOCK_PIN" ]; then
    echo "av-lock-pin not found at $AV_LOCK_PIN; build prime-av-lockfile first" >&2
    exit 3
fi

"$AV_LOCK_PIN" "$AV_MANIFEST" "$CNAME" "$CVERSION" "$CSOURCE" "$LOCK_PATH" >/dev/null
echo "av.lock pinned: $LOCK_PATH"
