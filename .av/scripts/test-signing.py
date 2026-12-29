import os
import struct
import sys
import tempfile

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)

from emit_png_anchors import emit
from png_codec import PNG_SIGNATURE, crc32, write_payload
from sign_anchors import reset_for_resign, sign_anchor
from verify_anchor_sig import verify_anchor_signature
from verify_png_anchors import verify_before_compile


def _make_minimal_png() -> bytes:
    ihdr_data = struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0)
    ihdr = struct.pack(">I", len(ihdr_data)) + b"IHDR" + ihdr_data + struct.pack(">I", crc32(b"IHDR", ihdr_data))
    iend = struct.pack(">I", 0) + b"IEND" + struct.pack(">I", crc32(b"IEND", b""))
    return PNG_SIGNATURE + ihdr + iend


def main():
    payload = b"\x00asm\x01\x00\x00\x00"
    png_bytes = write_payload(_make_minimal_png(), "avEC", payload)
    src_kappa = "sha256:" + "a" * 64
    sem_kappa = "blake3:" + "b" * 64

    with tempfile.TemporaryDirectory() as tmpd:
        ref_path = os.path.join(tmpd, "ref.png")
        with open(ref_path, "wb") as f:
            f.write(png_bytes)
        c_raw, b_raw = emit(ref_path, src_kappa, "rustc-1.82.0", sem_kappa, "wasm32-wasi", "rustc")

    # 1. Sign + verify roundtrip
    try:
        c_signed = sign_anchor(c_raw)
        b_signed = sign_anchor(b_raw)
    except ValueError as exc:
        print(f"SIGNING FAIL: {exc}", file=sys.stderr)
        return 1
    assert c_signed["signature_status"] == "signed" and c_signed["signature"] is not None
    assert b_signed["signature_status"] == "signed" and b_signed["signature"] is not None
    assert verify_anchor_signature(c_signed) is True
    assert verify_anchor_signature(b_signed) is True

    # 2. Phase 4 positive test with real ML-DSA-87
    status, out_payload = verify_before_compile(png_bytes, c_signed, b_signed)
    assert status == "accept" and out_payload == payload

    # 3. Unsigned refusal
    assert verify_before_compile(png_bytes, c_raw, b_raw) == ("refuse", "SIGNATURE_STATUS_NOT_SIGNED")

    # 4. In-tree key refusal
    in_tree_key = os.path.abspath(os.path.join(here, "..", "keys", "ml-dsa-87-public.pem"))
    try:
        sign_anchor(c_raw, privkey_path=in_tree_key)
        raise AssertionError("expected in-tree key refusal")
    except ValueError as e:
        assert "REFUSED_IN_TREE_PRIVATE_KEY" in str(e)

    # 5. Stale signature refusal & reset_for_resign
    try:
        sign_anchor(c_signed)
        raise AssertionError("expected stale/already-signed refusal")
    except ValueError as e:
        assert "REFUSED_STALE_OR_ALREADY_SIGNED_ANCHOR" in str(e)

    c_reset = reset_for_resign(c_signed)
    assert c_reset["signature_status"] == "pending-release" and c_reset["signature"] is None
    c_resigned = sign_anchor(c_reset)
    assert verify_anchor_signature(c_resigned) is True

    print("SIGNING PASS: ML-DSA-87 roundtrip, Phase 4 accept, unsigned refusal, in-tree key refusal, and re-sign verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
