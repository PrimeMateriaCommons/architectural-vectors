"""Re-encode PNG with updated payload, re-emit anchors, and re-sign."""

import hashlib
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from emit_png_anchors import emit
from png_codec import ALLOWED_PAYLOAD_CHUNKS, PNG_SIGNATURE, crc32, walk_chunks, write_payload
from sign_anchors import sign_anchor


def _strip_payload_chunks(png_bytes: bytes) -> bytes:
    parts = [PNG_SIGNATURE]
    for ch in walk_chunks(png_bytes):
        if ch["type"] in ALLOWED_PAYLOAD_CHUNKS:
            continue
        raw_type = ch["type"].encode("ascii")
        data = ch["data"]
        parts.append(struct.pack(">I", len(data)) + raw_type + data + struct.pack(">I", crc32(raw_type, data)))
    return b"".join(parts)


def reencode_and_reanchor(
    png_path: str,
    new_payload: bytes,
    out_png_path: str,
    source_kappa: str,
    compiler_id: str,
    compiler_semantics_kappa: str,
    target: str,
    method: str,
    chunk_type: str = "avEC",
    privkey_path: str = None,
):
    """Write new_payload into PNG (replacing any prior payload chunk), emit fresh anchors, and sign both."""
    with open(png_path, "rb") as f:
        old_png = f.read()

    old_container_hash = "sha256:" + hashlib.sha256(old_png).hexdigest()
    clean_png = _strip_payload_chunks(old_png)
    new_png = write_payload(clean_png, chunk_type, new_payload)
    with open(out_png_path, "wb") as f:
        f.write(new_png)

    c_raw, b_raw = emit(out_png_path, source_kappa, compiler_id, compiler_semantics_kappa, target, method)
    c_raw["predecessor_container_hash"] = old_container_hash
    c_raw["relation"] = "re-encoded"
    c_signed = sign_anchor(c_raw, privkey_path=privkey_path)
    b_signed = sign_anchor(b_raw, privkey_path=privkey_path)
    return new_png, c_signed, b_signed
