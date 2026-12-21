#!/usr/bin/env python3
"""NANDA Registry surface over .av store (Phases 4-7)."""
import hashlib
import hmac
import json
import pathlib
import time
from typing import Any, Dict, List, Optional

AV_DIR = pathlib.Path(__file__).resolve().parent.parent
KAPPA_DIR = AV_DIR / "kappa"


def jcs_bytes(obj: object) -> bytes:
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def sha256_prefixed(data: bytes) -> str:
    return "sha256:" + hashlib.sha256(data).hexdigest()


def transmission_authorized(label: str) -> bool:
    """Shared boundary gate (AGENTS.md §3.4): only 'transmission' is authorized to cross."""
    return label == "transmission"


class RegistryError(Exception):
    def __init__(self, status_code: int, detail: str):
        super().__init__(detail)
        self.status_code = status_code
        self.detail = detail


class NandaRegistry:
    def __init__(self, registry_id: str = "av-nanda-local", base_url: str = "https://agentfacts.org"):
        self.registry_id = registry_id
        self.base_url = base_url.rstrip("/")
        self.agents: Dict[str, Dict[str, Any]] = {}  # did -> record
        self.aliases: Dict[str, str] = {}  # handle / sha256 / plain_id -> did
        self.deltas: List[Dict[str, Any]] = []
        self.status_list: List[int] = [0] * 64
        self.keys: Dict[str, Dict[str, Any]] = {
            "key-1": {"secret": b"av-nanda-dev-key-1", "active": True, "retired_at": None}
        }
        self.active_key_id = "key-1"
        self.tools: List[Dict[str, Any]] = []

    def _sign_delta_payload(self, entry: Dict[str, Any], key_id: str) -> str:
        key = self.keys.get(key_id)
        if not key:
            raise ValueError(f"unknown key_id: {key_id}")
        core = {k: v for k, v in entry.items() if k != "signature"}
        mac = hmac.new(key["secret"], jcs_bytes(core), hashlib.sha256).hexdigest()
        return f"ml-dsa-87-sim:{key_id}:{mac}"

    def verify_delta_chain(self, deltas: Optional[List[Dict[str, Any]]] = None, now: Optional[float] = None) -> bool:
        chain = self.deltas if deltas is None else deltas
        now_ts = time.time() if now is None else now
        prev_hash = "sha256:" + "0" * 64
        expected_seq = 1
        for entry in chain:
            if entry.get("seq") != expected_seq:
                raise ValueError(f"non-monotonic seq: expected {expected_seq}, got {entry.get('seq')}")
            if entry.get("prev_entry_hash") != prev_hash:
                raise ValueError(f"prev_entry_hash mismatch at seq {expected_seq}")
            sig = entry.get("signature", "")
            parts = sig.split(":", 2)
            if len(parts) != 3 or parts[0] != "ml-dsa-87-sim":
                raise ValueError(f"invalid signature format at seq {expected_seq}")
            key_id = parts[1]
            key = self.keys.get(key_id)
            if not key:
                raise ValueError(f"unknown signing key_id: {key_id}")
            if key["retired_at"] is not None and now_ts > key["retired_at"]:
                raise ValueError(f"key_id {key_id} retired past grace window")
            expected_sig = self._sign_delta_payload(entry, key_id)
            if not hmac.compare_digest(sig, expected_sig):
                raise ValueError(f"signature verification failed at seq {expected_seq}")
            prev_hash = sha256_prefixed(jcs_bytes(entry))
            expected_seq += 1
        return True

    def _append_delta(self, op: str, agent_id: str, agentfacts_hash: str) -> Dict[str, Any]:
        seq = len(self.deltas) + 1
        prev_hash = sha256_prefixed(jcs_bytes(self.deltas[-1])) if self.deltas else "sha256:" + "0" * 64
        entry = {
            "seq": seq,
            "op": op,
            "agent_id": agent_id,
            "agentfacts_hash": agentfacts_hash,
            "prev_entry_hash": prev_hash,
        }
        entry["signature"] = self._sign_delta_payload(entry, self.active_key_id)
        self.deltas.append(entry)
        return entry

    def register_agent(self, agent_av: dict, agentfacts_doc: dict) -> None:
        did = agent_av["agent_id"]
        self.agents[did] = {"av": agent_av, "doc": agentfacts_doc, "revoked": False}
        self.aliases[did] = did
        if "handle" in agent_av:
            self.aliases[agent_av["handle"]] = did
        if "agent_name" in agent_av:
            self.aliases[agent_av["agent_name"]] = did
        self.aliases[agent_av["agentfacts_hash"]] = did
        self._append_delta("create", did, agent_av["agentfacts_hash"])

    def revoke_agent(self, agent_id: str) -> Dict[str, Any]:
        rec = self.agents.get(agent_id)
        if not rec:
            raise RegistryError(404, "unknown agent")
        idx = rec["av"]["status_list_index"]
        if idx < 0 or idx >= len(self.status_list):
            raise ValueError("status_list_index out of range")
        self.status_list[idx] = 1
        rec["revoked"] = True
        rec["doc"]["metadata"]["x_av_attestation"]["signature_status"] = "revoked"
        return self._append_delta("revoke", agent_id, rec["av"]["agentfacts_hash"])

    def rotate_key(self, new_key_id: str, grace_seconds: float = 60.0) -> None:
        now = time.time()
        self.keys[self.active_key_id]["retired_at"] = now + grace_seconds
        self.keys[new_key_id] = {
            "secret": f"av-nanda-dev-{new_key_id}".encode("utf-8"),
            "active": True,
            "retired_at": None,
        }
        self.active_key_id = new_key_id
        self._append_delta("rotate", self.registry_id, "sha256:" + "0" * 64)

    def public_projection(self, rec: Dict[str, Any]) -> Dict[str, Any]:
        doc = rec["doc"]
        att = dict(doc["metadata"]["x_av_attestation"])
        att["revoked"] = rec["revoked"]
        out = {
            "id": doc["id"],
            "capabilities": {"modalities": doc["capabilities"].get("modalities", [])},
            "x_av_attestation": att,
        }
        if "certification" in doc:
            out["certification"] = doc["certification"]
        return out

    def get_index(self, limit: int = 50, offset: int = 0) -> Dict[str, Any]:
        if limit < 1 or limit > 500 or offset < 0:
            raise RegistryError(422, "limit must be 1..500 and offset >= 0")
        pub = [self.public_projection(r) for r in self.agents.values() if not r["av"].get("private", False)]
        return {"agents": pub[offset : offset + limit], "total_count": len(pub), "limit": limit, "offset": offset}

    def resolve(self, agent: str, authorized: bool = False) -> Dict[str, Any]:
        did = self.aliases.get(agent)
        if not did or did not in self.agents:
            raise RegistryError(404, "agent not found")
        rec = self.agents[did]
        if rec["av"].get("private", False) and not authorized:
            raise RegistryError(403, "private agent requires authorization")
        return rec["doc"] if authorized else self.public_projection(rec)

    def get_deltas(self, since: int = 0) -> Dict[str, Any]:
        entries = [d for d in self.deltas if d["seq"] > since]
        return {"since": since, "entries": entries}

    def query_capability(self, capability: str) -> Dict[str, Any]:
        matches = []
        for rec in self.agents.values():
            if rec["av"].get("private", False):
                continue
            mods = rec["doc"]["capabilities"].get("modalities", [])
            if capability in mods:
                matches.append(self.public_projection(rec))
        return {"capability": capability, "agents": matches}

    def register_tool(self, tool_name: str, kappa_digest: str, transmission_label: str = "transmission") -> bool:
        if not transmission_authorized(transmission_label):
            raise RegistryError(403, "TRANSMISSION_NOT_AUTHORIZED")
        # Fail-closed: verify kappa_digest resolves to a real .kappa file
        resolved = False
        for kf in KAPPA_DIR.glob("*.kappa"):
            data = json.loads(kf.read_text(encoding="utf-8"))
            if data.get("claim_kappa") == kappa_digest:
                resolved = True
                break
        if not resolved:
            return False
        self.tools.append({"name": tool_name, "x_av_attestation": {"kappa": kappa_digest}})
        return True

    def get_tools(self) -> Dict[str, Any]:
        return {"tools": list(self.tools)}

    def export_a2a_card(self, agent_id: str) -> Dict[str, Any]:
        rec = self.agents.get(agent_id)
        if not rec:
            raise RegistryError(404, "agent not found")
        doc = rec["doc"]
        return {
            "name": doc["agent_name"],
            "description": doc["description"],
            "capabilities": doc["capabilities"],
            "skills": doc["skills"],
            "endpoints": doc["endpoints"],
        }

    def well_known(self) -> Dict[str, Any]:
        return {
            "registry_id": self.registry_id,
            "resolve_url": f"{self.base_url}/nanda/resolve",
            "peers": [],
        }
