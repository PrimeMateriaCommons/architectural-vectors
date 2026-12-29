"""Fail-closed 9-step verify-before-compile join for PNG + container.av + bytecode.av."""

import hashlib
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from png_codec import ALLOWED_PAYLOAD_CHUNKS, read_payload

_ALLOWED_TARGETS = frozenset({"wasm32-wasi", "core-wasm@1"})


def canonical_pre_signature_bytes(anchor: dict) -> bytes:
    """Return JCS-style canonical UTF-8 bytes of anchor with signature/signature_status normalized."""
    clone = dict(anchor)
    clone["signature"] = None
    clone["signature_status"] = "pending-release"
    return json.dumps(clone, sort_keys=True, separators=(",", ":")).encode("utf-8")


def _default_sig_verifier(anchor: dict) -> bool:
    try:
        from verify_anchor_sig import verify_anchor_signature
        return bool(verify_anchor_signature(anchor))
    except Exception:
        return False


def verify_before_compile_ex(
    png_bytes: bytes,
    container_av: dict,
    bytecode_av: dict,
    sig_verifier=None,
    source_claim_av: dict = None,
) -> dict:
    """Run the 9-step fail-closed check + optional source claim resolution.

    Returns {"status": "accept", "payload": bytes, "source_resolved": bool}
    or {"status": "refuse", "reason": str, "source_resolved": bool}.
    Never compiles.
    """
    verifier = sig_verifier if sig_verifier is not None else _default_sig_verifier
    source_resolved = False

    try:
        # 1. Container hash check
        actual_container_hash = "sha256:" + hashlib.sha256(png_bytes).hexdigest()
        if actual_container_hash != container_av.get("container_hash"):
            return {"status": "refuse", "reason": "CONTAINER_HASH_MISMATCH", "source_resolved": False}

        # Locate payload chunk & check CRC-32 before hash check
        binary_chunks = container_av.get("binary_chunks")
        if not isinstance(binary_chunks, list) or len(binary_chunks) != 1:
            return {"status": "refuse", "reason": "NO_PAYLOAD_CHUNK", "source_resolved": False}

        chunk_meta = binary_chunks[0]
        chunk_type = chunk_meta.get("chunk_type")
        if chunk_type not in ALLOWED_PAYLOAD_CHUNKS:
            return {"status": "refuse", "reason": "NO_PAYLOAD_CHUNK", "source_resolved": False}

        found = read_payload(png_bytes, chunk_type)
        if found is None:
            return {"status": "refuse", "reason": "NO_PAYLOAD_CHUNK", "source_resolved": False}
        if not found["crc_ok"]:
            return {"status": "refuse", "reason": "CRC_FAILED", "source_resolved": False}

        payload_slice = found["payload"]

        # 2. Payload slice hash vs container.av.binary_chunks[0].payload_hash
        actual_payload_hash = "sha256:" + hashlib.sha256(payload_slice).hexdigest()
        if actual_payload_hash != chunk_meta.get("payload_hash"):
            return {"status": "refuse", "reason": "PAYLOAD_HASH_MISMATCH", "source_resolved": False}

        # 3. container payload_hash vs bytecode.av.bytecode_hash
        if chunk_meta.get("payload_hash") != bytecode_av.get("bytecode_hash"):
            return {"status": "refuse", "reason": "PAYLOAD_HASH_MISMATCH", "source_resolved": False}

        # 4. source_kappa cross-check (mutual + optional source claim resolution)
        if bytecode_av.get("source_kappa") != container_av.get("source_kappa"):
            return {"status": "refuse", "reason": "SOURCE_KAPPA_MISMATCH", "source_resolved": False}
        if source_claim_av is not None:
            if source_claim_av.get("claim_kappa") != container_av.get("source_kappa"):
                return {"status": "refuse", "reason": "SOURCE_KAPPA_MISMATCH", "source_resolved": True}
            source_resolved = True

        # 5. Target allowlist
        if bytecode_av.get("target") not in _ALLOWED_TARGETS:
            return {"status": "refuse", "reason": "TARGET_NOT_ALLOWED", "source_resolved": source_resolved}

        # 8 & 9. Signature status must be "signed"
        if container_av.get("signature_status") != "signed":
            return {"status": "refuse", "reason": "SIGNATURE_STATUS_NOT_SIGNED", "source_resolved": source_resolved}
        if bytecode_av.get("signature_status") != "signed":
            return {"status": "refuse", "reason": "SIGNATURE_STATUS_NOT_SIGNED", "source_resolved": source_resolved}

        # 6 & 7. ML-DSA-87 signature verification
        if not container_av.get("key_id") or not bytecode_av.get("key_id"):
            return {"status": "refuse", "reason": "KEY_ID_ABSENT", "source_resolved": source_resolved}
        if not container_av.get("signature") or not verifier(container_av):
            return {"status": "refuse", "reason": "SIGNATURE_INVALID", "source_resolved": source_resolved}
        if not verifier(bytecode_av) or not bytecode_av.get("signature"):
            return {"status": "refuse", "reason": "SIGNATURE_INVALID", "source_resolved": source_resolved}

        return {"status": "accept", "payload": payload_slice, "source_resolved": source_resolved}
    except Exception:
        return {"status": "refuse", "reason": "VERIFICATION_ERROR", "source_resolved": source_resolved}


def verify_before_compile(
    png_bytes: bytes,
    container_av: dict,
    bytecode_av: dict,
    sig_verifier=None,
    source_claim_av: dict = None,
):
    """Return ("accept", payload_slice) or ("refuse", reason_code)."""
    res = verify_before_compile_ex(
        png_bytes,
        container_av,
        bytecode_av,
        sig_verifier=sig_verifier,
        source_claim_av=source_claim_av,
    )
    if res["status"] == "accept":
        return ("accept", res["payload"])
    return ("refuse", res["reason"])
