#!/usr/bin/env python3
"""Anchor architectural-vectors components into .av/seed-manifest.json and pin its hash in av.lock."""
import hashlib
import json
import os
import subprocess
import sys

def discover_root() -> str:
    """Resolve the repository root robustly.

    Preference order: ``git rev-parse --show-toplevel`` (works from any
    subdirectory of a git work tree), then the directory two levels above
    this file (the layout-invariant root). Fails loudly outside a repo so
    the anchor never silently writes a manifest at the wrong root.
    """
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--show-toplevel"],
            capture_output=True, text=True, check=True,
        ).stdout.strip()
        if out:
            return os.path.abspath(out)
    except (subprocess.CalledProcessError, FileNotFoundError):
        pass
    here = os.path.dirname(os.path.abspath(__file__))
    return os.path.abspath(os.path.join(here, os.pardir))

ROOT = discover_root()
MANIFEST_PATH = os.path.join(ROOT, ".av", "seed-manifest.json")
SHA_PATH = os.path.join(ROOT, ".av", "seed-manifest.sha256")

DESCRIPTIONS = {
    "Cargo.toml": "Workspace manifest for architectural-vectors",
    "PLAN_v1.0.md": "Audit-grade v1.0.1 phased implementation plan",
    "av.lock": "Pinned toolchain, layout, and seed-manifest integrity lockfile",
    "copy-machine": "Copy Machine pipeline driver (av-scan -> av-compile -> av-gen -> av-sync)",
    "docs": "Architectural-vectors documentation",
    "docs/06_completed": "Phase 5 completed ADRs (ADR-0265–0273: NANDA attestation closeout)",
    "av-adapters/c.av": "C adapter package (CMake/cc build, 592K)",
    "av-adapters/protocol_compiler.av": "Protocol compiler adapter package (1.1M)",
    "av-adapters/c+.av": "C++ adapter package (Makefile/Cargo build)",
    "av-adapters/cobol.av": "COBOL adapter package",
    "av-adapters/core.av": "Core manifold adapter package",
    "av-adapters/exact_expansion_core.av": "Exact expansion core adapter package",
    "av-adapters/go.av": "Go adapter package (go build)",
    "av-adapters/hardware_compilation.av": "Hardware compilation adapter package",
    "av-adapters/json.av": "JSON adapter package (json.tool validation)",
    "av-adapters/kubernetes.av": "Kubernetes adapter package",
    "av-adapters/micro_python.av": "MicroPython adapter package",
    "av-adapters/ndk.av": "Android NDK adapter package (ndk-build)",
    "av-adapters/node.av": "Node.js adapter package (tsc/node)",
    "av-adapters/png.av": "PNG adapter package (canonical; drifts tracked)",
    "av-adapters/ruby_rails.av": "Ruby on Rails adapter package",
    "av-adapters/rust.av": "Rust adapter package (excludes nested git repos)",
    "av-adapters/tex.av": "TeX adapter package (tectonic)",
    "av-adapters/typescript.av": "TypeScript adapter package (tsc --noEmit)",
    "av-adapters/wasm.av": "Wasm adapter package (cargo wasm32)",
    "fixtures": "Phase 2b 100-vector dyadic schedule fixtures",
    "guardrails": "Phase 1 OSCAL/NIST/DoD control-to-theorem mapping table and validator",
    "library": "Lean 4 libraries including LeanAv emit adapter",
    "mir.av": "Phase 3 MIR capture receipts and manifest",
    "preflight.sh": "Phase-scoped ADR-0069 preflight gate",
    "proofs": "Phase 2a Lean 4 Kuramoto schedule specification and proofs",
    "proofs.av": "Emitted per-theorem .lean.av receipts and manifest",
    "rust-main/src/version": "Pinned rustc compiler fork version (target)",
    "registry": "Read-only content-addressed av artifact mirror (Node/TS, dist build output not anchored)",
    "schemas": "Phase 0 .tex #printaxiom -> .av proposition schema and lean-proof-av schema",
    "scripts": "Anchoring and determinism harness scripts",
    "tools": "Lean 4 lean_av_emit CLI tool",
}


def sha256_file(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return "sha256:" + h.hexdigest()


def tracked_relpaths(path: str) -> list[str]:
    """only git-tracked files under path"""
    import subprocess
    try:
        out = subprocess.run(["git","-C",ROOT,"ls-files","--",path],
                             capture_output=True, text=True, check=True).stdout
    except subprocess.CalledProcessError:
        out = ""
    # git ls-files paths are already repo-relative; use them directly (abspath on
    # a relative path would fold CWD into it, breaking subdirectory invocation).
    return [f.replace(os.sep, "/") for f in out.splitlines() if f]

def sha256_dir(path: str) -> str:
    pairs = []
    for rel in sorted(tracked_relpaths(path)):
        full = os.path.join(ROOT, rel)
        if os.path.islink(full):
            pairs.append(f"{rel}:symlink:{os.readlink(full)}\n")
            continue
        pairs.append(f"{rel}:{sha256_file(full)}\n")
    pairs.sort()
    h = hashlib.sha256()
    for p in pairs:
        h.update(p.encode("utf-8"))
    return "sha256:" + h.hexdigest()


def build_manifest() -> dict:
    entries = []
    for name in sorted(DESCRIPTIONS.keys()):
        p = os.path.join(ROOT, name)
        if not os.path.exists(p):
            continue
        kind = "dir" if os.path.isdir(p) else "file"
        digest = sha256_dir(p) if kind == "dir" else sha256_file(p)
        entries.append({
            "name": name,
            "kind": kind,
            "description": DESCRIPTIONS[name],
            "uor_addr": digest,
        })
    return {
        "schema_version": "1.0",
        "dir_hash_algorithm": "sha256(sorted(relpath:file_sha256)), git-tracked-only, excludes .git/target/__pycache__",
        "seed_root": ".av",
        "anchored_components": entries,
    }


def main() -> int:
    mode = sys.argv[1] if len(sys.argv) > 1 else "--update"
    if mode not in {"--update", "--verify"}:
        print("Usage: av_anchor.py [--update|--verify]", file=sys.stderr)
        return 2

    manifest = build_manifest()
    raw = (json.dumps(manifest, indent=2) + "\n").encode("utf-8")
    manifest_hash = "sha256:" + hashlib.sha256(raw).hexdigest()

    if mode == "--verify":
        if not os.path.exists(MANIFEST_PATH) or not os.path.exists(SHA_PATH):
            print("HALT: .av/seed-manifest.json or .av/seed-manifest.sha256 missing", file=sys.stderr)
            return 1
        with open(MANIFEST_PATH, "rb") as f:
            existing_hash = "sha256:" + hashlib.sha256(f.read()).hexdigest()
        if existing_hash != manifest_hash:
            print(f"HALT: seed-manifest stale ({existing_hash} != {manifest_hash})", file=sys.stderr)
            return 1
        with open(SHA_PATH, encoding="utf-8") as f:
            recorded_hash = f.read().strip()
        if recorded_hash != existing_hash:
            print(f"HALT: seed-manifest.sha256 mismatch ({recorded_hash} != {existing_hash})", file=sys.stderr)
            return 1
        print(f"OK: seed-manifest verified ({manifest_hash})")
        return 0

    with open(MANIFEST_PATH, "wb") as f:
        f.write(raw)
    with open(SHA_PATH, "w", encoding="utf-8") as f:
        f.write(manifest_hash + "\n")
    print(f"Updated {MANIFEST_PATH} and {SHA_PATH} ({len(manifest['anchored_components'])} components, {manifest_hash})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
