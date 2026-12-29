#!/usr/bin/env bash
# Consumer-facing SDK verification. Runs from anywhere inside the extracted SDK.
set -euo pipefail

D="$(cd "$(dirname "$0")/.." && pwd)"   # sdk root

echo "==> verifying tarball checksums"
( cd "$D" && sha256sum -c SHA256SUMS --quiet ) || { echo "HALT: checksum mismatch"; exit 1; }

echo "==> verifying manifest.json"
python3 - "$D" <<'PY'
import hashlib, json, os, sys
root = sys.argv[1]
m = json.load(open(os.path.join(root, "manifest.json")))
for e in m["files"]:
    h = hashlib.sha256(open(os.path.join(root, e["path"]), "rb").read()).hexdigest()
    assert h == e["sha256"], f"manifest mismatch: {e['path']}"
agg = hashlib.sha256(json.dumps(m["files"], sort_keys=True, separators=(",", ":")).encode()).hexdigest()
assert agg == m["aggregate_sha256"], "aggregate mismatch"
print("ACCEPT: manifest verified", m["aggregate_sha256"])
PY

echo "==> verifying signature (if present)"
if [[ -f "$D/manifest.json.sig" ]]; then
  openssl pkeyutl -verify -pubin -inkey "$D/keys/ml-dsa-87-domain-architectural-vectors-public.pem" \
    -rawin -in "$D/manifest.json" -sigfile "$D/manifest.json.sig" && echo "ACCEPT: signature verified"
else
  echo "NOTE: manifest.UNSIGNED present — signature not verified (rc build)"
fi

echo "ACCEPT: SDK verified"
