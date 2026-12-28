#!/usr/bin/env python3
"""
PrismNDK Release Artifacts Packager
Builds libprismndk.a, libprismndk.so, packages headers, JNI bindings, and proof specifications,
and deploys to /home/citizen/Projects/ARTIFACTS.
"""

import os
import sys
import shutil
import hashlib
import tarfile
import subprocess
from pathlib import Path

PRISMNDK_DIR = Path("/home/citizen/Projects/PrismΛV/library/PrismNDK").resolve()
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
## PrismNDK Android Native Development Subsystem (PrismEX Compiled)

- **PrismNDK SDK Bundle**: [`{bundle_name}`]({bundle_name})
  - SHA-256: `{bundle_sha}`
  - Static Library: `libprismndk.a`
  - Shared Library: `libprismndk.so`
  - Headers: `include/prismndk/prismndk.h`, `prismndk_types.h`, `prismndk_enclave.h`
  - JNI Implementation: `src/jni/prismndk_jni.c`
  - Mobile Proof Invariants: `proof/MobileInvariants.lean`
  - Rust Core: `crates/prismndk-core/src/lib.rs`
"""
    with open(readme_path, "a", encoding="utf-8") as f:
        f.write(entry)
    print(f"📝 Updated {readme_path}")

def main():
    print("========================================================")
    print("📦 Building and Packaging PrismNDK Subsystem...")
    print("========================================================")

    env = os.environ.copy()
    env["CC"] = "clang"
    env["PATH"] = f"/home/citizen/.local/bin:{env.get('PATH', '')}"

    print("⚙️  Compiling PrismNDK C/JNI libraries...")
    cmd = ["make", "clean", "all", "test"]
    res = subprocess.run(cmd, cwd=PRISMNDK_DIR, env=env, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"❌ C build failed:\n{res.stderr}\n{res.stdout}")
        sys.exit(1)
    print("✅ C/JNI tests passed successfully.")

    print("⚙️  Compiling PrismNDK Rust Core via PrismΞX...")
    core_dir = PRISMNDK_DIR / "crates" / "prismndk-core"
    cmd_cargo = ["cargo", "build", "--release"]
    res_cargo = subprocess.run(cmd_cargo, cwd=core_dir, env=env, capture_output=True, text=True)
    if res_cargo.returncode != 0:
        print(f"❌ Rust build failed:\n{res_cargo.stderr}\n{res_cargo.stdout}")
        sys.exit(1)
    print("✅ Rust core build passed.")

    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)

    lib_a = PRISMNDK_DIR / "lib" / "libprismndk.a"
    lib_so = PRISMNDK_DIR / "lib" / "libprismndk.so"

    if not lib_a.exists() or not lib_so.exists():
        print(f"❌ Missing output libraries in {PRISMNDK_DIR / 'lib'}")
        sys.exit(1)

    dest_a = ARTIFACTS_DIR / "libprismndk.a"
    dest_so = ARTIFACTS_DIR / "libprismndk.so"
    shutil.copy2(lib_a, dest_a)
    shutil.copy2(lib_so, dest_so)
    print(f"✅ Deployed: {dest_a} ({dest_a.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_a)})")
    print(f"✅ Deployed: {dest_so} ({dest_so.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_so)})")

    version = "v0.1.0"
    bundle_name = f"prismndk-sdk-{version}.tar.gz"
    bundle_path = ARTIFACTS_DIR / bundle_name

    with tarfile.open(bundle_path, "w:gz") as tar:
        tar.add(dest_a, arcname="lib/libprismndk.a")
        tar.add(dest_so, arcname="lib/libprismndk.so")
        tar.add(PRISMNDK_DIR / "include", arcname="include")
        tar.add(PRISMNDK_DIR / "src" / "jni", arcname="src/jni")
        tar.add(PRISMNDK_DIR / "crates" / "prismndk-core", arcname="crates/prismndk-core")
        tar.add(PRISMNDK_DIR / "proof" / "MobileInvariants.lean", arcname="proof/MobileInvariants.lean")
        tar.add(PRISMNDK_DIR / "README.md", arcname="README.md")
        tar.add(PRISMNDK_DIR / "PrismNDK.md", arcname="PrismNDK.md")
        tar.add(PRISMNDK_DIR / "docs" / "adr" / "ADR-0001-Android-NDK-Architecture.md", arcname="docs/ADR-0001-Android-NDK-Architecture.md")

    bundle_sha = sha256_file(bundle_path)
    bundle_size_kb = bundle_path.stat().st_size / 1024
    print(f"✅ PrismNDK SDK bundle created: {bundle_path} ({bundle_size_kb:.2f} KB, sha256: {bundle_sha})")

    update_artifacts_readme(bundle_name, bundle_sha)
    print(f"🎉 PrismNDK release artifacts deployed to {ARTIFACTS_DIR}.")

if __name__ == "__main__":
    main()
