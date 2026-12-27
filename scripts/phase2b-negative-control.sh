#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CM="$ROOT/copy-machine/Cargo.toml"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

# 2 edges: (0,1) satisfies target 0, (1,2) violates target 0 -> 50% < 90%
cat > "$TMP/neg_coherence.json" <<'JSON'
{
  "phases": [0.0, 0.0, 0.05],
  "edges": [
    {"src": 0, "dst": 1, "target": 0.0},
    {"src": 1, "dst": 2, "target": 0.0}
  ]
}
JSON

# 1 coherent edge, but diameter 0.20 > 0.10
cat > "$TMP/neg_diam.json" <<'JSON'
{
  "phases": [0.0, 0.2],
  "edges": [
    {"src": 0, "dst": 1, "target": 0.2}
  ]
}
JSON

for name in neg_coherence neg_diam; do
  set +e
  cargo run --offline --manifest-path "$CM" -- phase2b-coherence "$TMP/$name.json" >/dev/null 2>&1
  rc=$?
  set -e
  if [[ "$rc" -ne 1 ]]; then
    echo "FAIL: $name exited $rc (expected 1)" >&2
    exit 1
  fi
  echo "ACCEPT: negative control '$name' failed closed (exit 1)"
done
echo "ACCEPT: all 2 Phase 2b negative controls failed closed"
