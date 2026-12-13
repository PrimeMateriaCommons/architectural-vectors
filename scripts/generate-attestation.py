#!/usr/bin/env python3
"""S2a: Generate rendering attestation from typewriter receipt."""
import json, sys, hashlib
from pathlib import Path

def sha256_file(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()

def generate(receipt_path, out_path):
    receipt = json.loads(Path(receipt_path).read_text())
    attestation = {
        "_type": "https://in-toto.io/Statement/v1",
        "subject": [{"name": receipt["output"], "digest": {"sha256": receipt["output_hash"]}}],
        "predicateType": "https://av/typewriter-render/v1",
        "predicate": {
            "contract": receipt["contract_hash"],
            "template": receipt["template_hash"],
            "typewriter_version": receipt["renderer_version"],
            "rendered_at": receipt["timestamp"]
        }
    }
    Path(out_path).parent.mkdir(parents=True, exist_ok=True)
    Path(out_path).write_text(json.dumps(attestation, sort_keys=True, indent=2) + "\n")
    print(f"Wrote {out_path}")

if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("usage: generate-attestation.py <receipt.json> <out.json>", file=sys.stderr)
        sys.exit(2)
    generate(sys.argv[1], sys.argv[2])
