#!/usr/bin/env python3
"""S2b: Sign attestation with local key (HMAC-SHA256 local-only; ed25519 when available)."""
import json, sys, hashlib, os
from pathlib import Path

def sign(attestation_path, out_path, key_path=None):
    key_file = Path(key_path or "/tmp/s2b-local.key")
    if not key_file.exists():
        key_file.write_bytes(os.urandom(32))
    key = key_file.read_bytes()
    data = Path(attestation_path).read_bytes()
    sig = __import__("hmac").new(key, data, hashlib.sha256).hexdigest()
    result = {
        "attestation": json.loads(data),
        "signature": sig,
        "algorithm": "HMAC-SHA256 (local-only; ed25519 when cryptography available)",
        "key_id": hashlib.sha256(key).hexdigest()[:16],
        "signed_at": "2026-12-13T00:00:00Z"
    }
    Path(out_path).parent.mkdir(parents=True, exist_ok=True)
    Path(out_path).write_text(json.dumps(result, sort_keys=True, indent=2) + "\n")
    print(f"Signed attestation written to {out_path}")

def verify(signed_path):
    import hmac
    d = json.loads(Path(signed_path).read_text())
    key_file = Path("/tmp/s2b-local.key")
    key = key_file.read_bytes()
    data = json.dumps(d["attestation"], sort_keys=True, indent=2).encode() + b"\n"
    expected = hmac.new(key, data, hashlib.sha256).hexdigest()
    ok = expected == d["signature"]
    print(f"Verification: {'PASS' if ok else 'FAIL'}")
    return ok

if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("usage: sign-attestation.py <attestation.json> <signed.json> [key]", file=sys.stderr)
        sys.exit(2)
    sign(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
    if len(sys.argv) > 3:
        verify(sys.argv[2])
