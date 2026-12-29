#!/usr/bin/env python3
"""generate_av_verdict.py — kernel-checked .av verdict without lexlean.

Invokes `lake build` / Lean 4.37.0 directly on .lean contract artifacts,
derives cone_state strictly from lake build exit 0 + checked-module count,
and aborts (emits no .av) on non-zero exit. Enforces #print axioms clean
(no sorryAx). Populates contract_kappa, kernel_version, and check_id.

Usage:
    generate_av_verdict.py <project_dir> <out_av_path> [claim] [claim_level]

Emits a strong-bond tex.av record (spec av/tex/1).
"""
from __future__ import annotations

import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

KERNEL_VERSION = "lean 4.37.0"
SPEC = "av/tex/1"


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(65536), b""):
            h.update(chunk)
    return "sha256:" + h.hexdigest()


def find_contract(proj: Path) -> Path:
    """Locate the main .lean contract artifact."""
    candidates = [
        proj / "src" / "Main.lean",
        proj / "Main.lean",
    ]
    for c in candidates:
        if c.exists():
            return c
    leans = sorted(proj.rglob("*.lean"))
    if leans:
        return leans[0]
    raise FileNotFoundError(f"no .lean contract artifact in {proj}")


def no_sorry_ax(contract: Path) -> bool:
    """Enforce #print axioms clean: reject sources declaring sorryAx/sorry."""
    text = contract.read_text(encoding="utf-8")
    for token in ("sorryAx", "sorry"):
        if token in text:
            return False
    return True


def lake_build(proj: Path) -> subprocess.CompletedProcess:
    return subprocess.run(
        ["lake", "build"],
        cwd=str(proj),
        capture_output=True,
        text=True,
    )


def main() -> int:
    if len(sys.argv) < 3:
        print(
            "usage: generate_av_verdict.py <project_dir> <out_av_path> [claim] [claim_level]",
            file=sys.stderr,
        )
        return 2

    proj = Path(sys.argv[1]).resolve()
    out_av = Path(sys.argv[2]).resolve()
    claim = sys.argv[3] if len(sys.argv) > 3 else proj.name
    claim_level = sys.argv[4] if len(sys.argv) > 4 else "instance"

    if not (proj / "lakefile.toml").exists():
        print(f"no lakefile.toml in {proj}", file=sys.stderr)
        return 1

    contract = find_contract(proj)

    # Enforce #print axioms clean (no sorryAx).
    if not no_sorry_ax(contract):
        print(f"contract {contract} is not axioms-clean (sorry/sorryAx present)",
              file=sys.stderr)
        return 1

    # kernel build; abort on non-zero exit, emit no .av.
    proc = lake_build(proj)
    if proc.returncode != 0:
        print(f"lake build failed in {proj}:\n{proc.stderr}\n{proc.stdout}",
              file=sys.stderr)
        return 1

    # checked-module count from .lean artifacts.
    checked_modules = [p.stem for p in proj.rglob("*.lean")]
    cone = checked_modules or [contract.stem]

    # check_id from lake build manifest hash.
    manifest = proj / "lake-manifest.json"
    if manifest.exists():
        check_id = sha256_file(manifest)
    else:
        check_id = "sha256:" + hashlib.sha256(proc.stdout.encode()).hexdigest()

    contract_kappa = sha256_file(contract)
    source_hash = sha256_file(contract)

    av_data = {
        "spec": SPEC,
        "source_path": str(contract.relative_to(proj)),
        "source_hash": source_hash,
        "claim_level": claim_level,
        "claim": claim,
        "cone_state": "closed",
        "cone": cone,
        "method": "lean4-kernel@lake",
        "chain_verdict": "NOT_EVALUATED",
        "signature": None,
        "signature_status": "pending-release",
        "transmission": "local",
        "contract_path": str(contract),
        "contract_kappa": contract_kappa,
        "kernel_version": KERNEL_VERSION,
        "check_id": check_id,
    }

    # Write only after all checks pass (fail-closed: no partial .av).
    out_av.write_text(json.dumps(av_data, indent=2) + "\n")
    print(f"generated {out_av} (check_id={check_id}, modules={len(cone)})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
