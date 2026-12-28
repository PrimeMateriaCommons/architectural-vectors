#!/usr/bin/env bash
set -euo pipefail

# Semantic equivalence differential across amd64 and arm64 (N = 100 Phase 2b vectors).
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VECTORS="$ROOT/fixtures/phase2b-vectors.json"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP" 2>/dev/null || true' EXIT

python3 - "$VECTORS" "$TMP/v" <<'PY'
import json, os, sys
vecs = json.load(open(sys.argv[1]))
os.makedirs(sys.argv[2], exist_ok=True)
for i, v in enumerate(vecs):
    open(os.path.join(sys.argv[2], f"{i}.json"), "w").write(json.dumps(v))
PY

# 1. amd64 run
cargo build --quiet --offline --release --manifest-path "$ROOT/copy-machine/Cargo.toml" --target-dir "$TMP/amd64_target"
AMD64_BIN="$TMP/amd64_target/release/rust-av-copy-machine"
for i in $(seq 0 99); do
  "$AMD64_BIN" phase2b-eval "$TMP/v/$i.json" >> "$TMP/amd64.jsonl"
done

# 2. arm64 run via QEMU binfmt
docker run --rm --platform linux/arm64 -v "$ROOT:/src:ro" -v "$TMP:/tmp_work" -v "$HOME/.cargo:/cargo:ro" -e CARGO_HOME=/cargo -w /src/copy-machine rust:1-bookworm \
  bash -c 'cargo build --quiet --offline --release --target-dir /tmp_work/arm64_target && for i in $(seq 0 99); do /tmp_work/arm64_target/release/rust-av-copy-machine phase2b-eval /tmp_work/v/$i.json >> /tmp_work/arm64.jsonl; done'

# 3. Semantic diff
diff -u "$TMP/amd64.jsonl" "$TMP/arm64.jsonl"
msg="ACCEPT: phase4 cross-arch semantic equivalence (100/100 vectors, amd64 == arm64)"
echo "$msg" | tee "$ROOT/docs/phase4-crossarch.txt"
