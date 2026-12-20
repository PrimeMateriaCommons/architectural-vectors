import hashlib
import importlib.util
import json
import os
import struct
import sys
import tempfile

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)

from emit_png_anchors import canonical_dumps, emit
from png_codec import PNG_SIGNATURE, crc32, write_payload


def _load_validator(filename, fn_name):
    spec = importlib.util.spec_from_file_location(filename, os.path.join(here, filename))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return getattr(mod, fn_name)


def _make_minimal_png() -> bytes:
    ihdr_data = struct.pack(">IIBBBBB", 1, 1, 8, 2, 0, 0, 0)
    ihdr = struct.pack(">I", len(ihdr_data)) + b"IHDR" + ihdr_data + struct.pack(">I", crc32(b"IHDR", ihdr_data))
    iend = struct.pack(">I", 0) + b"IEND" + struct.pack(">I", crc32(b"IEND", b""))
    return PNG_SIGNATURE + ihdr + iend


def main():
    validate_container = _load_validator("test-container-schema.py", "validate_container")
    validate_bytecode = _load_validator("test-bytecode-schema.py", "validate_bytecode")
    c_schema = json.load(open(os.path.join(here, "..", "contracts", "container.av")))
    b_schema = json.load(open(os.path.join(here, "..", "contracts", "bytecode.av")))

    payload = b"\x00asm\x01\x00\x00\x00"
    base_png = _make_minimal_png()
    png_with_payload = write_payload(base_png, "avEC", payload)

    src_kappa = "sha256:" + "a" * 64
    sem_kappa = "blake3:" + "b" * 64

    with tempfile.TemporaryDirectory() as tmpd:
        ref_path = os.path.join(tmpd, "ref.png")
        with open(ref_path, "wb") as f:
            f.write(png_with_payload)

        c1, b1 = emit(ref_path, src_kappa, "rustc-1.82.0", sem_kappa, "wasm32-wasi", "rustc")
        c2, b2 = emit(ref_path, src_kappa, "rustc-1.82.0", sem_kappa, "wasm32-wasi", "rustc")

        # Determinism
        assert canonical_dumps(c1) == canonical_dumps(c2)
        assert canonical_dumps(b1) == canonical_dumps(b2)

        # Schema validation
        validate_container(c1, c_schema)
        validate_bytecode(b1, b_schema)

        # Hash cross-checks
        assert c1["container_hash"] == "sha256:" + hashlib.sha256(png_with_payload).hexdigest()
        expected_payload_hash = "sha256:" + hashlib.sha256(payload).hexdigest()
        assert b1["bytecode_hash"] == expected_payload_hash
        assert c1["binary_chunks"][0]["payload_hash"] == expected_payload_hash
        assert b1["source_kappa"] == c1["source_kappa"] == src_kappa
        assert c1["signature_status"] == "pending-release" and c1["signature"] is None
        assert b1["signature_status"] == "pending-release" and b1["signature"] is None

        # Refusal: PNG without avEC/pwSM
        no_payload_path = os.path.join(tmpd, "empty.png")
        with open(no_payload_path, "wb") as f:
            f.write(base_png)
        try:
            emit(no_payload_path, src_kappa, "rustc-1.82.0", sem_kappa, "wasm32-wasi", "rustc")
            raise AssertionError("expected NO_PAYLOAD_CHUNK refusal")
        except ValueError as e:
            assert "NO_PAYLOAD_CHUNK" in str(e)

    print("ANCHOR EMITTER PASS: schema, hashes, determinism, and NO_PAYLOAD_CHUNK refusal verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
