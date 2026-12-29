import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from png_codec import PNG_SIGNATURE, crc32, read_payload, slice_for_anchor, walk_chunks, write_payload


def _make_minimal_png() -> bytes:
    ihdr_data = struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0)
    ihdr = struct.pack(">I", len(ihdr_data)) + b"IHDR" + ihdr_data + struct.pack(">I", crc32(b"IHDR", ihdr_data))
    iend = struct.pack(">I", 0) + b"IEND" + struct.pack(">I", crc32(b"IEND", b""))
    return PNG_SIGNATURE + ihdr + iend


def main():
    png = _make_minimal_png()
    payload = b"\x00asm\x01\x00\x00\x00"

    # 1. Missing chunk returns None (not an error)
    assert read_payload(png, "avEC") is None, "missing chunk should return None"

    # 2. Round-trip + determinism
    out1 = write_payload(png, "avEC", payload)
    out2 = write_payload(png, "avEC", payload)
    assert out1 == out2, "write_payload must be deterministic"

    res = read_payload(out1, "avEC")
    assert res is not None and res["crc_ok"] is True and res["payload"] == payload
    chunk_types = [c["type"] for c in walk_chunks(out1)]
    assert chunk_types == ["IHDR", "avEC", "IEND"], f"unexpected chunk order: {chunk_types}"

    # 3. Naming enforcement
    try:
        write_payload(png, "aVEC", payload)
        raise AssertionError("expected ValueError for aVEC")
    except ValueError:
        pass

    # 4. Tamper detection (flip one byte in payload -> crc_ok=False)
    tampered = bytearray(out1)
    tampered[res["offset"] + 8] ^= 0xFF
    tampered_res = read_payload(bytes(tampered), "avEC")
    assert tampered_res is not None and tampered_res["crc_ok"] is False

    # 5. Bounds check (length 0x80000000 -> walk_chunks raises)
    bad_len_png = PNG_SIGNATURE + struct.pack(">I", 0x80000000) + b"IHDR" + b"\x00" * 4
    try:
        list(walk_chunks(bad_len_png))
        raise AssertionError("expected ValueError for 0x80000000 chunk length")
    except ValueError:
        pass

    # 6. slice_for_anchor
    anchored = slice_for_anchor(out1)
    assert len(anchored) == 1
    assert anchored[0]["chunk_type"] == "avEC"
    assert anchored[0]["payload_size"] == len(payload)
    assert anchored[0]["chunk_index"] == 1

    print("PNG CODEC PASS: round-trip, naming, tamper, missing-chunk, bounds, determinism, slice verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
