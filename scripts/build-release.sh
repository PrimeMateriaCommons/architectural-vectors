#!/usr/bin/env bash
# Build a deterministic AV SDK tarball. Usage: scripts/build-release.sh [version]
#
# Determinism: sorted file lists, fixed tar metadata (mtime=@0, owner/group 0),
# no timestamps in manifest. Rebuild → byte-identical tarball.
set -euo pipefail

VER="${1:-$(cat VERSION)}"
APP="$(cd "$(dirname "$0")/.." && pwd)"            # archi-vectors app dir
REPO="$(git -C "$APP" rev-parse --show-toplevel)"  # repo root
COMMIT="$(git -C "$REPO" rev-parse --short=12 HEAD)"
STAGE="$(mktemp -d)/av-sdk-$VER"
DIST="${DIST:-$REPO/dist}"; mkdir -p "$DIST"

# 1. Copy tracked payload only (clone-reproducible by construction)
copy() {  # copy <src-root> <dest-rel> <pathspec...>
  local root="$1" dest="$2"; shift 2
  ( cd "$root" && git ls-files -z -- "$@" ) | while IFS= read -r -d '' f; do
    install -D -m 644 "$root/$f" "$STAGE/$dest/$f"
  done
}

copy "$APP" . \
  copy-machine scripts docs fixtures examples guardrails \
  VERSION README.md CHANGELOG.md \
  av.lock preflight.sh PLAN_v1.0.md mir.av proofs.av
copy "$REPO" . library/LeanAv   # Lean package + path dep
# LICENSE / NOTICE live at repo root (Gate E license), not under APP
copy "$REPO" . LICENSE NOTICE

# 2. VERSION + build metadata (deterministic: no timestamps)
printf '%s\n' "$VER" > "$STAGE/VERSION"

# 3. Manifest — JCS-style, sorted by path, aggregate hash (same discipline as seed-manifest)
python3 - "$STAGE" "$VER" "$COMMIT" <<'PY'
import hashlib, json, os, sys
root, ver, commit = sys.argv[1], sys.argv[2], sys.argv[3]
files = []
for dp, dn, fs in os.walk(root):
    dn[:] = sorted(d for d in dn if d not in {".git", "target", "__pycache__", "node_modules"})
    for f in sorted(fs):
        p = os.path.join(dp, f)
        rel = os.path.relpath(p, root)
        if rel in ("manifest.json", "SHA256SUMS", "manifest.json.sig", "manifest.UNSIGNED"):
            continue
        files.append({"path": rel, "sha256": hashlib.sha256(open(p, "rb").read()).hexdigest()})
files.sort(key=lambda e: e["path"])
agg = hashlib.sha256(json.dumps(files, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
m = {"schema": "av/sdk-manifest/1", "sdk_version": ver, "commit": commit,
     "files": files, "aggregate_sha256": agg}
with open(os.path.join(root, "manifest.json"), "w") as f:
    json.dump(m, f, sort_keys=True, separators=(",", ":")); f.write("\n")
print("aggregate_sha256:", agg)
PY

# 4. Checksums
( cd "$STAGE" && find . -type f ! -name SHA256SUMS -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > SHA256SUMS )

# 5. Signature — ML-DSA-87 if private key path provided, else UNSIGNED marker
if [[ -n "${SDK_SIGNING_KEY:-}" ]]; then
  openssl pkeyutl -sign -inkey "$SDK_SIGNING_KEY" -rawin \
    -in "$STAGE/manifest.json" -out "$STAGE/manifest.json.sig"
else
  echo "UNSIGNED — no signer key; dry-run build" > "$STAGE/manifest.UNSIGNED"
fi

# 6. Deterministic tarball
TAR="$DIST/av-sdk-$VER.tar.gz"
tar --sort=name --mtime=@0 --owner=0 --group=0 --numeric-owner \
    -C "$(dirname "$STAGE")" -czf "$TAR" "av-sdk-$VER"
sha256sum "$TAR" | tee "$TAR.sha256"
