import copy
import os
import struct
import sys
import tempfile

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)

from emit_png_anchors import emit
from png_codec import PNG_SIGNATURE, crc32, read_payload, write_payload
from verify_png_anchors import canonical_pre_signature_bytes, verify_before_compile, verify_before_compile_ex


def _make_minimal_png() -> bytes:
    ihdr_data = struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0)
    ihdr = struct.pack(">I", len(ihdr_data)) + b"IHDR" + ihdr_data + struct.pack(">I", crc32(b"IHDR", ihdr_data))
    iend = struct.pack(">I", 0) + b"IEND" + struct.pack(">I", crc32(b"IEND", b""))
    return PNG_SIGNATURE + ihdr + iend


def _mock_sign(anchor: dict) -> dict:
    signed = copy.deepcopy(anchor)
    signed["key_id"] = "sha256:" + "0" * 64
    signed["signature_status"] = "signed"
    signed["signature"] = "sig:" + canonical_pre_signature_bytes(signed).hex()[:32]
    return signed


def _mock_verify(anchor: dict) -> bool:
    expected = "sig:" + canonical_pre_signature_bytes(anchor).hex()[:32]
    return anchor.get("signature") == expected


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

    c_signed = _mock_sign(c_raw)
    b_signed = _mock_sign(b_raw)

    # Positive test (unresolved source -> source_resolved: False)
    res_unresolved = verify_before_compile_ex(png_bytes, c_signed, b_signed, sig_verifier=_mock_verify)
    assert res_unresolved["status"] == "accept" and res_unresolved["payload"] == payload
    assert res_unresolved["source_resolved"] is False

    # Positive test (resolved source -> source_resolved: True)
    res_resolved = verify_before_compile_ex(
        png_bytes, c_signed, b_signed, sig_verifier=_mock_verify, source_claim_av={"claim_kappa": src_kappa}
    )
    assert res_resolved["status"] == "accept" and res_resolved["payload"] == payload
    assert res_resolved["source_resolved"] is True

    # Source claim mismatch -> refuse SOURCE_KAPPA_MISMATCH
    res_src_mismatch = verify_before_compile_ex(
        png_bytes,
        c_signed,
        b_signed,
        sig_verifier=_mock_verify,
        source_claim_av={"claim_kappa": "sha256:" + "9" * 64},
    )
    assert res_src_mismatch["status"] == "refuse" and res_src_mismatch["reason"] == "SOURCE_KAPPA_MISMATCH"

    # 1. test_container_hash_mismatch
    bad_png = bytearray(png_bytes)
    bad_png[-1] ^= 0x01
    assert verify_before_compile(bytes(bad_png), c_signed, b_signed, sig_verifier=_mock_verify) == (
        "refuse",
        "CONTAINER_HASH_MISMATCH",
    )

    # 2. test_payload_hash_mismatch
    b_bad_hash = copy.deepcopy(b_signed)
    b_bad_hash["bytecode_hash"] = "sha256:" + "0" * 64
    assert verify_before_compile(png_bytes, c_signed, b_bad_hash, sig_verifier=_mock_verify) == (
        "refuse",
        "PAYLOAD_HASH_MISMATCH",
    )

    # 3. test_source_kappa_mismatch
    b_bad_kappa = copy.deepcopy(b_signed)
    b_bad_kappa["source_kappa"] = "sha256:" + "f" * 64
    assert verify_before_compile(png_bytes, c_signed, b_bad_kappa, sig_verifier=_mock_verify) == (
        "refuse",
        "SOURCE_KAPPA_MISMATCH",
    )

    # 4. test_target_not_allowed
    b_bad_target = copy.deepcopy(b_signed)
    b_bad_target["target"] = "unknown"
    assert verify_before_compile(png_bytes, c_signed, b_bad_target, sig_verifier=_mock_verify) == (
        "refuse",
        "TARGET_NOT_ALLOWED",
    )

    # 5. test_signature_invalid
    c_bad_sig = copy.deepcopy(c_signed)
    c_bad_sig["signature"] = c_bad_sig["signature"][:-1] + ("0" if c_bad_sig["signature"][-1] != "0" else "1")
    assert verify_before_compile(png_bytes, c_bad_sig, b_signed, sig_verifier=_mock_verify) == (
        "refuse",
        "SIGNATURE_INVALID",
    )

    # 6. test_signature_status_unsigned
    assert verify_before_compile(png_bytes, c_raw, b_raw, sig_verifier=_mock_verify) == (
        "refuse",
        "SIGNATURE_STATUS_NOT_SIGNED",
    )

    # 7. test_crc_failed (corrupt CRC in PNG, recompute container_hash so step 1 passes and CRC check catches it)
    found = read_payload(png_bytes, "avEC")
    corrupt_crc_png = bytearray(png_bytes)
    crc_offset = found["offset"] + 8 + len(payload)
    corrupt_crc_png[crc_offset] ^= 0xFF
    import hashlib
    c_crc = copy.deepcopy(c_signed)
    c_crc["container_hash"] = "sha256:" + hashlib.sha256(bytes(corrupt_crc_png)).hexdigest()
    assert verify_before_compile(bytes(corrupt_crc_png), c_crc, b_signed, sig_verifier=_mock_verify) == (
        "refuse",
        "CRC_FAILED",
    )

    print("VERIFY-BEFORE-COMPILE PASS: 2 accept (source_resolved true/false) + 8 fail-closed negative matrix tests verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
