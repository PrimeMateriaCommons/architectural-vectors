#!/usr/bin/env python3
"""Validate audit-report.json against contracts/audit-report.av (fail-closed)."""
import json
import os
import re
import sys

SHA256_RE = re.compile(r"^sha256:[0-9a-f]{64}$")

AV_DIR = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def load_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def validate_report(doc):
    required = ["overall", "total", "passed", "failed", "audit_sha256", "manifest_hash", "checks"]
    for k in required:
        if k not in doc:
            raise ValueError(f"missing required field: {k}")

    if doc["overall"] not in ("pass", "fail"):
        raise ValueError(f"invalid overall: {doc['overall']!r}")
    if not isinstance(doc["total"], int) or doc["total"] < 0:
        raise ValueError(f"invalid total: {doc['total']!r}")
    if not isinstance(doc["passed"], int) or doc["passed"] < 0:
        raise ValueError(f"invalid passed: {doc['passed']!r}")
    if not isinstance(doc["failed"], int) or doc["failed"] < 0:
        raise ValueError(f"invalid failed: {doc['failed']!r}")
    if doc["failed"] != doc["total"] - doc["passed"]:
        raise ValueError(f"failed ({doc['failed']}) != total ({doc['total']}) - passed ({doc['passed']})")
    if not SHA256_RE.match(str(doc["audit_sha256"])):
        raise ValueError(f"invalid audit_sha256: {doc['audit_sha256']!r}")
    if not SHA256_RE.match(str(doc["manifest_hash"])):
        raise ValueError(f"invalid manifest_hash: {doc['manifest_hash']!r}")

    if doc["overall"] == "pass":
        if doc["passed"] != doc["total"]:
            raise ValueError("overall pass but passed != total")
        if doc["failed"] != 0:
            raise ValueError("overall pass but failed != 0")
    else:
        if doc["passed"] == doc["total"]:
            raise ValueError("overall fail but all checks passed")

    if not isinstance(doc["checks"], list):
        raise ValueError("checks must be a list")
    for i, c in enumerate(doc["checks"]):
        if not isinstance(c, dict):
            raise ValueError(f"checks[{i}] is not an object")
        for k in ("name", "exit", "status"):
            if k not in c:
                raise ValueError(f"checks[{i}] missing required field: {k}")
        if c["status"] not in ("pass", "fail"):
            raise ValueError(f"checks[{i}] invalid status: {c['status']!r}")
        if c["status"] == "pass" and c["exit"] != 0:
            raise ValueError(f"checks[{i}] status=pass but exit={c['exit']}")
        if c["status"] == "fail" and c["exit"] == 0:
            raise ValueError(f"checks[{i}] status=fail but exit=0")


def main():
    report_path = os.path.join(AV_DIR, "audit-report.json")
    if not os.path.isfile(report_path):
        print(f"AUDIT FAIL: missing audit-report.json: {report_path}", file=sys.stderr)
        return 1
    try:
        doc = load_json(report_path)
    except Exception as e:
        print(f"AUDIT FAIL: audit-report.json not valid JSON: {e}", file=sys.stderr)
        return 1
    try:
        validate_report(doc)
    except ValueError as e:
        print(f"AUDIT FAIL: audit-report.json invalid: {e}", file=sys.stderr)
        return 1
    print(f"audit-report.json valid: overall={doc['overall']} total={doc['total']} passed={doc['passed']} failed={doc['failed']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
