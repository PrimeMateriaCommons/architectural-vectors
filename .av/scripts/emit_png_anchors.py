"""Deterministic PNG -> (container.av, bytecode.av) anchor emitter."""

import hashlib
import json
import os
import re
import sys
import zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from png_codec import ALLOWED_PAYLOAD_CHUNKS, slice_for_anchor, walk_chunks

_SHA256_RE = re.compile(r"^sha256:[0-9a-f]{64}$")
_SEM_KAPPA_RE = re.compile(r"^(blake3|sha256):[0-9a-f]{64}$")
_ALLOWED_TARGETS = frozenset({"wasm32-wasi", "core-wasm@1"})
_MAX_INFLATE_BYTES = 1024 * 1024  # 1 MiB


def _bounded_decompress(compressed: bytes) -> bytes:
    decomp = zlib.decompressobj()
    out = decomp.decompress(compressed, _MAX_INFLATE_BYTES + 1)
    if len(out) > _MAX_INFLATE_BYTES or decomp.unconsumed_tail:
        raise ValueError("TEXT_CHUNK_OVER_LIMIT: compressed text chunk exceeds 1 MiB inflate cap")
    out += decomp.flush(_MAX_INFLATE_BYTES - len(out) + 1)
    if len(out) > _MAX_INFLATE_BYTES:
        raise ValueError("TEXT_CHUNK_OVER_LIMIT: compressed text chunk exceeds 1 MiB inflate cap")
    return out


def _extract_text_chunks(png_bytes: bytes) -> list:
    entries = []
    for chunk in walk_chunks(png_bytes):
        ctype = chunk["type"]
        data = chunk["data"]
        if ctype == "tEXt":
            sep = data.find(b"\x00")
            if sep <= 0:
                raise ValueError("malformed tEXt chunk: missing keyword separator")
            keyword = data[:sep].decode("latin-1")
            text_bytes = data[sep + 1 :]
            entries.append(
                {
                    "chunk_type": "tEXt",
                    "keyword": keyword,
                    "text_hash": "sha256:" + hashlib.sha256(text_bytes).hexdigest(),
                }
            )
        elif ctype == "zTXt":
            sep = data.find(b"\x00")
            if sep <= 0 or sep + 2 > len(data):
                raise ValueError("malformed zTXt chunk")
            keyword = data[:sep].decode("latin-1")
            if data[sep + 1] != 0:
                raise ValueError("unsupported zTXt compression method")
            text_bytes = _bounded_decompress(data[sep + 2 :])
            entries.append(
                {
                    "chunk_type": "zTXt",
                    "keyword": keyword,
                    "text_hash": "sha256:" + hashlib.sha256(text_bytes).hexdigest(),
                }
            )
        elif ctype == "iTXt":
            sep1 = data.find(b"\x00")
            if sep1 <= 0 or sep1 + 3 > len(data):
                raise ValueError("malformed iTXt chunk")
            keyword = data[:sep1].decode("utf-8")
            comp_flag = data[sep1 + 1]
            comp_method = data[sep1 + 2]
            rest = data[sep1 + 3 :]
            sep2 = rest.find(b"\x00")
            if sep2 < 0:
                raise ValueError("malformed iTXt chunk: missing language tag")
            language_tag = rest[:sep2].decode("ascii")
            rest2 = rest[sep2 + 1 :]
            sep3 = rest2.find(b"\x00")
            if sep3 < 0:
                raise ValueError("malformed iTXt chunk: missing translated keyword")
            raw_text = rest2[sep3 + 1 :]
            if comp_flag == 1:
                if comp_method != 0:
                    raise ValueError("unsupported iTXt compression method")
                text_bytes = _bounded_decompress(raw_text)
            elif comp_flag == 0:
                text_bytes = raw_text
            else:
                raise ValueError("invalid iTXt compression flag")
            entry = {
                "chunk_type": "iTXt",
                "keyword": keyword,
                "text_hash": "sha256:" + hashlib.sha256(text_bytes).hexdigest(),
            }
            if language_tag:
                entry["language_tag"] = language_tag
            entries.append(entry)
    return entries


def emit(
    png_path: str,
    source_kappa: str,
    compiler_id: str,
    compiler_semantics_kappa: str,
    target: str,
    method: str,
    contract_id_prefix: str = "ref-png",
):
    """Emit deterministic (container_av, bytecode_av) dicts from a PNG file."""
    if not source_kappa or not _SHA256_RE.match(source_kappa):
        raise ValueError("MISSING_OR_INVALID_SOURCE_KAPPA")
    if target not in _ALLOWED_TARGETS:
        raise ValueError(f"TARGET_NOT_ALLOWED: {target!r}")
    if not compiler_id:
        raise ValueError("MISSING_COMPILER_ID")
    if not _SEM_KAPPA_RE.match(compiler_semantics_kappa):
        raise ValueError("INVALID_COMPILER_SEMANTICS_KAPPA")
    if not method:
        raise ValueError("MISSING_METHOD")

    with open(png_path, "rb") as f:
        png_bytes = f.read()

    binary_chunks = slice_for_anchor(png_bytes)
    if not binary_chunks:
        raise ValueError("NO_PAYLOAD_CHUNK")
    if len(binary_chunks) > 1:
        raise ValueError("AMBIGUOUS_PAYLOAD_CHUNKS: multiple avEC/pwSM chunks present")

    text_chunks = _extract_text_chunks(png_bytes)
    container_hash = "sha256:" + hashlib.sha256(png_bytes).hexdigest()
    payload_hash = binary_chunks[0]["payload_hash"]

    container_av = {
        "schema": "prism/av-container/1",
        "contract_id": f"{contract_id_prefix}-container",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "PNG container attestation anchor.",
        "container_hash": container_hash,
        "container_format": "png",
        "text_chunks": text_chunks,
        "binary_chunks": binary_chunks,
        "source_kappa": source_kappa,
        "chain_verdict": "NOT_EVALUATED",
        "cone_state": "unattempted",
        "parameter": "workflow",
        "signature_status": "pending-release",
        "signature": None,
    }

    bytecode_av = {
        "schema": "prism/av-bytecode/1",
        "contract_id": f"{contract_id_prefix}-bytecode",
        "class": "spec-anchor",
        "preserved_verdict": "NOT_EVALUATED",
        "description": "Extracted PNG bytecode payload anchor.",
        "bytecode_hash": payload_hash,
        "source_kappa": source_kappa,
        "compiler_id": compiler_id,
        "compiler_semantics_kappa": compiler_semantics_kappa,
        "target": target,
        "method": method,
        "chain_verdict": "NOT_EVALUATED",
        "cone_state": "unattempted",
        "parameter": "workflow",
        "signature_status": "pending-release",
        "signature": None,
    }

    return container_av, bytecode_av


def canonical_dumps(obj: dict) -> str:
    return json.dumps(obj, sort_keys=True, indent=2) + "\n"
