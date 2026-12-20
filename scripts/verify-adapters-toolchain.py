import os
import shutil
import subprocess
import sys


def verify_adapter(path: str) -> tuple[str, str]:
    if os.path.isfile(os.path.join(path, "Cargo.toml")):
        res = subprocess.run(["cargo", "check", "--quiet"], cwd=path, capture_output=True, text=True)
        return ("PASS" if res.returncode == 0 else "FAIL", "cargo check")
    if os.path.isfile(os.path.join(path, "Makefile")):
        res = subprocess.run(["make", "-n"], cwd=path, capture_output=True, text=True)
        return ("PASS" if res.returncode == 0 else "FAIL", "make -n")
    if os.path.isfile(os.path.join(path, "go.mod")):
        if not shutil.which("go"):
            return ("MISSING_TOOLCHAIN", "go")
        res = subprocess.run(["go", "build", "./..."], cwd=path, capture_output=True, text=True)
        return ("PASS" if res.returncode == 0 else "FAIL", "go build")
    if os.path.isfile(os.path.join(path, "lexlean.toml")):
        if not shutil.which("lexlean"):
            return ("MISSING_TOOLCHAIN", "lexlean")
        res = subprocess.run(["lexlean", "check"], cwd=path, capture_output=True, text=True)
        return ("PASS" if res.returncode == 0 else "FAIL", "lexlean check")
    return ("SPEC_ONLY", "none")


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    adapters_root = os.path.abspath(os.path.join(here, "..", "..", "..", "02_crates", "av-adapters"))
    dirs = sorted(d for d in os.listdir(adapters_root) if d.startswith("pirtm_") and os.path.isdir(os.path.join(adapters_root, d)))
    counts = {"PASS": 0, "FAIL": 0, "MISSING_TOOLCHAIN": 0, "SPEC_ONLY": 0}
    for d in dirs:
        status, tool = verify_adapter(os.path.join(adapters_root, d))
        counts[status] += 1
        print(f"  {d}: {status} ({tool})")
    print(f"ADAPTER TOOLCHAIN SUMMARY: {counts}")
    return 1 if counts["FAIL"] > 0 else 0


if __name__ == "__main__":
    sys.exit(main())
