import os
import struct
import sys
import tempfile

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)

from emit_png_anchors import emit
from png_codec import PNG_SIGNATURE, crc32, write_payload
from reencode_png import reencode_and_reanchor
from sign_anchors import sign_anchor
from verify_png_anchors import verify_before_compile


def _make_minimal_png() -> bytes:
    ihdr_data = struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0)
    ihdr = struct.pack(">I", len(ihdr_data)) + b"IHDR" + ihdr_data + struct.pack(">I", crc32(b"IHDR", ihdr_data))
    iend = struct.pack(">I", 0) + b"IEND" + struct.pack(">I", crc32(b"IEND", b""))
    return PNG_SIGNATURE + ihdr + iend


def main():
    src_kappa = "sha256:" + "a" * 64
    sem_kappa = "blake3:" + "b" * 64
    old_payload = b"\x00asm\x01\x00\x00\x00"
    new_payload = b"\x00asm\x01\x00\x00\x00\x01\x04\x01\x60\x00\x00"

    with tempfile.TemporaryDirectory() as tmpd:
        old_png_path = os.path.join(tmpd, "old.png")
        new_png_path = os.path.join(tmpd, "new.png")
        with open(old_png_path, "wb") as f:
            f.write(write_payload(_make_minimal_png(), "avEC", old_payload))

        c_old_raw, b_old_raw = emit(old_png_path, src_kappa, "rustc-1.82.0", sem_kappa, "wasm32-wasi", "rustc")
        c_old_signed = sign_anchor(c_old_raw)
        b_old_signed = sign_anchor(b_old_raw)

        new_png_bytes, c_new_signed, b_new_signed = reencode_and_reanchor(
            old_png_path,
            new_payload,
            new_png_path,
            src_kappa,
            "rustc-1.82.0",
            sem_kappa,
            "wasm32-wasi",
            "rustc",
        )

        # Old anchor must be refused against re-encoded PNG
        assert verify_before_compile(new_png_bytes, c_old_signed, b_old_signed) == (
            "refuse",
            "CONTAINER_HASH_MISMATCH",
        )

        # New signed pair must be accepted and carry re-encode lineage
        assert c_new_signed["predecessor_container_hash"] == c_old_signed["container_hash"]
        assert c_new_signed["relation"] == "re-encoded"
        status, out_payload = verify_before_compile(new_png_bytes, c_new_signed, b_new_signed)
        assert status == "accept" and out_payload == new_payload

        # Multi-step lineage: v1 -> v2
        v2_png_path = os.path.join(tmpd, "v2.png")
        v2_payload = b"\x00asm\x01\x00\x00\x00\x02"
        v2_png_bytes, c_v2_signed, b_v2_signed = reencode_and_reanchor(
            new_png_path,
            v2_payload,
            v2_png_path,
            src_kappa,
            "rustc-1.82.0",
            sem_kappa,
            "wasm32-wasi",
            "rustc",
        )
        assert c_v2_signed["predecessor_container_hash"] == c_new_signed["container_hash"]
        assert c_v2_signed["relation"] == "re-encoded"
        status2, out_payload2 = verify_before_compile(v2_png_bytes, c_v2_signed, b_v2_signed)
        assert status2 == "accept" and out_payload2 == v2_payload

    print("RE-ENCODE & RE-ANCHOR PASS: old anchor refused (CONTAINER_HASH_MISMATCH); v0->v1->v2 lineage chain accepted.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
