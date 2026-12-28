#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

PRIV_KEY=""
PUB_KEY="$ROOT/../../keys/ml-dsa-87-domain-architectural-vectors-public.pem"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --private-key) PRIV_KEY="$2"; shift 2 ;;
    *) echo "Usage: $0 [--private-key <path>]" >&2; exit 2 ;;
  esac
done

python3 -c "import json; d = json.load(open('$ROOT/av.lock')); assert 'layout' in d and 'toolchains' in d"

if [[ -n "$PRIV_KEY" ]]; then
  openssl pkeyutl -sign -inkey "$PRIV_KEY" -rawin -in "$ROOT/.av/seed-manifest.json" -out "$TMP/manifest.sig"
  openssl pkeyutl -verify -pubin -inkey "$PUB_KEY" -rawin -in "$ROOT/.av/seed-manifest.json" -sigfile "$TMP/manifest.sig" >/dev/null
  msg="ACCEPT: phase4 provenance verified offline against pinned key (ML-DSA-87, av.lock validated)"
else
  openssl genpkey -algorithm ML-DSA-87 -out "$TMP/ephemeral-private.pem"
  openssl pkey -in "$TMP/ephemeral-private.pem" -pubout -out "$TMP/ephemeral-public.pem"
  openssl pkeyutl -sign -inkey "$TMP/ephemeral-private.pem" -rawin -in "$ROOT/.av/seed-manifest.json" -out "$TMP/manifest.sig"
  openssl pkeyutl -verify -pubin -inkey "$TMP/ephemeral-public.pem" -rawin -in "$ROOT/.av/seed-manifest.json" -sigfile "$TMP/manifest.sig" >/dev/null
  msg="DRY-RUN: ephemeral keypair, not the pinned builder key (ML-DSA-87 code path + av.lock validated)"
fi

echo "$msg" | tee "$ROOT/docs/phase4-provenance.txt"
