#!/usr/bin/env python3
"""Phase 8: End-to-end NANDA Attestation conformance close."""
import subprocess
import sys
import pathlib

SCRIPTS_DIR = pathlib.Path(__file__).resolve().parent


def run(script: str) -> None:
    res = subprocess.run([sys.executable, str(SCRIPTS_DIR / script)], capture_output=True, text=True)
    if res.returncode != 0:
        print(f"FAIL {script} (exit {res.returncode}):\n{res.stdout}\n{res.stderr}", file=sys.stderr)
        sys.exit(res.returncode)
    print(res.stdout.strip())


def main() -> int:
    for s in (
        "test-project-kappa.py",
        "test-kappa-schema.py",
        "test-agentfacts-schema.py",
        "emit_agentfacts.py",
        "test-emit-agentfacts.py",
        "conformance_phase4.py",
        "test-delta-chain.py",
        "test-least-disclosure.py",
        "test-bridge-gate.py",
    ):
        run(s)
    print("NANDA E2E CONFORMANCE CLOSE PASS (chain_verdict: NOT_EVALUATED preserved)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
