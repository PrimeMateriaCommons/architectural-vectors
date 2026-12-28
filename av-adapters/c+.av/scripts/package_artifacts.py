#!/usr/bin/env python3
"""
PrismC Release Artifacts Packager
Builds libprismc.a, libprismc.so, generates header packages, and deploys to /home/citizen/Projects/ARTIFACTS
"""

import os
import sys
import shutil
import hashlib
import tarfile
import subprocess
from pathlib import Path

PRISMC_DIR = Path("/home/citizen/Projects/PrismΛV/library/PrismC").resolve()
ARTIFACTS_DIR = Path(os.environ.get("PRISMX_ARTIFACTS_DIR", "/home/citizen/Projects/ARTIFACTS")).resolve()

def sha256_file(filepath: Path) -> str:
    hasher = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            hasher.update(chunk)
    return hasher.hexdigest()

def update_artifacts_readme(bundle_name: str, bundle_sha: str, files_info: list):
    readme_path = ARTIFACTS_DIR / "README.md"
    if not readme_path.exists():
        return

    entry = f"""
## PrismC Native C Subsystem (PrismEX Compiled)

- **PrismC SDK Bundle**: [`{bundle_name}`]({bundle_name})
  - SHA-256: `{bundle_sha}`
  - Static Library: `libprismc.a`
  - Shared Library: `libprismc.so`
  - Headers: `include/prismc/prismc.h`, `prismc_arena.h`, `prismc_error.h`, `prismc_ffi.h`, `prismc_types.h`
  - Invariants Proof: `proof/CInvariants.lean`
"""
    with open(readme_path, "a", encoding="utf-8") as f:
        f.write(entry)
    print(f"📝 Updated {readme_path}")

def main():
    print("========================================================")
    print("📦 Building and Packaging PrismC Native C Subsystem...")
    print("========================================================")

    # 1. Compile Subsystem & Run Tests
    print("⚙️  Compiling PrismC and running test suite...")
    build_env = os.environ.copy()
    build_env["CC"] = "clang"
    build_env["PATH"] = f"/home/citizen/.local/bin:{build_env.get('PATH', '')}"
    cmd = ["make", "clean", "all", "test"]
    res = subprocess.run(cmd, cwd=PRISMC_DIR, capture_output=True, text=True, env=build_env)
    if res.returncode != 0:
        print(f"❌ Build failed:\n{res.stderr}\n{res.stdout}")
        sys.exit(1)
    print("✅ Build & tests passed successfully.")

    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)

    lib_a = PRISMC_DIR / "lib" / "libprismc.a"
    lib_so = PRISMC_DIR / "lib" / "libprismc.so"

    if not lib_a.exists() or not lib_so.exists():
        print(f"❌ Missing output libraries in {PRISMC_DIR / 'lib'}")
        sys.exit(1)

    # 2. Copy libraries directly to ARTIFACTS
    dest_a = ARTIFACTS_DIR / "libprismc.a"
    dest_so = ARTIFACTS_DIR / "libprismc.so"
    shutil.copy2(lib_a, dest_a)
    shutil.copy2(lib_so, dest_so)
    print(f"✅ Deployed: {dest_a} ({dest_a.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_a)})")
    print(f"✅ Deployed: {dest_so} ({dest_so.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_so)})")

    # 3. Create full SDK tarball
    version = "v0.1.0"
    bundle_name = f"prismc-sdk-{version}.tar.gz"
    bundle_path = ARTIFACTS_DIR / bundle_name

    with tarfile.open(bundle_path, "w:gz") as tar:
        tar.add(dest_a, arcname="lib/libprismc.a")
        tar.add(dest_so, arcname="lib/libprismc.so")
        tar.add(PRISMC_DIR / "include", arcname="include")
        tar.add(PRISMC_DIR / "proof" / "CInvariants.lean", arcname="proof/CInvariants.lean")
        tar.add(PRISMC_DIR / "README.md", arcname="README.md")
        tar.add(PRISMC_DIR / "docs" / "adr" / "ADR-0001-C-Integration-Architecture.md", arcname="docs/ADR-0001-C-Integration-Architecture.md")

    bundle_sha = sha256_file(bundle_path)
    bundle_size_kb = bundle_path.stat().st_size / 1024
    print(f"✅ PrismC SDK bundle created: {bundle_path} ({bundle_size_kb:.2f} KB, sha256: {bundle_sha})")

    update_artifacts_readme(bundle_name, bundle_sha, [dest_a, dest_so])
    print(f"🎉 PrismC artifacts successfully deployed to {ARTIFACTS_DIR}.")

if __name__ == "__main__":
    main()
