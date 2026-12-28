#!/usr/bin/env python3
"""
PrismMP Release Artifacts Packager
Builds libprismmp.a, libprismmp.so, packages headers and proof specifications,
and deploys to /home/citizen/Projects/ARTIFACTS.
"""

import os
import sys
import shutil
import hashlib
import tarfile
import subprocess
from pathlib import Path

PRISMMP_DIR = Path("/home/citizen/Projects/PrismΛV/library/PrismMP").resolve()
ARTIFACTS_DIR = Path(os.environ.get("PRISMX_ARTIFACTS_DIR", "/home/citizen/Projects/ARTIFACTS")).resolve()

def sha256_file(filepath: Path) -> str:
    hasher = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            hasher.update(chunk)
    return hasher.hexdigest()

def update_artifacts_readme(bundle_name: str, bundle_sha: str):
    readme_path = ARTIFACTS_DIR / "README.md"
    if not readme_path.exists():
        return

    entry = f"""
## PrismMP MicroPython Embedded Subsystem (PrismEX Compiled)

- **PrismMP SDK Bundle**: [`{bundle_name}`]({bundle_name})
  - SHA-256: `{bundle_sha}`
  - Static Library: `libprismmp.a`
  - Shared Library: `libprismmp.so`
  - Headers: `include/prismmp/prismmp.h`, `prismmp_vm.h`, `modprismmp.h`, `prismmp_types.h`
  - Formal Invariant Proof: `proof/EdgeInvariants.lean`
"""
    with open(readme_path, "a", encoding="utf-8") as f:
        f.write(entry)
    print(f"📝 Updated {readme_path}")

def main():
    print("========================================================")
    print("📦 Building and Packaging PrismMP Subsystem...")
    print("========================================================")

    env = os.environ.copy()
    env["CC"] = "clang"
    env["PATH"] = f"/home/citizen/.local/bin:{env.get('PATH', '')}"

    print("⚙️  Compiling PrismMP and executing test suite...")
    cmd = ["make", "clean", "all", "test"]
    res = subprocess.run(cmd, cwd=PRISMMP_DIR, env=env, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"❌ Build failed:\n{res.stderr}\n{res.stdout}")
        sys.exit(1)
    print("✅ Build & tests passed successfully.")

    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)

    lib_a = PRISMMP_DIR / "lib" / "libprismmp.a"
    lib_so = PRISMMP_DIR / "lib" / "libprismmp.so"

    if not lib_a.exists() or not lib_so.exists():
        print(f"❌ Missing output libraries in {PRISMMP_DIR / 'lib'}")
        sys.exit(1)

    # 1. Copy libraries directly to ARTIFACTS
    dest_a = ARTIFACTS_DIR / "libprismmp.a"
    dest_so = ARTIFACTS_DIR / "libprismmp.so"
    shutil.copy2(lib_a, dest_a)
    shutil.copy2(lib_so, dest_so)
    print(f"✅ Deployed: {dest_a} ({dest_a.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_a)})")
    print(f"✅ Deployed: {dest_so} ({dest_so.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_so)})")

    # 2. Package tarball
    version = "v0.1.0"
    bundle_name = f"prismmp-sdk-{version}.tar.gz"
    bundle_path = ARTIFACTS_DIR / bundle_name

    with tarfile.open(bundle_path, "w:gz") as tar:
        tar.add(dest_a, arcname="lib/libprismmp.a")
        tar.add(dest_so, arcname="lib/libprismmp.so")
        tar.add(PRISMMP_DIR / "include", arcname="include")
        tar.add(PRISMMP_DIR / "proof" / "EdgeInvariants.lean", arcname="proof/EdgeInvariants.lean")
        tar.add(PRISMMP_DIR / "README.md", arcname="README.md")
        tar.add(PRISMMP_DIR / "docs" / "adr" / "ADR-0001-MicroPython-Integration.md", arcname="docs/ADR-0001-MicroPython-Integration.md")

    bundle_sha = sha256_file(bundle_path)
    bundle_size_kb = bundle_path.stat().st_size / 1024
    print(f"✅ PrismMP SDK bundle created: {bundle_path} ({bundle_size_kb:.2f} KB, sha256: {bundle_sha})")

    update_artifacts_readme(bundle_name, bundle_sha)
    print(f"🎉 PrismMP artifacts successfully deployed to {ARTIFACTS_DIR}.")

if __name__ == "__main__":
    main()
