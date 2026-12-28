#!/usr/bin/env python3
"""
PrismKUBE Packaging Pipeline:
Packages the PrismKUBE Kubernetes admission controller, operator, CLI client,
CRDs, and Lean 4 formal consensus models into /home/citizen/Projects/ARTIFACTS.
"""

import os
import sys
import json
import shutil
import hashlib
import tarfile
from pathlib import Path

REPO_ROOT = Path("/home/citizen/Projects/PrismΛV/library/PrismKUBE")
ARTIFACTS_DIR = Path("/home/citizen/Projects/ARTIFACTS")
VERSION = "0.1.0"

def compute_sha256(filepath: Path) -> str:
    hasher = hashlib.sha256()
    with open(filepath, "rb") as f:
        while chunk := f.read(65536):
            hasher.update(chunk)
    return hasher.hexdigest()

def package_bundle():
    print("📦 Assembling PrismKUBE Kubernetes bundle...")
    bundle_name = f"prismkube-v{VERSION}.tar.gz"
    bundle_out_path = ARTIFACTS_DIR / bundle_name

    staging_dir = Path("/tmp/prismkube_staging")
    if staging_dir.exists():
        shutil.rmtree(staging_dir)
    staging_dir.mkdir(parents=True, exist_ok=True)

    # 1. Manifest
    manifest = {
        "name": "prismkube",
        "version": VERSION,
        "description": "Cloud-Native Formal Invariant Admission Controller & Operator",
        "compiler": "PrismΞX (rustc 1.101.0-dev)",
        "formal_checker": "Lean 4 (v4.32.1 / v4.34.0)",
        "binaries": [
            "prismkube",
            "prismkube-admission",
            "prismkube-operator"
        ],
        "crds": [
            "prism.uor.foundation_proofcontexts.yaml",
            "prism.uor.foundation_workloadattestations.yaml",
            "prism.uor.foundation_agentcontracts.yaml"
        ]
    }
    with open(staging_dir / "prismkube-manifest.json", "w") as f:
        json.dump(manifest, f, indent=2)

    # 2. Binaries
    bin_dir = staging_dir / "bin"
    bin_dir.mkdir(parents=True, exist_ok=True)
    target_rel = REPO_ROOT / "target/release"
    for b in ["prismkube", "prismkube-admission", "prismkube-operator"]:
        shutil.copy2(target_rel / b, bin_dir / b)

    # 3. CRDs
    crds_dir = staging_dir / "crds"
    crds_dir.mkdir(parents=True, exist_ok=True)
    for crd in (REPO_ROOT / "apis/crds").glob("*.yaml"):
        shutil.copy2(crd, crds_dir / crd.name)

    # 4. Lean Formal Specifications
    proof_dir = staging_dir / "proof"
    proof_dir.mkdir(parents=True, exist_ok=True)
    for p in (REPO_ROOT / "proof").glob("*.lean"):
        shutil.copy2(p, proof_dir / p.name)

    # 5. Documentation
    shutil.copy2(REPO_ROOT / "README.md", staging_dir / "README.md")

    # 6. Compress tarball
    with tarfile.open(bundle_out_path, "w:gz") as tar:
        tar.add(staging_dir, arcname=f"prismkube-v{VERSION}")

    shutil.rmtree(staging_dir)
    sha256 = compute_sha256(bundle_out_path)
    size_mb = os.path.getsize(bundle_out_path) / (1024 * 1024)
    print(f"✅ PrismKUBE bundle created: {bundle_out_path} ({size_mb:.2f} MB, sha256: {sha256})")

    # Also deploy standalone CLI binary to ARTIFACTS
    shutil.copy2(target_rel / "prismkube", ARTIFACTS_DIR / "prismkube")
    shutil.copy2(target_rel / "prismkube-admission", ARTIFACTS_DIR / "prismkube-admission")
    shutil.copy2(target_rel / "prismkube-operator", ARTIFACTS_DIR / "prismkube-operator")

    return bundle_name, sha256

def update_artifacts_readme(bundle_name: str, bundle_sha: str):
    readme_path = ARTIFACTS_DIR / "README.md"
    content = ""
    if readme_path.exists():
        content = readme_path.read_text()

    entry = f"""
## PrismKUBE Release Bundle (PrismΞX Compiled)

- **PrismKUBE Cloud-Native Bundle**: [`{bundle_name}`]({bundle_name})
  - SHA-256: `{bundle_sha}`
  - Binaries: [`prismkube`](prismkube), [`prismkube-admission`](prismkube-admission), [`prismkube-operator`](prismkube-operator)
  - Features: Formal Proof Webhook Admission (`AdmissionReview/v1`), Invariant Reconciler Controller, Custom Resource Definitions (`PrismProofContext`, `PrismWorkloadAttestation`, `PrismAgentContract`), and Lean 4 `ClusterConsensus.lean`.
"""
    if "PrismKUBE Release Bundle" not in content:
        content += "\n" + entry
    else:
        import re
        content = re.sub(r"## PrismKUBE Release Bundle.*?(?=\n## |\Z)", entry.strip() + "\n", content, flags=re.DOTALL)

    readme_path.write_text(content)
    print(f"📝 Updated {readme_path}")

def main():
    ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
    bundle_name, bundle_sha = package_bundle()
    update_artifacts_readme(bundle_name, bundle_sha)
    print(f"🎉 PrismKUBE release artifacts deployed to {ARTIFACTS_DIR}.")

if __name__ == "__main__":
    main()
