"""Shared Markdown canonicalizer — the §3.5 2-of-4 canonicalization.

Exact reproduction of the inline `canonical_md_sha256` in `audit.sh` and the
`raw.replace("\\r\\n", "\\n")`-then-line-rstrip implementation in
`test-document-schema.py`. Both validators import this so `source_hash`
computed by the projector and verified by the document validator agree by
construction.

Canonical .md bytes: BOM stripped, CRLF -> LF (and lone \\r -> LF), per-line
trailing whitespace stripped, lines rejoined with "\\n", single trailing "\\n",
no BOM.

Note: trailing-whitespace stripping and the single-trailing-newline rule ARE
applied here (2 of the 4 §3.5 properties). The remaining 2 properties (§3.5's
other half) are not yet applied — name that gap when §3.5 completes and all
`source_hash` values must be recomputed.
"""
import hashlib


def md_canonicalize(raw_bytes: bytes) -> bytes:
    """Return the canonical bytes of a .md file's raw bytes."""
    text = raw_bytes.decode("utf-8")
    text = text.lstrip("\ufeff")
    text = text.replace("\r\n", "\n")
    lines = [line.rstrip() for line in text.split("\n")]
    canonical = "\n".join(lines).rstrip("\n") + "\n"
    return canonical.encode("utf-8")


def md_sha256(raw_bytes: bytes) -> str:
    """sha256:<64-hex> of the canonical bytes of a .md file."""
    return "sha256:" + hashlib.sha256(md_canonicalize(raw_bytes)).hexdigest()


def md_sha256_file(path: str) -> str:
    with open(path, "rb") as f:
        return md_sha256(f.read())
