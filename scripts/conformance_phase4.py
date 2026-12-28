#!/usr/bin/env python3
"""Smoke harness for Phase 4 (determinism + provenance) scripts — standalone criterion for Phase 5 promotion."""
import subprocess, sys, pathlib

SCRIPTS = pathlib.Path(__file__).resolve().parent

def run(script):
    cmd = ["bash", str(SCRIPTS / script)] if script.endswith(".sh") else [sys.executable, str(SCRIPTS / script)]
    res = subprocess.run(cmd, capture_output=True, text=True)
    if res.returncode != 0:
        print(f"FAIL {script} (exit {res.returncode}):\n{res.stdout}\n{res.stderr}", file=sys.stderr)
        sys.exit(res.returncode)
    print(res.stdout.strip())

# Run Phase 4 determinism + provenance (dry-run path already evidenced; this asserts they still run clean)
for s in ("phase4-determinism.sh", "phase4-provenance.sh"):
    run(s)

print("PHASE 4 SMOKE CONFORMANCE: OK")
sys.exit(0)
