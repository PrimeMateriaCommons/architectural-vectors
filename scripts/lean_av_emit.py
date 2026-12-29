#!/usr/bin/env python3
"""Emit .lean.av receipts to proofs.av/ and build proofs.av/manifest.json."""
import hashlib
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT_DIR = os.path.join(ROOT, "proofs.av")
TOOLCHAIN_FILE = os.path.join(ROOT, "proofs", "phase2a", "lean-toolchain")


def sha256_bytes(b: bytes) -> str:
    return hashlib.sha256(b).hexdigest()


def main() -> int:
    if len(sys.argv) < 3:
        print("Usage: lean_av_emit.py <source_file_rel> <theorem>...", file=sys.stderr)
        return 2

    src_rel = sys.argv[1]
    theorems = sys.argv[2:]
    src_abs = os.path.join(ROOT, src_rel)
    with open(src_abs, "rb") as f:
        src_sha = sha256_bytes(f.read())
    with open(TOOLCHAIN_FILE, encoding="utf-8") as f:
        toolchain = f.read().strip()

    env = os.environ.copy()
    env["PATH"] = os.path.expanduser("~/.elan/bin") + ":" + env.get("PATH", "")
    cmd = [
        "lake", "exe", "lean_av_emit", toolchain, src_rel, src_sha, *theorems
    ]
    res = subprocess.run(cmd, cwd=os.path.join(ROOT, "tools", "lean_av_emit"), env=env, capture_output=True, text=True)
    if res.returncode != 0:
        sys.stderr.write(res.stderr)
        return res.returncode

    os.makedirs(OUT_DIR, exist_ok=True)
    manifest_entries = []
    for line in res.stdout.strip().splitlines():
        obj = json.loads(line)
        thm = obj["theorem"]
        out_file = os.path.join(OUT_DIR, f"{thm}.lean.av")
        canonical = (line + "\n").encode("utf-8")
        with open(out_file, "wb") as f:
            f.write(canonical)
        manifest_entries.append({
            "theorem": thm,
            "file": f"{thm}.lean.av",
            "uor_addr": "sha256:" + sha256_bytes(canonical),
            "kernel_check": obj["kernel_check"],
            "axioms": obj["axioms"],
        })

    manifest = {"schema": "archi-vectors/proofs-manifest/1", "receipts": manifest_entries}
    with open(os.path.join(OUT_DIR, "manifest.json"), "w", encoding="utf-8") as f:
        json.dump(manifest, f, indent=2, sort_keys=True)
        f.write("\n")
    print(f"OK: emitted {len(manifest_entries)} .lean.av receipts into {OUT_DIR}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
