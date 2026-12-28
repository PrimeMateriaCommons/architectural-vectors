#!/usr/bin/env python3
"""Test: emit_agentfacts.py produces a well-formed .av document with sha256-prefixed agentfacts_hash."""
import json, pathlib, subprocess, sys, hashlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
emit = ROOT / "scripts" / "emit_agentfacts.py"
res = subprocess.run([sys.executable, str(emit), "emit-test-agent"], capture_output=True, text=True)
assert res.returncode == 0, f"emit failed: {res.stderr}"

parsed = json.loads(res.stdout)
out = pathlib.Path(parsed["path"])
assert out.exists(), f"{out} not created"
assert parsed["agentfacts_hash"].startswith("sha256:"), "agentfacts_hash not sha256-prefixed"

# content matches hash
doc = json.loads(out.read_text(encoding="utf-8"))
h = hashlib.sha256(json.dumps(doc, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")).hexdigest()
assert parsed["agentfacts_hash"] == "sha256:" + h, "agentfacts_hash mismatch"
print(f"OK: {out.name} emitted (agentfacts_hash={parsed['agentfacts_hash'][:16]}...)")
sys.exit(0)
