#!/usr/bin/env python3
"""
PrismWASM Release Artifacts Packager
Builds prismex-wasm with the PrismΞX toolchain and packages artifacts to /home/citizen/Projects/ARTIFACTS.
"""

import os
import sys
import shutil
import hashlib
import tarfile
import subprocess
from pathlib import Path

PRISMWASM_DIR = Path("/home/citizen/Projects/PrismΛV/library/PrismWASM").resolve()
PRISM_AV_DIR = Path("/home/citizen/Projects/PrismΛV").resolve()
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
## PrismWASM Subsystem (PrismΞX Compiled)

- **PrismWASM Bundle**: [`{bundle_name}`]({bundle_name})
  - SHA-256: `{bundle_sha}`
  - Binaries: `libprismex_wasm.so`, `libprismex_wasm.rlib`
  - Manifest & Source: `Cargo.toml`, `src/lib.rs`, `README.md`
"""
    with open(readme_path, "a", encoding="utf-8") as f:
        f.write(entry)
    print(f"📝 Updated {readme_path}")

def main():
    print("========================================================")
    print("📦 Building and Packaging PrismWASM Subsystem...")
    print("========================================================")

    env = os.environ.copy()
    env["RUSTC"] = "/home/citizen/Projects/PrismΛV/rustc/bin/rustc"
    env["PATH"] = f"/home/citizen/Projects/PrismΛV/rustc/bin:{env.get('PATH', '')}"

    print("⚙️  Compiling PrismWASM in release mode...")
    cmd = ["cargo", "build", "--release", "--manifest-path", str(PRISMWASM_DIR / "Cargo.toml")]
    res = subprocess.run(cmd, cwd=PRISMWASM_DIR, env=env, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"❌ Build failed:\n{res.stderr}\n{res.stdout}")
        sys.exit(1)
    print("✅ Build passed successfully.")

    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)

    rel_dir = PRISM_AV_DIR / "target" / "release"
    wasm_so = rel_dir / "libprismex_wasm.so"
    wasm_rlib = rel_dir / "libprismex_wasm.rlib"

    if not wasm_so.exists():
        print(f"❌ Expected binary {wasm_so} not found.")
        sys.exit(1)

    # 1. Copy libraries directly to ARTIFACTS
    dest_so = ARTIFACTS_DIR / "libprismex_wasm.so"
    dest_rlib = ARTIFACTS_DIR / "libprismex_wasm.rlib"
    shutil.copy2(wasm_so, dest_so)
    shutil.copy2(wasm_rlib, dest_rlib)
    print(f"✅ Deployed: {dest_so} ({dest_so.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_so)})")
    print(f"✅ Deployed: {dest_rlib} ({dest_rlib.stat().st_size / 1024:.2f} KB, sha256: {sha256_file(dest_rlib)})")

    # 2. Package tarball
    version = "v0.1.0"
    bundle_name = f"prismwasm-{version}.tar.gz"
    bundle_path = ARTIFACTS_DIR / bundle_name

    with tarfile.open(bundle_path, "w:gz") as tar:
        tar.add(dest_so, arcname="lib/libprismex_wasm.so")
        tar.add(dest_rlib, arcname="lib/libprismex_wasm.rlib")
        tar.add(PRISMWASM_DIR / "Cargo.toml", arcname="Cargo.toml")
        tar.add(PRISMWASM_DIR / "src", arcname="src")
        tar.add(PRISMWASM_DIR / "README.md", arcname="README.md")

    bundle_sha = sha256_file(bundle_path)
    bundle_size_kb = bundle_path.stat().st_size / 1024
    print(f"✅ PrismWASM bundle created: {bundle_path} ({bundle_size_kb:.2f} KB, sha256: {bundle_sha})")

    update_artifacts_readme(bundle_name, bundle_sha)
    print(f"🎉 PrismWASM release artifacts deployed to {ARTIFACTS_DIR}.")

if __name__ == "__main__":
    main()
