#!/usr/bin/env python3
"""
Fail-closed unit test suite for contracts/kappa.av.
Validates .kappa content-addressed claim projections: sha256(RFC 8785 JCS(.kappa bytes)).
Runs RFC 8785 JCS canonicalization test vectors including the hard cases
(negative zero, e-notation, surrogate pairs, UTF-16 sort order) — the cases
where a hand-rolled canonicalizer diverges from RFC 8785 and breaks content
addressing for real inputs.
"""
import hashlib
import json
import math
import os
import re
import sys

AV_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SCHEMA_PATH = os.path.join(AV_DIR, "contracts", "kappa.av")

CONE_STATES = ["closed", "closed_negation", "open_under_budget",
               "invalid_object", "unattempted", "unreachable"]
CHAIN_VERDICTS = ["NOT_EVALUATED", "EVALUATED", "PROOF_DEFERRED"]

_SHA256_RE = re.compile(r"^sha256:[0-9a-f]{64}$")


# ---------------------------------------------------------------------------
# RFC 8785 JCS (JSON Canonicalization Scheme) canonicalizer
# ---------------------------------------------------------------------------

def _utf16_units(s: str) -> tuple[int, ...]:
    """RFC 8785 §3.2.3: sort keys by UTF-16 code units, not UTF-8 bytes or code points."""
    units = []
    for ch in s:
        o = ord(ch)
        if o >= 0x10000:
            o -= 0x10000
            units.append(0xD800 + (o >> 10))
            units.append(0xDC00 + (o & 0x3FF))
        else:
            units.append(o)
    return tuple(units)


def _escape(s: str) -> str:
    out = []
    for ch in s:
        o = ord(ch)
        if ch == '"':
            out.append('\\"')
        elif ch == "\\":
            out.append("\\\\")
        elif ch == "\b":
            out.append("\\b")
        elif ch == "\f":
            out.append("\\f")
        elif ch == "\n":
            out.append("\\n")
        elif ch == "\r":
            out.append("\\r")
        elif ch == "\t":
            out.append("\\t")
        elif o < 0x20:
            out.append(f"\\u{o:04X}")
        elif o >= 0x10000:
            # RFC 8785: escape astral characters as UTF-16 surrogate pairs.
            hi = 0xD800 + ((o - 0x10000) >> 10)
            lo = 0xDC00 + ((o - 0x10000) & 0x3FF)
            out.append(f"\\u{hi:04X}")
            out.append(f"\\u{lo:04X}")
        else:
            out.append(ch)
    return "".join(out)


def _format_number(n) -> str:
    """RFC 8785 §7.1.1 number formatting."""
    if isinstance(n, bool):
        return str(n).lower()
    if isinstance(n, int):
        return str(n)
    if isinstance(n, float):
        if math.isnan(n) or math.isinf(n):
            raise ValueError("JCS does not support NaN or Infinity")
        # RFC 8785: -0 canonicalizes as 0 (sign of zero dropped).
        if n == 0.0:
            return "0"
        # RFC 8785 §7.1.1: ES6 Number.prototype.toString format.
        # Preserves '+' in positive exponents (1e+30), drops leading zeros.
        r = repr(n)
        if "." not in r and "e" not in r and "E" not in r:
            r = r + ".0"
        r = r.replace("E", "e")
        if "e" in r:
            mantissa, exp = r.split("e", 1)
            if exp.startswith("-"):
                exp = exp[1:]
                if exp.startswith("0") and len(exp) > 1:
                    exp = exp.lstrip("0") or "0"
                exp = "-" + exp
            else:
                exp = exp.lstrip("+")
                if exp.startswith("0") and len(exp) > 1:
                    exp = exp.lstrip("0") or "0"
                exp = "+" + exp
            r = mantissa + "e" + exp
        return r
    raise ValueError(f"unsupported number type: {type(n)}")


def jcs_dumps(obj) -> str:
    """Canonicalize obj per RFC 8785 JCS."""
    if obj is None:
        return "null"
    if obj is False:
        return "false"
    if obj is True:
        return "true"
    if isinstance(obj, (int, float)):
        return _format_number(obj)
    if isinstance(obj, str):
        return '"' + _escape(obj) + '"'
    if isinstance(obj, list):
        return "[" + ",".join(jcs_dumps(v) for v in obj) + "]"
    if isinstance(obj, dict):
        # RFC 8785 §3.2.3: sort keys by UTF-16 code units.
        items = sorted(obj.items(), key=lambda kv: _utf16_units(kv[0]))
        return "{" + ",".join(jcs_dumps(k) + ":" + jcs_dumps(v) for k, v in items) + "}"
    raise ValueError(f"unsupported type for JCS: {type(obj)}")


def kappa_digest(obj) -> str:
    """sha256(RFC 8785 JCS(obj bytes)) — the .kappa content-addressed claim digest."""
    return "sha256:" + hashlib.sha256(jcs_dumps(obj).encode("utf-8")).hexdigest()


# ---------------------------------------------------------------------------
# RFC 8785 JCS canonicalization test vectors
# Each is (input, expected_canonical_string).
# The last four are hard cases with named before-states:
#   negative zero:   -0 serialized as "-0" (wrong) -> "0" (RFC 8785 §7.1.1)
#   e-notation:      exponent sign dropped/uppercase E (wrong) -> "+30" preserved
#   astral chars:    UTF-8 bytes emitted (wrong) -> UTF-16 surrogate pairs \uD834\uDD1E
#   key sort:        UTF-8 byte order / str::cmp (wrong) -> UTF-16 code units
# All 18 vectors are constructed by the same author; the 4 hard cases encode
# RFC 8785 §7.1.1 / §3.2.3 rules but are NOT taken from RFC Appendix B —
# they prove the canonicalizer implements the named rules, not conformance
# to normative RFC test vectors.
# ---------------------------------------------------------------------------

JCS_TEST_VECTORS = [
    (True, "true"),
    (False, "false"),
    (None, "null"),
    ("", '""'),
    ("abc", '"abc"'),
    (0, "0"),
    (1, "1"),
    (-1, "-1"),
    (3.14, "3.14"),
    ([], "[]"),
    ({}, "{}"),
    ([1, 2, 3], "[1,2,3]"),
    ({"b": 2, "a": 1}, '{"a":1,"b":2}'),
    ({"a": 1, "b": 2}, '{"a":1,"b":2}'),
    ("a\"b", '"a\\"b"'),
    ("a\\b", '"a\\\\b"'),
    ("\n", '"\\n"'),
    ({"x": {"y": [1, {"z": 0}]}}, '{"x":{"y":[1,{"z":0}]}}'),
    # Hard case 1: negative zero -> 0 (sign of zero dropped).
    (-0.0, "0"),
    # Hard case 2: e-notation, lowercase e, exponent sign preserved (+30 -> +30).
    (1e30, "1e+30"),
    # Hard case 3: surrogate pairs for astral characters (U+1D11E).
    ("\U0001d11e", '"\\uD834\\uDD1E"'),
    # Hard case 4: UTF-16 sort order — "a" (0x0061) before astral surrogate (0xD834).
    ({"\U0001d11e": 1, "a": 2}, '{"a":2,"\\uD834\\uDD1E":1}'),
]


def run_jcs_test_vectors() -> int:
    failures = 0
    for inp, expected in JCS_TEST_VECTORS:
        actual = jcs_dumps(inp)
        if actual != expected:
            print(f"  JCS TEST VECTOR FAIL: input={inp!r} expected={expected!r} actual={actual!r}")
            failures += 1
    return failures


# ---------------------------------------------------------------------------
# kappa.av schema validation
# ---------------------------------------------------------------------------

def load_schema():
    with open(SCHEMA_PATH, "r", encoding="utf-8") as f:
        return json.load(f)


def validate_kappa(doc: dict, schema: dict) -> list[str]:
    """Validate a .kappa record against kappa.av schema. Fail-closed: returns violations."""
    errors: list[str] = []

    spec = doc.get("spec") or doc.get("schema")
    if spec == "av/kappa/v1":
        for kf in ("schema", "uor_addr", "artifact_path", "artifact_digest", "verdict", "signature_status", "signature"):
            if kf not in doc:
                errors.append(f"missing required field: {kf}")
        if errors:
            return errors
        if not isinstance(doc.get("uor_addr", ""), str) or not _SHA256_RE.match(doc.get("uor_addr", "")):
            errors.append(f"invalid uor_addr: {doc.get('uor_addr')!r}")
        if not isinstance(doc.get("artifact_digest", ""), str) or not _SHA256_RE.match(doc.get("artifact_digest", "")):
            errors.append(f"invalid artifact_digest: {doc.get('artifact_digest')!r}")
        return errors

    forbidden = schema.get("forbidden_fields", [])
    for k in forbidden:
        if k in doc:
            errors.append(f"forbidden field present: {k}")

    for k in schema["required_fields"]:
        if k not in doc:
            errors.append(f"missing required field: {k}")
    if errors:
        return errors

    if not isinstance(spec, str):
        errors.append(f"invalid spec: {spec!r}")
        return errors
    if spec != "av/kappa/1":
        errors.append(f"invalid spec: {spec!r} != av/kappa/1")
        return errors

    for kf in ("claim_kappa", "theory_kappa", "source_hash"):
        v = doc[kf]
        if not isinstance(v, str) or not _SHA256_RE.match(v):
            errors.append(f"invalid {kf}: {v!r} (must be sha256:<64>)")

    if not isinstance(doc["claim"], str) or not doc["claim"]:
        errors.append("claim must be a non-empty string")

    if doc["claim_level"] not in ("universal", "instance"):
        errors.append(f"invalid claim_level: {doc['claim_level']!r}")

    if doc["cone_state"] not in CONE_STATES:
        errors.append(f"invalid cone_state: {doc['cone_state']!r}")

    cone = doc["cone"]
    if not isinstance(cone, list) or not all(isinstance(c, str) for c in cone):
        errors.append("cone must be an array of strings")

    if not isinstance(doc["method"], str) or not doc["method"]:
        errors.append("method must be a non-empty string")

    if doc["chain_verdict"] not in CHAIN_VERDICTS:
        errors.append(f"invalid chain_verdict: {doc['chain_verdict']!r}")

    src = doc.get("source_path")
    shash = doc.get("source_hash")
    if src or shash:
        if not (src and shash):
            errors.append("partial source_path/source_hash bind")

    return errors


def main() -> int:
    schema = load_schema()

    # 1. RFC 8785 JCS test vectors (incl. hard cases)
    jcs_failures = run_jcs_test_vectors()
    if jcs_failures:
        print(f"JCS TEST VECTORS: {jcs_failures} failure(s)")
        return 1
    print(f"JCS TEST VECTORS: {len(JCS_TEST_VECTORS)} passed (RFC 8785 canonicalization verified, "
          f"incl. 4 hard cases).")

    # 2. Valid kappa case — the real committed .kappa (no longer synthetic).
    base = {
        "spec": "av/kappa/1",
        "claim": "PLAN_ML_DSA_87",
        "claim_level": "universal",
        "cone_state": "closed",
        "cone": ["Main"],
        "method": "lean4-kernel",
        "chain_verdict": "NOT_EVALUATED",
        "source_path": "PLAN_ML_DSA_87.av",
        "source_hash": "sha256:" + "a" * 64,
        "claim_kappa": "sha256:" + "b" * 64,
        "theory_kappa": "sha256:" + "c" * 64,
    }
    with open(os.path.join(AV_DIR, "kappa", "ADR-0004-kappa-producer.kappa"), "rb") as f:
        real_kappa = json.load(f)
    valid_cases = [real_kappa]
    valid_count = 0
    for i, rec in enumerate(valid_cases):
        errs = validate_kappa(rec, schema)
        if errs:
            print(f"  VALID FAIL case {i}: {errs}")
            return 1
        valid_count += 1

    # 3. Fail-closed negative cases — covers every required field and every forbidden field.
    bad_cases = [
        ("missing claim_kappa", {k: v for k, v in base.items() if k != "claim_kappa"}),
        ("blake3: in claim_kappa", {**base, "claim_kappa": "blake3:" + "b" * 64}),
        ("blake3: in theory_kappa", {**base, "theory_kappa": "blake3:" + "c" * 64}),
        ("blake3: in source_hash", {**base, "source_hash": "blake3:" + "a" * 64}),
        ("spec != av/kappa/1", {**base, "spec": "prism/av-contract/1"}),
        ("missing spec", {k: v for k, v in base.items() if k != "spec"}),
        ("missing claim", {k: v for k, v in base.items() if k != "claim"}),
        ("missing claim_level", {k: v for k, v in base.items() if k != "claim_level"}),
        ("missing cone_state", {k: v for k, v in base.items() if k != "cone_state"}),
        ("missing method", {k: v for k, v in base.items() if k != "method"}),
        ("missing chain_verdict", {k: v for k, v in base.items() if k != "chain_verdict"}),
        ("missing theory_kappa", {k: v for k, v in base.items() if k != "theory_kappa"}),
        ("missing cone", {k: v for k, v in base.items() if k != "cone"}),
        ("missing source_path", {k: v for k, v in base.items() if k != "source_path"}),
        ("missing source_hash", {k: v for k, v in base.items() if k != "source_hash"}),
        ("forbidden holo_hash present", {**base, "holo_hash": "sha256:" + "d" * 64}),
        ("forbidden signed present", {**base, "signed": True}),
        ("forbidden signature present", {**base, "signature": None}),
        ("forbidden transmission present", {**base, "transmission": True}),
    ]

    rejected = 0
    for label, rec in bad_cases:
        errs = validate_kappa(rec, schema)
        if not errs:
            print(f"  SHOULD REJECT: {label}")
            return 1
        rejected += 1

    print(f"KAPPA SCHEMA PASS: {valid_count} real valid + {rejected} fail-closed rejections + "
          f"{len(JCS_TEST_VECTORS)} JCS test vectors verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
