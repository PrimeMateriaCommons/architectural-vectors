"""Byte-level PNG chunk codec for avEC / pwSM payload embedding.

Traversal: none — chunk parsing is byte-offset arithmetic only; no path interaction.
"""

import hashlib
import struct
import zlib

PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
MAX_CHUNK_LENGTH = 0x7FFFFFFF  # 2^31 - 1
ALLOWED_PAYLOAD_CHUNKS = frozenset({"avEC", "pwSM"})


def crc32(chunk_type: bytes, chunk_data: bytes) -> int:
    """Compute IEEE 802.3 CRC-32 (polynomial 0xEDB88320) over chunk_type + chunk_data."""
    return zlib.crc32(chunk_type + chunk_data) & 0xFFFFFFFF


def _validate_chunk_type_bytes(raw_type: bytes) -> str:
    if len(raw_type) != 4 or not all((65 <= b <= 90) or (97 <= b <= 122) for b in raw_type):
        raise ValueError(f"malformed PNG chunk type: {raw_type!r}")
    return raw_type.decode("ascii")


def _validate_payload_chunk_name(chunk_type: str) -> bytes:
    if chunk_type not in ALLOWED_PAYLOAD_CHUNKS:
        raise ValueError(f"chunk_type {chunk_type!r} not in {sorted(ALLOWED_PAYLOAD_CHUNKS)}")
    raw = chunk_type.encode("ascii")
    # Naming convention: byte 1 lowercase, byte 2 lowercase, byte 3 uppercase, byte 4 uppercase
    if not (raw[0] & 0x20 and raw[1] & 0x20 and not (raw[2] & 0x20) and not (raw[3] & 0x20)):
        raise ValueError(f"chunk_type {chunk_type!r} violates private ancillary unsafe-to-copy naming")
    return raw


def walk_chunks(png_bytes: bytes):
    """Yield {'type': str, 'data': bytes, 'offset': int, 'crc': int, 'crc_ok': bool}."""
    if not isinstance(png_bytes, (bytes, bytearray)) or len(png_bytes) < 8:
        raise ValueError("invalid PNG: too short for 8-byte signature")
    if png_bytes[:8] != PNG_SIGNATURE:
        raise ValueError("invalid PNG: bad 8-byte signature")

    pos = 8
    total = len(png_bytes)
    seen_iend = False

    while pos < total:
        if seen_iend:
            raise ValueError("invalid PNG: trailing data/chunks after IEND")
        if total - pos < 12:
            raise ValueError(f"malformed PNG chunk at offset {pos}: truncated header/CRC")

        (length,) = struct.unpack(">I", png_bytes[pos : pos + 4])
        if length > MAX_CHUNK_LENGTH:
            raise ValueError(f"malformed PNG chunk at offset {pos}: length {length} exceeds 2^31-1")
        # Port note (Rust/Go): use checked arithmetic or `length > total - pos - 12` to avoid u32/u64 wrap.
        if length + 12 > total - pos:
            raise ValueError(f"malformed PNG chunk at offset {pos}: length {length} + 12 exceeds remaining {total - pos}")

        raw_type = bytes(png_bytes[pos + 4 : pos + 8])
        chunk_type = _validate_chunk_type_bytes(raw_type)
        data = bytes(png_bytes[pos + 8 : pos + 8 + length])
        (stored_crc,) = struct.unpack(">I", png_bytes[pos + 8 + length : pos + 12 + length])
        crc_ok = crc32(raw_type, data) == stored_crc

        yield {
            "type": chunk_type,
            "data": data,
            "offset": pos,
            "crc": stored_crc,
            "crc_ok": crc_ok,
        }

        if chunk_type == "IEND":
            seen_iend = True
        pos += 12 + length

    if not seen_iend:
        raise ValueError("invalid PNG: missing IEND chunk")


def read_payload(png_bytes: bytes, chunk_type: str):
    """Locate first matching avEC/pwSM chunk; return {'payload', 'offset', 'crc_ok'} or None."""
    _validate_payload_chunk_name(chunk_type)
    for chunk in walk_chunks(png_bytes):
        if chunk["type"] == chunk_type:
            return {
                "payload": chunk["data"],
                "offset": chunk["offset"],
                "crc_ok": chunk["crc_ok"],
            }
    return None


def write_payload(png_bytes: bytes, chunk_type: str, payload: bytes) -> bytes:
    """Insert a chunk of type avEC/pwSM before IEND and return new PNG bytes."""
    raw_type = _validate_payload_chunk_name(chunk_type)
    if not isinstance(payload, (bytes, bytearray)):
        raise ValueError("payload must be bytes")
    if len(payload) > MAX_CHUNK_LENGTH:
        raise ValueError(f"payload length {len(payload)} exceeds 2^31-1")

    chunks = list(walk_chunks(png_bytes))
    iend_offset = None
    for ch in chunks:
        if not ch["crc_ok"]:
            raise ValueError(f"refusing to rewrite PNG with corrupt CRC in chunk {ch['type']} at {ch['offset']}")
        if ch["type"] == "IEND":
            iend_offset = ch["offset"]
            break

    if iend_offset is None:
        raise ValueError("invalid PNG: missing IEND chunk")

    payload_bytes = bytes(payload)
    new_crc = crc32(raw_type, payload_bytes)
    new_chunk = struct.pack(">I", len(payload_bytes)) + raw_type + payload_bytes + struct.pack(">I", new_crc)
    return bytes(png_bytes[:iend_offset]) + new_chunk + bytes(png_bytes[iend_offset:])


def slice_for_anchor(png_bytes: bytes) -> list:
    """Return binary_chunks[] entries for all avEC/pwSM chunks in the PNG."""
    entries = []
    for idx, chunk in enumerate(walk_chunks(png_bytes)):
        if chunk["type"] in ALLOWED_PAYLOAD_CHUNKS:
            if not chunk["crc_ok"]:
                raise ValueError(f"CRC failed for chunk {chunk['type']} at offset {chunk['offset']}")
            entries.append(
                {
                    "chunk_type": chunk["type"],
                    "payload_hash": "sha256:" + hashlib.sha256(chunk["data"]).hexdigest(),
                    "payload_size": len(chunk["data"]),
                    "chunk_index": idx,
                }
            )
    return entries
