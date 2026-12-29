#!/usr/bin/env python3
"""Fail-closed validator for NANDA AgentFacts x_av_attestation and agent.av."""
import copy
import re
import sys

SHA256_RE = re.compile(r"^sha256:[0-9a-f]{64}$")
DID_RE = re.compile(r"^did:[a-z0-9]+:[a-zA-Z0-9._:%-]+$")
ALLOWED_VERDICTS = {"NOT_EVALUATED", "EVALUATED", "PROOF_DEFERRED"}
ALLOWED_CONE_STATES = {
    "closed",
    "closed_negation",
    "invalid_object",
    "open_under_budget",
    "unattempted",
    "unreachable",
}
ALLOWED_SIG_ALGS = {"ML-DSA-87"}
ALLOWED_SIG_STATUS = {"unsigned", "signed", "revoked"}

REQ_EXT_FIELDS = (
    "kappa",
    "anchor_path",
    "anchor_hash",
    "chain_verdict",
    "cone_state",
    "signature_alg",
    "signature_status",
    "status_list_index",
    "issued_at",
    "expires_at",
)


def validate_x_av_attestation(ext: dict) -> None:
    if not isinstance(ext, dict):
        raise ValueError("x_av_attestation must be an object")
    for k in REQ_EXT_FIELDS:
        if k not in ext:
            raise ValueError(f"x_av_attestation missing required field: {k}")
    if not isinstance(ext["kappa"], str) or not SHA256_RE.match(ext["kappa"]):
        raise ValueError("x_av_attestation.kappa must be sha256:<64hex>")
    if not isinstance(ext["anchor_hash"], str) or not SHA256_RE.match(ext["anchor_hash"]):
        raise ValueError("x_av_attestation.anchor_hash must be sha256:<64hex>")
    if ext["chain_verdict"] not in ALLOWED_VERDICTS:
        raise ValueError(f"unknown chain_verdict: {ext['chain_verdict']}")
    if ext["cone_state"] not in ALLOWED_CONE_STATES:
        raise ValueError(f"cone_state outside enum: {ext['cone_state']}")
    if ext["signature_alg"] not in ALLOWED_SIG_ALGS:
        raise ValueError(f"unknown signature_alg: {ext['signature_alg']}")
    if ext["signature_status"] not in ALLOWED_SIG_STATUS:
        raise ValueError(f"unknown signature_status: {ext['signature_status']}")
    idx = ext["status_list_index"]
    if isinstance(idx, bool) or not isinstance(idx, int) or idx < 0:
        raise ValueError("status_list_index must be a non-negative integer")


def validate_agentfacts_doc(doc: dict) -> None:
    if not isinstance(doc, dict):
        raise ValueError("AgentFacts document must be an object")
    if "id" not in doc or not isinstance(doc["id"], str) or not DID_RE.match(doc["id"]):
        raise ValueError("missing or invalid DID in id")
    if "capabilities" not in doc or not isinstance(doc["capabilities"], dict):
        raise ValueError("missing capabilities object")
    meta = doc.get("metadata")
    if not isinstance(meta, dict) or "x_av_attestation" not in meta:
        raise ValueError("missing metadata.x_av_attestation")
    validate_x_av_attestation(meta["x_av_attestation"])


def validate_agent_av(av: dict) -> None:
    if not isinstance(av, dict):
        raise ValueError("agent.av must be an object")
    if "agent_id" not in av or not isinstance(av["agent_id"], str) or not DID_RE.match(av["agent_id"]):
        raise ValueError("missing or invalid agent_id DID")
    if "agentfacts_hash" not in av or not isinstance(av["agentfacts_hash"], str) or not SHA256_RE.match(av["agentfacts_hash"]):
        raise ValueError("non-sha256 agentfacts_hash")
    if av.get("chain_verdict") not in ALLOWED_VERDICTS:
        raise ValueError("unknown chain_verdict")
    if av.get("cone_state") not in ALLOWED_CONE_STATES:
        raise ValueError("cone_state outside enum")
    if av.get("signature_alg") not in ALLOWED_SIG_ALGS:
        raise ValueError("unknown signature_alg")
    if av.get("signature_status") == "signed" and not av.get("signature"):
        raise ValueError("signature_status is signed but signature is null/empty")
    idx = av.get("status_list_index")
    if isinstance(idx, bool) or not isinstance(idx, int) or idx < 0:
        raise ValueError("status_list_index must be a non-negative integer")


def main() -> int:
    valid_ext = {
        "kappa": "sha256:" + "a" * 64,
        "anchor_path": "01_apps/.av/contracts/agent.av",
        "anchor_hash": "sha256:" + "b" * 64,
        "chain_verdict": "NOT_EVALUATED",
        "cone_state": "unattempted",
        "signature_alg": "ML-DSA-87",
        "signature_status": "unsigned",
        "status_list_index": 0,
        "issued_at": "2026-12-20T00:00:00Z",
        "expires_at": "2027-12-20T00:00:00Z",
    }
    valid_doc = {
        "id": "did:web:agentfacts.org:agents:av:kappa-producer",
        "capabilities": {"modalities": ["text"]},
        "metadata": {"x_av_attestation": valid_ext},
    }
    valid_av = {
        "agent_id": "did:web:agentfacts.org:agents:av:kappa-producer",
        "agentfacts_hash": "sha256:" + "c" * 64,
        "chain_verdict": "NOT_EVALUATED",
        "cone_state": "unattempted",
        "signature_alg": "ML-DSA-87",
        "signature_status": "unsigned",
        "signature": None,
        "status_list_index": 0,
    }

    validate_agentfacts_doc(valid_doc)
    validate_agent_av(valid_av)

    negatives = [
        ("unknown verdict", lambda d, a: d["metadata"]["x_av_attestation"].__setitem__("chain_verdict", "VERIFIED")),
        ("missing DID", lambda d, a: d.pop("id")),
        ("non-sha256 agentfacts_hash", lambda d, a: a.__setitem__("agentfacts_hash", "blake3:" + "a" * 64)),
        ("unknown signature_alg", lambda d, a: d["metadata"]["x_av_attestation"].__setitem__("signature_alg", "RSA-2048")),
        ("missing x_av_attestation", lambda d, a: d["metadata"].pop("x_av_attestation")),
        ("extension with no kappa", lambda d, a: d["metadata"]["x_av_attestation"].pop("kappa")),
        ("cone_state outside enum", lambda d, a: d["metadata"]["x_av_attestation"].__setitem__("cone_state", "proved")),
        ("signature_status signed + null signature", lambda d, a: a.__setitem__("signature_status", "signed")),
        ("missing capability object", lambda d, a: d.pop("capabilities")),
        ("status_list_index non-integer", lambda d, a: d["metadata"]["x_av_attestation"].__setitem__("status_list_index", "0")),
    ]

    for name, mutator in negatives:
        d = copy.deepcopy(valid_doc)
        a = copy.deepcopy(valid_av)
        mutator(d, a)
        try:
            validate_agentfacts_doc(d)
            validate_agent_av(a)
            print(f"FAIL: negative case did not reject: {name}", file=sys.stderr)
            return 1
        except ValueError:
            pass

    print(f"AGENTFACTS SCHEMA PASS: 2 valid + {len(negatives)} fail-closed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
