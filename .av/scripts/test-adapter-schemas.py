import glob
import os
import re
import sys

_HEADER_RE = re.compile(
    r"^av:\s+PIRTM-AV\s+1\s+sha256:[0-9a-f]{64}\s+sha256:[0-9a-f]{64}\s+sha256:[0-9a-f]{64}$"
)


def validate_pirtm_av(path: str, expected_adapter: str) -> None:
    lines = [ln.rstrip("\n") for ln in open(path, "r", encoding="utf-8")]
    if not lines or not _HEADER_RE.match(lines[0]):
        raise ValueError(f"{path}: invalid PIRTM-AV 1 header")
    if "end:" not in lines:
        raise ValueError(f"{path}: missing 'end:' terminator")
    if not any(ln.strip() == f'adapter: "{expected_adapter}"' for ln in lines):
        raise ValueError(f"{path}: missing or mismatched adapter: \"{expected_adapter}\"")


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    adapters_root = os.path.abspath(os.path.join(here, "..", "..", "..", "..", "crates", "av-adapters"))
    av_files = sorted(glob.glob(os.path.join(adapters_root, "pirtm_*", "*.av")))
    if len(av_files) != 20:
        raise AssertionError(f"Expected 20 adapter .av files, found {len(av_files)}")

    for path in av_files:
        adapter_dir = os.path.basename(os.path.dirname(path))
        validate_pirtm_av(path, adapter_dir)

    print(f"ADAPTER SCHEMAS PASS: {len(av_files)}/20 PIRTM-AV 1 records verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
