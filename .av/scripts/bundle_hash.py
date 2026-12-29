"""Deterministic bundle-hash recipe and live verifier for 02_crates/av-adapters/pirtm_*."""

import hashlib
import json
import os
import sys

_SKIP_DIRS = frozenset({"target", ".git", "vendor", ".lexlean", "__pycache__", "node_modules"})


def compute_adapters_bundle_hash(adapters_root: str) -> tuple[str, int]:
    """Compute sha256 over sorted '<rel_path> sha256:<file_hex>\\n' lines for all non-.av files in pirtm_*."""
    entries = []
    for entry in sorted(os.listdir(adapters_root)):
        if not entry.startswith("pirtm_"):
            continue
        base_dir = os.path.join(adapters_root, entry)
        if not os.path.isdir(base_dir):
            continue
        for dirpath, dirnames, filenames in os.walk(base_dir):
            dirnames[:] = sorted(d for d in dirnames if d not in _SKIP_DIRS)
            for fn in sorted(filenames):
                if fn.endswith(".av"):
                    continue
                full = os.path.join(dirpath, fn)
                rel = os.path.relpath(full, adapters_root).replace(os.sep, "/")
                h = hashlib.sha256(open(full, "rb").read()).hexdigest()
                entries.append(f"{rel} sha256:{h}\n")

    entries.sort()
    digest = hashlib.sha256("".join(entries).encode("utf-8")).hexdigest()
    return f"sha256:{digest}", len(entries)


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    adapters_root = os.path.abspath(os.path.join(here, "..", "..", "..", "02_crates", "av-adapters"))
    snap_path = os.path.join(adapters_root, "BUNDLE-HASH-SNAPSHOT.json")

    actual_hash, count = compute_adapters_bundle_hash(adapters_root)

    if "--emit" in sys.argv:
        snap = {
            "schema": "prism/av-bundle-snapshot/1",
            "recipe": "sorted_relpath_sha256_nl",
            "scope": "02_crates/av-adapters/pirtm_* (excluding .av, target, .git, vendor, .lexlean, __pycache__, node_modules)",
            "file_count": count,
            "bundle_hash": actual_hash,
            "supersedes": "sha256:d30b2e7411245bbb7083087814dc90101e1be52e90d93dfcd73f4be0573975eb",
        }
        with open(snap_path, "w", encoding="utf-8") as f:
            f.write(json.dumps(snap, sort_keys=True, indent=2) + "\n")
        print(f"BUNDLE SNAPSHOT EMITTED: {count} files, {actual_hash}")
        return 0

    if not os.path.isfile(snap_path):
        print("AUDIT FAIL: bundle hash snapshot missing", file=sys.stderr)
        return 1
    recorded = json.load(open(snap_path, "r", encoding="utf-8")).get("bundle_hash")
    if actual_hash != recorded:
        print(f"AUDIT FAIL: bundle hash stale ({actual_hash} != {recorded})", file=sys.stderr)
        return 1

    print(f"BUNDLE HASH PASS: {count} adapter files verified ({actual_hash}).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
