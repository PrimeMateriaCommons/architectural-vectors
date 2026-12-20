"""Verify ML-DSA-87 signatures on container.av / bytecode.av anchors."""

import base64
import glob
import hashlib
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from verify_png_anchors import canonical_pre_signature_bytes

_KEYS_DIR = os.path.abspath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "keys")
)
_DEFAULT_PUBKEY = os.path.join(_KEYS_DIR, "ml-dsa-87-public.pem")


def resolve_pubkey_by_key_id(key_id: str, keys_dir: str = None):
    """Resolve a public key path in keys/*.pem matching sha256(pub_pem_bytes) == key_id."""
    kdir = keys_dir or _KEYS_DIR
    for pem_path in sorted(glob.glob(os.path.join(kdir, "*.pem"))):
        digest = "sha256:" + hashlib.sha256(open(pem_path, "rb").read()).hexdigest()
        if digest == key_id:
            return pem_path
    return None


def verify_anchor_signature(anchor: dict, pubkey_path: str = None) -> bool:
    """Verify anchor['signature'] (base64 ML-DSA-87) using pubkey_path or key_id resolution."""
    sig_b64 = anchor.get("signature")
    if not sig_b64 or not isinstance(sig_b64, str):
        return False
    try:
        sig_bytes = base64.b64decode(sig_b64, validate=True)
    except Exception:
        return False

    if pubkey_path is not None:
        pub = pubkey_path
    elif anchor.get("key_id"):
        pub = resolve_pubkey_by_key_id(anchor["key_id"])
        if pub is None:
            return False  # KEY_UNKNOWN
    else:
        pub = _DEFAULT_PUBKEY

    if not os.path.isfile(pub):
        return False

    payload = canonical_pre_signature_bytes(anchor)
    with tempfile.NamedTemporaryFile(delete=False) as msg_f, tempfile.NamedTemporaryFile(delete=False) as sig_f:
        msg_f.write(payload)
        sig_f.write(sig_bytes)
        msg_path, sig_path = msg_f.name, sig_f.name

    try:
        res = subprocess.run(
            ["openssl", "pkeyutl", "-verify", "-pubin", "-inkey", pub, "-rawin", "-in", msg_path, "-sigfile", sig_path],
            capture_output=True,
        )
        return res.returncode == 0
    finally:
        for p in (msg_path, sig_path):
            if os.path.exists(p):
                os.unlink(p)
