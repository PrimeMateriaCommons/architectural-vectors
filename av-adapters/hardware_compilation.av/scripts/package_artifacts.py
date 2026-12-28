#!/usr/bin/env python3
"""
Hypercompute Release Artifacts Packager (PrismΞX Compiled)
Builds and deploys libhypercompute_rs.so/.rlib and release bundles to /home/citizen/Projects/ARTIFACTS.
"""

import os
import sys
import shutil
import hashlib
import tarfile
import subprocess
from pathlib import Path

HYPERCOMPUTE_DIR = Path("/home/citizen/Projects/PrismΛV/library/hypercompute").resolve()
ARTIFACTS_DIR = Path(os.environ.get("PRISMX_ARTIFACTS_DIR", "/home/citizen/Projects/ARTIFACTS")).resolve()

def sha256_file(filepath: Path) -> str:
    hasher = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            hasher.update(chunk)
    return hasher.hexdigest()

def update_artifacts_readme(bundle_name: str, bundle_sha: str, so_sha: str, rlib_sha: str):
    readme_path = ARTIFACTS_DIR / "README.md"
    if not readme_path.exists():
        return

    entry = f"""
## Hypercompute Subsystem (PrismΞX Compiled)

- **Hypercompute Bundle**: [`{bundle_name}`]({bundle_name})
  - SHA-256: `{bundle_sha}`
  - Shared Library: `libhypercompute_rs.so` (SHA-256: `{so_sha}`)
  - Rust Library: `libhypercompute_rs.rlib` (SHA-256: `{rlib_sha}`)
  - Purpose: Hyperdimensional quantum/analog computing substrate & simulation engine
"""
    with open(readme_path, "a", encoding="utf-8") as f:
        f.write(entry)
    print(f"📝 Updated {readme_path}")

def main():
    print("========================================================")
    print("📦 Building and Packaging Hypercompute (PrismΞX)...")
    print("========================================================")

    env = os.environ.copy()
    env["RUSTC"] = "/home/citizen/Projects/PrismΛV/rustc/bin/rustc"
    env["PATH"] = f"/home/citizen/Projects/PrismΛV/rustc/bin:{env.get('PATH', '')}"

    print("⚙️  Running cargo test...")
    res_test = subprocess.run(["cargo", "test"], cwd=HYPERCOMPUTE_DIR, env=env, capture_output=True, text=True)
    if res_test.returncode != 0:
        print(f"❌ Tests failed:\n{res_test.stderr}\n{res_test.stdout}")
        sys.exit(1)

    print("⚙️  Compiling hypercompute-rs in release mode...")
    cmd = ["cargo", "build", "--release"]
    res = subprocess.run(cmd, cwd=HYPERCOMPUTE_DIR, env=env, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"❌ Build failed:\n{res.stderr}\n{res.stdout}")
        sys.exit(1)
    print("✅ Build passed successfully.")

    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)

    rel_dir = HYPERCOMPUTE_DIR / "target" / "release"
    so_file = rel_dir / "libhypercompute_rs.so"
    rlib_file = rel_dir / "libhypercompute_rs.rlib"

    if not so_file.exists():
        print(f"❌ Missing expected output library {so_file}")
        sys.exit(1)

    dest_so = ARTIFACTS_DIR / "libhypercompute_rs.so"
    dest_rlib = ARTIFACTS_DIR / "libhypercompute_rs.rlib"
    shutil.copy2(so_file, dest_so)
    shutil.copy2(rlib_file, dest_rlib)

    so_sha = sha256_file(dest_so)
    rlib_sha = sha256_file(dest_rlib)

    print(f"✅ Deployed: {dest_so} ({dest_so.stat().st_size / 1024:.2f} KB, sha256: {so_sha})")
    print(f"✅ Deployed: {dest_rlib} ({dest_rlib.stat().st_size / 1024:.2f} KB, sha256: {rlib_sha})")

    # Tarball package
    version = "v1.0.0-alpha"
    bundle_name = f"hypercompute-{version}.tar.gz"
    bundle_path = ARTIFACTS_DIR / bundle_name

    with tarfile.open(bundle_path, "w:gz") as tar:
        tar.add(dest_so, arcname="lib/libhypercompute_rs.so")
        tar.add(dest_rlib, arcname="lib/libhypercompute_rs.rlib")
        tar.add(HYPERCOMPUTE_DIR / "Cargo.toml", arcname="Cargo.toml")
        tar.add(HYPERCOMPUTE_DIR / "src", arcname="src")
        tar.add(HYPERCOMPUTE_DIR / "Hypercompute_Specification.md", arcname="Hypercompute_Specification.md")
        tar.add(HYPERCOMPUTE_DIR / "Adapter_Fidelity_Report.md", arcname="Adapter_Fidelity_Report.md")

    bundle_sha = sha256_file(bundle_path)
    bundle_size_kb = bundle_path.stat().st_size / 1024
    print(f"✅ Hypercompute release bundle created: {bundle_path} ({bundle_size_kb:.2f} KB, sha256: {bundle_sha})")

    update_artifacts_readme(bundle_name, bundle_sha, so_sha, rlib_sha)
    print(f"🎉 Hypercompute artifacts successfully deployed to {ARTIFACTS_DIR}.")

if __name__ == "__main__":
    main()
