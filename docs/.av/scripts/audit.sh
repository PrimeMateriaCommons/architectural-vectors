#!/usr/bin/env bash
set -euo pipefail

# Fail-closed audit for the docs/.av (ADR documentation) chain.
# Resolves all paths relative to this chain root (docs/.av/), independent
# of the library audit at .av/scripts/audit.sh.
AV_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "Auditing docs/.av chain at ${AV_DIR}"

MANIFEST="${AV_DIR}/contracts/manifest.json"
ARTIFACTS="${AV_DIR}/artifacts.av"

for f in "${MANIFEST}" "${ARTIFACTS}"; do
  if [[ ! -e "${f}" ]]; then
    echo "AUDIT FAIL: missing required file: ${f}" >&2
    exit 1
  fi
done

python3 - "${AV_DIR}" << 'PYEOF'
import hashlib, json, os, re, sys

av_dir = sys.argv[1]


def canonical_md_sha256(path):
    with open(path, "r", encoding="utf-8") as f:
        raw = f.read().lstrip("\ufeff")
    lines = [line.rstrip() for line in raw.replace("\r\n", "\n").split("\n")]
    canonical = "\n".join(lines).rstrip("\n") + "\n"
    return "sha256:" + hashlib.sha256(canonical.encode("utf-8")).hexdigest()


# --- S1: fields bind -------------------------------------------------
with open(os.path.join(av_dir, "contracts", "manifest.json"), "r", encoding="utf-8") as f:
    manifest = json.load(f)

assert manifest.get("schema") == "av/contracts-manifest/v1", "bad manifest schema"
assert manifest.get("scope") == "adr-docs", "bad manifest scope"
assert manifest.get("verdict") == "NOT_EVALUATED", "bad manifest verdict"

contracts = manifest.get("contracts", [])
expected_ids = [f"ADR-{i:03d}" for i in range(1, 7)]
actual_ids = [c["id"] for c in contracts]
assert actual_ids == expected_ids, f"contract ids {actual_ids} != {expected_ids}"

contract_hashes = {}
for entry in contracts:
    cid = entry["id"]
    cpath = os.path.join(av_dir, entry["contract_path"])
    if not os.path.exists(cpath):
        print(f"AUDIT FAIL: manifest contract missing on disk: {entry['contract_path']}", file=sys.stderr)
        sys.exit(1)
    with open(cpath, "r", encoding="utf-8") as f:
        cdata = json.load(f)
    assert cdata.get("schema") == "av/adr-contract/v1", f"bad contract schema for {cid}"
    assert cdata.get("id") == cid, f"contract id mismatch {cid}"
    assert cdata.get("scope") == "adr-docs", f"contract {cid} scope != adr-docs"
    assert cdata.get("verdict") == "NOT_EVALUATED", f"contract {cid} verdict != NOT_EVALUATED"
    # anchor_kappa is canonical from the repo root: docs/.av/<cid>.av
    assert cdata.get("anchor_kappa") == f"docs/.av/{cid}.av", f"contract {cid} anchor_kappa not canonical"

    # source_path / source_hash must bind together
    src = cdata.get("source_path")
    src_hash = cdata.get("source_hash")
    if src or src_hash:
        assert src and src_hash, f"contract {cid} partial source_path/source_hash bind"
        src_path = os.path.normpath(os.path.join(av_dir, src))
        if not os.path.exists(src_path):
            print(f"AUDIT FAIL: orphaned contract {cid} -> missing source {src}", file=sys.stderr)
            sys.exit(1)
        actual = canonical_md_sha256(src_path)
        if actual != src_hash:
            print(f"AUDIT FAIL: stale bind in {cid}: expected {src_hash}, got {actual}", file=sys.stderr)
            sys.exit(1)
        contract_hashes[cid] = src_hash
    else:
        print(f"AUDIT WARN: contract {cid} has no source_hash bind yet", file=sys.stderr)

# --- S4: artifacts.av catalog matches manifest -----------------------
with open(os.path.join(av_dir, "artifacts.av"), "r", encoding="utf-8") as f:
    artifacts = json.load(f)

assert artifacts.get("schema") == "av/artifacts/v1", "bad artifacts schema"
assert artifacts.get("scope") == "adr-docs", "bad artifacts scope"
assert artifacts.get("verdict") == "NOT_EVALUATED", "bad artifacts verdict"

lp = artifacts.get("layered_predecessor", {})
assert lp.get("chain") == ".av", "layered_predecessor.chain != .av"
dag_root = lp.get("dag_root", "")
assert re.match(r"^sha256:[0-9a-f]{64}$", dag_root), f"layered_predecessor.dag_root invalid: {dag_root}"

art_artifacts = artifacts.get("artifacts", {})
for cid in expected_ids:
    assert cid in art_artifacts, f"artifacts.av missing artifact {cid}"
    a = art_artifacts[cid]
    assert a.get("contract") == f"{cid}.av", f"artifacts {cid} contract path mismatch"
    if cid in contract_hashes:
        assert a.get("source_hash") == contract_hashes[cid], f"artifacts {cid} source_hash != manifest {cid}"
    assert a.get("verdict") == "NOT_EVALUATED", f"artifacts {cid} verdict != NOT_EVALUATED"

layer = artifacts.get("layer_semantics", {})
assert layer.get("S6") == "N/A (static document, no runtime)", "S6 layer semantics missing"

print(f"AUDIT PASS: {len(contracts)} contracts, source_hash binds verified, artifacts.av catalog matches, layered_predecessor pinned at authoring.")
PYEOF

echo "Audit checks passed."
