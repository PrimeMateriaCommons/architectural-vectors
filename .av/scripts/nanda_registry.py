#!/usr/bin/env python3
"""Delegated shim to canonical root scripts/nanda_registry.py.

Root `scripts/nanda_registry.py` is canonical (referenced by conformance_nanda_e2e.py
and PLAN v1.0.16). This shim loads it by path so any caller of the old
`.av/scripts/nanda_registry.py` path gets the canonical behavior. Do not maintain
a separate implementation here.
"""
import importlib.util
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2] / "scripts" / "nanda_registry.py"
_spec = importlib.util.spec_from_file_location("root_nanda_registry", ROOT)
_root = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_root)

# Re-export canonical symbols
NandaRegistry = _root.NandaRegistry
RegistryError = _root.RegistryError
jcs_bytes = _root.jcs_bytes
sha256_prefixed = _root.sha256_prefixed
transmission_authorized = _root.transmission_authorized

__all__ = ["NandaRegistry", "RegistryError", "jcs_bytes", "sha256_prefixed", "transmission_authorized"]
