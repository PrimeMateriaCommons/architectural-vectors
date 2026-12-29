#!/usr/bin/env bash
# Populate REGISTRY_ROOT/objects/ deterministically from committed repo state.
# Usage: registry-populate.sh <repo-root> <registry-root>
set -euo pipefail
REPO="${1:?usage: registry-populate.sh <repo-root> <registry-root>}"
OUT="${2:?usage: registry-populate.sh <repo-root> <registry-root>}"
mkdir -p "$OUT/objects"

put() { # src, dest-hash
  local src="$1" h
  h=$(sha256sum "$src" | cut -d' ' -f1)
  mkdir -p "$OUT/objects/${h:0:2}"
  cp "$src" "$OUT/objects/${h:0:2}/$h"
  echo "$h"
}

# seed manifest + sha256
put "$REPO/.av/seed-manifest.json" >/dev/null
put "$REPO/.av/seed-manifest.sha256" >/dev/null
# kappa entries
for k in "$REPO"/kappa/*.kappa; do [ -f "$k" ] && put "$k" >/dev/null; done
# proof/mir manifests
for m in "$REPO"/proofs.av/manifest.json "$REPO"/mir.av/manifest.json; do [ -f "$m" ] && put "$m" >/dev/null; done
# public keys
for k in "$REPO"/keys/*.pem; do [ -f "$k" ] && put "$k" >/dev/null; done

# rebuild index.json with the hashes we just wrote; seed_manifest_sha256 = .av/seed-manifest.json
python3 - "$OUT" "$REPO/.av/seed-manifest.json" <<'PYEOF'
import json, os, sys, hashlib
out, seed_path = sys.argv[1], sys.argv[2]
idx_path = os.path.join(out, "objects", "index.json")
objs = []
for d in sorted(os.listdir(os.path.join(out, "objects"))):
    dp = os.path.join(out, "objects", d)
    if not os.path.isdir(dp) or d == "index.json": continue
    for f in os.listdir(dp):
        fp = os.path.join(dp, f)
        if os.path.isfile(fp) and len(f) == 64:
            objs.append({"uor_addr": "sha256:" + f})
seed = "sha256:" + hashlib.sha256(open(seed_path, "rb").read()).hexdigest()
json.dump({"seed_manifest_sha256": seed, "objects": objs, "kappa": []}, open(idx_path, "w"), indent=2)
print(f"populated {len(objs)} objects -> {idx_path} (seed {seed[:20]}...)")
PYEOF
