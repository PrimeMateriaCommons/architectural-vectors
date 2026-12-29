#!/usr/bin/env python3
"""Fail-closed synthetic test for the .md-side anchor_kappa path exercised by audit.sh.

The audit.sh spec-anchor logic:
  - reads "anchor:" and "anchor_kappa:" from a .md header (first 20 lines)
  - anchor_kappa must equal JCS(anchor) OR anchor.claim_kappa (acceptance check 1)
  - AND anchor_kappa must equal the .av anchor file's SHA-256 (reverse bind, check 2)

Contract pinned by this test: anchor_kappa == the .av file's JCS kappa, which requires
the .av file to contain exactly the JCS-canonical bytes (no trailing newline) so its
file SHA equals the JCS kappa. A trailing newline or indent-2 formatting makes the
two hashes diverge and the reverse bind FAILs — asserted in Case C.

No real .md carries anchor_kappa today (0 files), so this test pins the logic with a
real .md + real .av pair in a temp dir. It does NOT fabricate repository evidence;
it exercises the check that would run when the first real case appears.
"""
import hashlib
import json
import os
import re
import sys
import tempfile


def canonical_md_sha256(path: str) -> str:
    with open(path, "r", encoding="utf-8") as f:
        raw = f.read().lstrip("\ufeff")
    lines = [line.rstrip() for line in raw.replace("\r\n", "\n").split("\n")]
    canonical = "\n".join(lines).rstrip("\n") + "\n"
    return "sha256:" + hashlib.sha256(canonical.encode("utf-8")).hexdigest()


def file_sha256(path: str) -> str:
    with open(path, "rb") as f:
        return "sha256:" + hashlib.sha256(f.read()).hexdigest()


def jcs_kappa(anchor_doc: dict) -> str:
    jcs = json.dumps(anchor_doc, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
    return "sha256:" + hashlib.sha256(jcs).hexdigest()


def verify_spec_anchor(md_path: str, av_path: str):
    """Mirror of audit.sh spec-anchor branch. Returns (status, reason)."""
    head = "\n".join(open(md_path, encoding="utf-8").read().splitlines()[:20])
    m_anchor = re.search(r"^anchor:\s*(.+)$", head, re.MULTILINE)
    m_kappa = re.search(r"^anchor_kappa:\s*(sha256:[0-9a-fA-F]+)$", head, re.MULTILINE)
    if m_anchor or m_kappa:
        if not (m_anchor and m_kappa):
            return "FAIL", "partial anchor/anchor_kappa header"
        anchor_name = m_anchor.group(1).strip()
        if not os.path.exists(av_path):
            return "FAIL", f"missing anchor contracts/{anchor_name}"
        anchor_doc = json.load(open(av_path, encoding="utf-8"))
        actual_kappa = jcs_kappa(anchor_doc)
        expected_kappa = m_kappa.group(1).strip().lower()
        claim_kappa = str(anchor_doc.get("claim_kappa", "")).lower()
        if expected_kappa not in (actual_kappa, claim_kappa):
            return "FAIL", f"anchor_kappa {expected_kappa} != {actual_kappa} (claim {claim_kappa})"
        actual = file_sha256(av_path)
        if actual != m_kappa.group(1).strip():
            return "FAIL", f"stale reverse bind: expected {m_kappa.group(1).strip()}, got {actual}"
        return "ACCEPT", ""
    return "WARN", "unanchored spec"


def _write_anchors(tmpd, anchor_doc):
    """Serialize .av as bare JCS so its file SHA == JCS kappa (the valid encoding)."""
    av_path = os.path.join(tmpd, "synth.av")
    with open(av_path, "w", encoding="utf-8") as f:
        f.write(json.dumps(anchor_doc, sort_keys=True, separators=(",", ":")))
    assert file_sha256(av_path) == jcs_kappa(anchor_doc), "fixture: av file SHA must equal JCS kappa"
    return av_path, jcs_kappa(anchor_doc)


def main() -> int:
    # Case A: anchor_kappa == JCS kappa == .av file SHA -> ACCEPT
    with tempfile.TemporaryDirectory() as t:
        anchor = {"schema": "prism/av-contract/1", "contract_id": "synth", "claim_kappa": "sha256:" + "b" * 64}
        av_path, kappa = _write_anchors(t, anchor)
        md_path = os.path.join(t, "spec.md")
        with open(md_path, "w", encoding="utf-8") as f:
            f.write("# Synthetic Spec\n\nanchor: synth.av\nanchor_kappa: " + kappa + "\n")
        status, reason = verify_spec_anchor(md_path, av_path)
        assert status == "ACCEPT", (status, reason)

    # Case B: stale reverse bind (anchor_kappa wrong, not JCS/claim) -> FAIL
    with tempfile.TemporaryDirectory() as t:
        anchor = {"schema": "prism/av-contract/1", "contract_id": "synth", "claim_kappa": "sha256:" + "b" * 64}
        av_path, kappa = _write_anchors(t, anchor)
        md_path = os.path.join(t, "spec.md")
        with open(md_path, "w", encoding="utf-8") as f:
            f.write("# Synthetic Spec\n\nanchor: synth.av\nanchor_kappa: sha256:" + "0" * 64 + "\n")
        status, reason = verify_spec_anchor(md_path, av_path)
        assert status == "FAIL", (status, reason)
        assert "anchor_kappa" in reason, reason

    # Case C: anchor_kappa == JCS kappa but .av file has trailing newline -> reverse bind FAILs
    with tempfile.TemporaryDirectory() as t:
        anchor = {"schema": "prism/av-contract/1", "contract_id": "synth", "claim_kappa": "sha256:" + "b" * 64}
        av_path = os.path.join(t, "synth.av")
        with open(av_path, "w", encoding="utf-8") as f:
            f.write(json.dumps(anchor, sort_keys=True, separators=(",", ":")) + "\n")
        kappa = jcs_kappa(anchor)
        assert file_sha256(av_path) != kappa, "fixture: trailing newline must break file-SHA==JCS"
        md_path = os.path.join(t, "spec.md")
        with open(md_path, "w", encoding="utf-8") as f:
            f.write("# Synthetic Spec\n\nanchor: synth.av\nanchor_kappa: " + kappa + "\n")
        status, reason = verify_spec_anchor(md_path, av_path)
        assert status == "FAIL", (status, reason)
        assert "stale reverse bind" in reason, reason

    # Case D: partial header (only anchor_kappa, no anchor) -> FAIL
    with tempfile.TemporaryDirectory() as t:
        md_path = os.path.join(t, "spec.md")
        with open(md_path, "w", encoding="utf-8") as f:
            f.write("# Synthetic Spec\n\nanchor_kappa: sha256:" + "a" * 64 + "\n")
        status, reason = verify_spec_anchor(md_path, os.path.join(t, "synth.av"))
        assert status == "FAIL", (status, reason)

    # Case E: no anchor header at all -> WARN (unanchored)
    with tempfile.TemporaryDirectory() as t:
        md_path = os.path.join(t, "spec.md")
        with open(md_path, "w", encoding="utf-8") as f:
            f.write("# Unanchored\n\nno anchors here\n")
        status, reason = verify_spec_anchor(md_path, os.path.join(t, "synth.av"))
        assert status == "WARN", (status, reason)

    print("SPEC ANCHOR KAPPA PASS: 4 anchored paths (accept JCS==fileSHA, stale header, "
          "trailing-newline reverse-bind refuse, partial header) + 1 unanchored WARN verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
