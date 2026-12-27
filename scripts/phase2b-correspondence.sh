#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VECTORS="$ROOT/fixtures/phase2b-vectors.json"
CM="$ROOT/copy-machine/Cargo.toml"
OUT="$ROOT/docs/phase2b-correspondence.txt"

cd "$ROOT/proofs/phase2a"
PATH="/home/multiplic/.elan/bin:$PATH" lake exe phase2a-eval > /tmp/lean_p2b.txt

python3 - "$VECTORS" /tmp/lean_p2b.txt "$CM" "$OUT" <<'PY'
import json, subprocess, sys, tempfile, os

vectors_path, lean_path, cm_toml, out_path = sys.argv[1:5]
vectors = json.load(open(vectors_path))
lean_lines = [l.strip() for l in open(lean_path) if l.strip()]
assert len(vectors) == len(lean_lines) == 100, f"expected 100, got {len(vectors)} vs {len(lean_lines)}"

with tempfile.TemporaryDirectory() as tmp:
    for i, (vec, lline) in enumerate(zip(vectors, lean_lines)):
        cf_s, c_s, d_s, lock_s = lline.split("|")
        l_cf = int(cf_s) / 1e9
        l_c = int(c_s) / 1e9
        l_d = int(d_s) / 1e9
        l_locked = json.loads(lock_s)

        sched_file = os.path.join(tmp, f"v_{i}.json")
        with open(sched_file, "w") as f:
            json.dump(vec, f)
        res = subprocess.check_output(
            ["cargo", "run", "--quiet", "--offline", "--manifest-path", cm_toml, "--", "phase2b-eval", sched_file],
            text=True,
        )
        r = json.loads(res.strip())
        assert abs(r["coherence_fraction"] - l_cf) <= 1e-6, f"vec {i} cf: {r['coherence_fraction']} vs {l_cf}"
        assert abs(r["contract_factor"] - l_c) <= 1e-6, f"vec {i} c: {r['contract_factor']} vs {l_c}"
        assert abs(r["diam"] - l_d) <= 1e-6, f"vec {i} d: {r['diam']} vs {l_d}"
        assert r["locked"] == l_locked, f"vec {i} locked: {r['locked']} vs {l_locked}"

msg = f"ACCEPT: phase2b correspondence passed ({len(vectors)}/100 vectors, eps=1e-6, exact locked)"
print(msg)
with open(out_path, "w") as f:
    f.write(msg + "\n")
PY
