#!/usr/bin/env bash
set -euo pipefail

# Fail-closed repository audit script for apps/.av (canonical gate — only .av subtree)
AV_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
echo "Auditing ${AV_DIR}"

EXPECTED_PATHS=(
  "CONSTITUTION.md"
  "keys/ml-dsa-87-public.pem"
  "contracts/FEDERATION-PROTOCOL.md"
  "contracts/manifest.json"
  "library/manifest.json"
)

for rel_path in "${EXPECTED_PATHS[@]}"; do
  target="${AV_DIR}/${rel_path}"
  if [[ ! -e "${target}" ]]; then
    echo "AUDIT FAIL: missing required path: ${rel_path}" >&2
    exit 1
  fi
done

python3 - "${AV_DIR}" << 'PYEOF'
import hashlib
import json
import os
import re
import sys

av_dir = sys.argv[1]


def canonical_md_sha256(path: str) -> str:
    with open(path, "r", encoding="utf-8") as f:
        raw = f.read().lstrip("\ufeff")
    lines = [line.rstrip() for line in raw.replace("\r\n", "\n").split("\n")]
    canonical = "\n".join(lines).rstrip("\n") + "\n"
    return "sha256:" + hashlib.sha256(canonical.encode("utf-8")).hexdigest()


def file_sha256(path: str) -> str:
    with open(path, "rb") as f:
        return "sha256:" + hashlib.sha256(f.read()).hexdigest()


with open(os.path.join(av_dir, "contracts", "manifest.json"), "r", encoding="utf-8") as f:
    contracts_manifest = json.load(f)

warnings = 0
for entry in contracts_manifest.get("entries", []):
    name = entry["name"]
    etype = entry.get("type")
    path = os.path.join(av_dir, "contracts", name)
    if not os.path.exists(path):
        print(f"AUDIT FAIL: contracts/manifest.json entry missing on disk: contracts/{name}", file=sys.stderr)
        sys.exit(1)

    if etype == "contract":
        with open(path, "r", encoding="utf-8") as f:
            data = json.load(f)
        src = data.get("source_path")
        src_hash = data.get("source_hash")
        if src or src_hash:
            if not (src and src_hash):
                print(f"AUDIT FAIL: contracts/{name} has partial source_path/source_hash bind", file=sys.stderr)
                sys.exit(1)
            src_path = os.path.join(av_dir, "contracts", src)
            if not os.path.exists(src_path):
                print(f"AUDIT FAIL: orphaned .av contracts/{name} -> missing source contracts/{src}", file=sys.stderr)
                sys.exit(1)
            actual = canonical_md_sha256(src_path)
            if actual != src_hash:
                print(
                    f"AUDIT FAIL: stale bind in contracts/{name}: expected {src_hash}, got {actual}",
                    file=sys.stderr,
                )
                sys.exit(1)
        else:
            print(f"AUDIT WARN: contracts/{name} has no source_hash bind yet", file=sys.stderr)
            warnings += 1

    elif etype == "spec" and name.endswith(".md"):
        with open(path, "r", encoding="utf-8") as f:
            head = "\n".join(f.read().splitlines()[:20])
        m_anchor = re.search(r"^anchor:\s*(.+)$", head, re.MULTILINE)
        m_kappa = re.search(r"^anchor_kappa:\s*(sha256:[0-9a-fA-F]+)$", head, re.MULTILINE)
        if m_anchor or m_kappa:
            if not (m_anchor and m_kappa):
                print(f"AUDIT FAIL: contracts/{name} has partial anchor/anchor_kappa header", file=sys.stderr)
                sys.exit(1)
            anchor_name = m_anchor.group(1).strip()
            anchor_path = os.path.join(av_dir, "contracts", anchor_name)
            if not os.path.exists(anchor_path):
                print(f"AUDIT FAIL: contracts/{name} -> missing anchor contracts/{anchor_name}", file=sys.stderr)
                sys.exit(1)
            with open(anchor_path, "r", encoding="utf-8") as af:
                anchor_doc = json.load(af)
            jcs_bytes = json.dumps(anchor_doc, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
            actual_kappa = "sha256:" + hashlib.sha256(jcs_bytes).hexdigest()
            expected_kappa = m_kappa.group(1).strip().lower()
            claim_kappa = str(anchor_doc.get("claim_kappa", "")).lower()
            if expected_kappa not in (actual_kappa, claim_kappa):
                print(f"AUDIT FAIL: contracts/{name} anchor_kappa {expected_kappa} != {actual_kappa} (and != claim_kappa {claim_kappa})", file=sys.stderr)
                sys.exit(1)
            actual = file_sha256(anchor_path)
            if actual != m_kappa.group(1).strip():
                print(
                    f"AUDIT FAIL: stale reverse bind in contracts/{name}: expected {m_kappa.group(1).strip()}, got {actual}",
                    file=sys.stderr,
                )
                sys.exit(1)
        else:
            print(f"AUDIT WARN: unanchored spec contracts/{name}", file=sys.stderr)
            warnings += 1


import glob

VALID_PAIR = {
    "open_under_budget": "budget",
    "invalid_object": "proof_object",
    "unattempted": "workflow",
    "unreachable": "fragment",
}

att_checked = 0
for att_path in sorted(glob.glob(os.path.join(av_dir, "attestations", "*.json"))):
    with open(att_path, "r", encoding="utf-8") as f:
        att = json.load(f)
    if "cone_state" not in att:
        continue
    att_checked += 1
    cs = att["cone_state"]
    if cs in VALID_PAIR:
        if att.get("parameter") != VALID_PAIR[cs]:
            print(f"AUDIT FAIL: {att_path} invalid (cone_state={cs}, parameter={att.get('parameter')})", file=sys.stderr)
            sys.exit(1)
    elif cs in ("closed", "closed_negation"):
        if not isinstance(att.get("cone"), list) or len(att["cone"]) == 0:
            print(f"AUDIT FAIL: {att_path} closed state requires non-empty cone", file=sys.stderr)
            sys.exit(1)
    else:
        print(f"AUDIT FAIL: {att_path} unknown cone_state={cs}", file=sys.stderr)
        sys.exit(1)
    if str(att.get("claim_id", "")).startswith("gov-") and att.get("claim_level") != "universal":
        print(f"AUDIT FAIL: {att_path} gov-* claim must have claim_level='universal'", file=sys.stderr)
        sys.exit(1)
    if "chain_verdict" not in att:
        print(f"AUDIT FAIL: {att_path} missing chain_verdict", file=sys.stderr)
        sys.exit(1)
    if not att.get("method"):
        print(f"AUDIT FAIL: {att_path} missing method", file=sys.stderr)
        sys.exit(1)
    for kfield in ("claim_kappa", "theory_kappa"):
        val = att.get(kfield, "")
        if not re.match(r"^sha256:[0-9a-f]{64}$", val):
            print(f"AUDIT FAIL: {att_path} invalid {kfield}={val}", file=sys.stderr)
            sys.exit(1)
    sdoc = att.get("source_doc")
    shash = att.get("source_hash")
    if sdoc or shash:
        if not (sdoc and shash):
            print(f"AUDIT FAIL: {att_path} partial source_doc/source_hash", file=sys.stderr)
            sys.exit(1)
        spath = os.path.join(av_dir, sdoc)
        if not os.path.exists(spath):
            print(f"AUDIT FAIL: {att_path} missing source_doc {sdoc}", file=sys.stderr)
            sys.exit(1)
        actual = canonical_md_sha256(spath)
        if actual != shash:
            print(f"AUDIT FAIL: {att_path} stale source_hash: expected {shash}, got {actual}", file=sys.stderr)
            sys.exit(1)
    if att.get("cone_state") in ("closed", "closed_negation") and "sorryAx" in att.get("cone", []):
        print(f"AUDIT FAIL: {att_path} closed verdict contains sorryAx in cone", file=sys.stderr)
        sys.exit(1)

print(f"Verified {att_checked} cone_state attestation record(s) in attestations/.")

with open(os.path.join(av_dir, "library", "manifest.json"), "r", encoding="utf-8") as f:
    library_manifest = json.load(f)

for comp in library_manifest.get("components", []):
    name = comp["name"]
    av_path = os.path.join(av_dir, "library", f"{name}.av")
    if not os.path.exists(av_path):
        print(f"AUDIT FAIL: library/manifest.json component missing .av artifact: library/{name}.av", file=sys.stderr)
        sys.exit(1)
    with open(av_path, "r", encoding="utf-8") as af:
        av_data = json.load(af)
    # Validate library anchor source_path resolution + source_hash bind
    src = av_data.get("source_path")
    src_hash = av_data.get("source_hash")
    if src or src_hash:
        if not (src and src_hash):
            print(f"AUDIT WARN: library/{name}.av has partial source_path/source_hash bind", file=sys.stderr)
            warnings += 1
        elif not os.path.exists(os.path.join(av_dir, src)):
            print(f"AUDIT WARN: library/{name}.av -> missing source {src}", file=sys.stderr)
            warnings += 1
        else:
            actual = file_sha256(os.path.join(av_dir, src))
            if actual != src_hash:
                print(
                    f"AUDIT FAIL: stale bind in library/{name}.av: expected {src_hash}, got {actual}",
                    file=sys.stderr,
                )
                sys.exit(1)
    else:
        print(f"AUDIT WARN: library/{name}.av has no source_hash bind yet", file=sys.stderr)
        warnings += 1
    mod_rec = av_data.get("modification_record")
    if mod_rec is not None:
        for req in ("base_seal", "diff_hash", "signer", "reason", "date"):
            if not mod_rec.get(req):
                print(f"AUDIT FAIL: library/{name}.av modification_record missing {req}", file=sys.stderr)
                sys.exit(1)

print(
    f"Verified {len(contracts_manifest.get('entries', []))} manifest entries (39 files + 1 subdir), "
    f"{len(library_manifest.get('components', []))} library/manifest.json components "
    f"({warnings} binding warnings)."
)
PYEOF

python3 "${AV_DIR}/scripts/test-verdict-schema.py"
python3 "${AV_DIR}/scripts/test-document-schema.py"
python3 "${AV_DIR}/scripts/test-tex-schema.py"
python3 "${AV_DIR}/scripts/test-container-schema.py"
python3 "${AV_DIR}/scripts/test-bytecode-schema.py"
python3 "${AV_DIR}/scripts/test-kappa-schema.py"
python3 "${AV_DIR}/scripts/test-mcp-parity.py"
node "${AV_DIR}/scripts/verify-kappa-bundle.mjs" "${AV_DIR}/attestations/kappa-locking.json.sig" "${AV_DIR}/keys/ml-dsa-87-public.pem"
node "${AV_DIR}/scripts/verify-kappa-bundle.mjs" "${AV_DIR}/attestations/kappa-non-locking.json.sig" "${AV_DIR}/keys/ml-dsa-87-public.pem"
cargo test -p av-sdk --quiet
echo "Audit checks passed."
