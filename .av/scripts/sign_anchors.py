"""Sign container.av and bytecode.av anchors with out-of-tree ML-DSA-87 private key."""

import base64
import copy
import hashlib
import json
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from verify_png_anchors import canonical_pre_signature_bytes

_DEFAULT_PRIVKEY = "/home/multiplic/.av-keys/ml-dsa-87-private.pem"
_REPO_ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
_DEFAULT_PUBKEY = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "keys", "ml-dsa-87-public.pem")


def _resolve_pubkey_for_privkey(privkey_path: str) -> str:
    """Return the public key path that verifies signatures made with privkey_path.

    Convention: the PEM next to the private key named `*public.pem`, else the
    default repo public key. Used to stamp key_id = sha256(pub_pem) on anchors.
    """
    pub_candidate = os.path.join(os.path.dirname(privkey_path), os.path.basename(privkey_path).replace("private", "public"))
    if os.path.isfile(pub_candidate):
        return pub_candidate
    return _DEFAULT_PUBKEY


def _pubkey_digest(pubkey_path: str) -> str:
    return "sha256:" + hashlib.sha256(open(pubkey_path, "rb").read()).hexdigest()


def _resolve_privkey(privkey_path: str = None) -> str:
    key_path = os.path.abspath(privkey_path or os.environ.get("ML_DSA_87_PRIVATE_KEY") or _DEFAULT_PRIVKEY)
    if key_path.startswith(_REPO_ROOT + os.sep) or key_path == _REPO_ROOT:
        raise ValueError(f"REFUSED_IN_TREE_PRIVATE_KEY: {key_path}")
    if not os.path.isfile(key_path):
        raise ValueError(f"PRIVATE_KEY_NOT_FOUND: {key_path}")
    return key_path


def reset_for_resign(anchor: dict) -> dict:
    """Reset signature fields after post-sign edit so anchor can be re-signed."""
    out = copy.deepcopy(anchor)
    out["signature_status"] = "pending-release"
    out["signature"] = None
    return out


def sign_anchor(anchor: dict, privkey_path: str = None) -> dict:
    """Sign a pending-release anchor with ML-DSA-87 and return updated dict."""
    if anchor.get("signature_status") != "pending-release" or anchor.get("signature") is not None:
        raise ValueError("REFUSED_STALE_OR_ALREADY_SIGNED_ANCHOR")

    key_path = _resolve_privkey(privkey_path)
    # stamp key_id BEFORE signing so canonical_pre_signature_bytes matches at
    # verify time (verify canonicalizes an anchor that already carries key_id)
    keyed = copy.deepcopy(anchor)
    keyed["key_id"] = _pubkey_digest(_resolve_pubkey_for_privkey(key_path))
    payload = canonical_pre_signature_bytes(keyed)

    with tempfile.NamedTemporaryFile(delete=False) as msg_f:
        msg_f.write(payload)
        msg_path = msg_f.name

    try:
        res = subprocess.run(
            ["openssl", "pkeyutl", "-sign", "-inkey", key_path, "-rawin", "-in", msg_path],
            capture_output=True,
        )
        if res.returncode != 0:
            raise RuntimeError(f"openssl sign failed: {res.stderr.decode()}")
        sig_b64 = base64.b64encode(res.stdout).decode("ascii")
    finally:
        if os.path.exists(msg_path):
            os.unlink(msg_path)

    signed = copy.deepcopy(keyed)
    signed["signature"] = sig_b64
    signed["signature_status"] = "signed"
    return signed


def sign_pair_files(container_path: str, bytecode_path: str, privkey_path: str = None) -> None:
    c_doc = json.load(open(container_path))
    b_doc = json.load(open(bytecode_path))
    c_signed = sign_anchor(c_doc, privkey_path)
    b_signed = sign_anchor(b_doc, privkey_path)
    with open(container_path, "w") as f:
        f.write(json.dumps(c_signed, sort_keys=True, indent=2) + "\n")
    with open(bytecode_path, "w") as f:
        f.write(json.dumps(b_signed, sort_keys=True, indent=2) + "\n")
