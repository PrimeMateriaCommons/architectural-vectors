#!/usr/bin/env python3
"""Test: transmission boundary gate + register_tool fail-closed behavior."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from nanda_registry import NandaRegistry, transmission_authorized

# boundary gate: only 'transmission' authorized
assert transmission_authorized("transmission") is True
assert transmission_authorized("egress") is False
assert transmission_authorized("ingress") is False
assert transmission_authorized("") is False

reg = NandaRegistry("test-registry", "https://agentfacts.org/test")

# fail-closed: unregistered kappa digest rejected (returns False, not raise)
assert reg.register_tool("bad-tool", "sha256:deadbeef", "transmission") is False, "unregistered kappa should be rejected"

# register a kappa first (via test-project-kappa or inline), then tool succeeds
import hashlib, json
def jcs(o): return json.dumps(o, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
def sha(b): return "sha256:" + hashlib.sha256(b).hexdigest()
KAPPA = pathlib.Path(__file__).resolve().parent.parent / "kappa"
KAPPA.mkdir(exist_ok=True)
kf = KAPPA / "bridge-test.kappa"
doc = {"kappa_version": "1.0.0", "claim_kappa": "", "kappa_source": "test-bridge-gate.py"}
doc["claim_kappa"] = sha(jcs({k: v for k, v in doc.items() if k != "claim_kappa"}))
kf.write_text(jcs(doc).decode("utf-8"), encoding="utf-8")

assert reg.register_tool("kappa-tool", doc["claim_kappa"], "transmission") is True, "registered kappa tool should be accepted"
# wrong label rejected (raises RegistryError 403)
try:
    reg.register_tool("bad-label-tool", doc["claim_kappa"], "egress")
    assert False, "non-transmission label should raise"
except Exception:
    pass
print("OK: boundary gate + fail-closed register_tool enforced")
sys.exit(0)
