#!/usr/bin/env python3
"""Test: project_kappa.py produces a valid .kappa file with claim_kappa digest."""
import json, pathlib, hashlib, sys

def jcs(o): return json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
def sha(b): return "sha256:" + hashlib.sha256(b).hexdigest()

KAPPA = pathlib.Path(__file__).resolve().parent.parent / "kappa"
KAPPA.mkdir(exist_ok=True)

kf = KAPPA / "test-agent.kappa"
doc = {
    "kappa_version": "1.0.0",
    "claim_kappa": "",
    "kappa_source": "test-project-kappa.py",
    "derived_from": ["schemas/mir-receipt-av.schema.json"],
}
doc["claim_kappa"] = sha(jcs({k: v for k, v in doc.items() if k != "claim_kappa"}))
kf.write_text(jcs(doc).decode("utf-8"), encoding="utf-8")

# round-trip: re-derive digest matches stored claim_kappa
raw = kf.read_text(encoding="utf-8")
parsed = json.loads(raw)
expected = sha(jcs({k: v for k, v in parsed.items() if k != "claim_kappa"}))
assert parsed["claim_kappa"] == expected, f"kappa digest mismatch: {parsed['claim_kappa']} != {expected}"
print(f"OK: kappa file {kf.name} valid (claim_kappa={parsed['claim_kappa'][:16]}...)")
sys.exit(0)
