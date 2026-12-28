#!/usr/bin/env python3
"""Test: validate all .kappa files against the kappa schema pattern (claim_kappa + sha256-prefixed digest)."""
import json, pathlib, hashlib, sys

def jcs(o): return json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
def sha(b): return "sha256:" + hashlib.sha256(b).hexdigest()

KAPPA = pathlib.Path(__file__).resolve().parent.parent / "kappa"
kappas = list(KAPPA.glob("*.kappa"))
assert kappas, f"no .kappa files found in {KAPPA}"

for kf in kappas:
    doc = json.loads(kf.read_text(encoding="utf-8"))
    assert "claim_kappa" in doc, f"{kf.name}: missing claim_kappa"
    assert doc["claim_kappa"].startswith("sha256:"), f"{kf.name}: claim_kappa not sha256-prefixed"
    expected = sha(jcs({k: v for k, v in doc.items() if k != "claim_kappa"}))
    assert doc["claim_kappa"] == expected, f"{kf.name}: digest mismatch"
print(f"OK: {len(kappas)} kappa file(s) validated")
sys.exit(0)
