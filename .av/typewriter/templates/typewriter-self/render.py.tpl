#!/usr/bin/env python3
"""Minimum viable typewriter: (contract, template) -> file. Deterministic, content-addressed, receipts."""
import json, hashlib, os, sys, time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent  # apps/.av
CONTRACTS = ROOT / "contracts"
TEMPLATE_DIR = Path(__file__).resolve().parent / "templates"
OUT_ROOT = ROOT.parent  # apps/


def sha256_file(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def sha256_str(s):
    return hashlib.sha256(s.encode()).hexdigest()


def load_contract(path):
    with open(path) as f:
        return json.load(f)


def render_template(tpl, ctx):
    """Simple {{key}} substitution; sorted iteration for determinism."""
    out = tpl
    for k in sorted(ctx.keys()):
        out = out.replace("{{" + k + "}}", str(ctx[k]))
    return out


def contract_to_context(contract):
    """Flatten contract into template context. Contract-agnostic: all top-level keys."""
    ctx = {}
    for k in sorted(contract.keys()):
        v = contract[k]
        if isinstance(v, (dict, list)):
            ctx[k] = json.dumps(v, sort_keys=True, indent=2)
        else:
            ctx[k] = v
    # convenience: field names list
    if "fields" in contract and isinstance(contract["fields"], dict):
        ctx["field_names"] = ", ".join(sorted(contract["fields"].keys()))
        ctx["field_count"] = len(contract["fields"])
    return ctx


def render_contract(contract_path, out_dir, templates=None):
    contract = load_contract(contract_path)
    contract_hash = sha256_file(contract_path)
    templates = templates or sorted(TEMPLATE_DIR.glob("*.tpl"))
    receipts = []
    os.makedirs(out_dir, exist_ok=True)
    for tpl in templates:
        tpl_text = tpl.read_text()
        tpl_hash = sha256_str(tpl_text)
        ctx = contract_to_context(contract)
        ctx["contract_hash"] = contract_hash
        ctx["template_name"] = tpl.stem
        rendered = render_template(tpl_text, ctx)
        out_name = tpl.stem.replace(".tpl", "")  # template name maps to output
        # map template stem to relative output path via contract output spec
        out_rel = TPL_OUTPUT_MAP.get(tpl.name, tpl.stem)
        out_path = Path(out_dir) / out_rel
        os.makedirs(out_path.parent, exist_ok=True)
        out_path.write_text(rendered)
        out_hash = sha256_str(rendered)
        receipt = {
            "contract_hash": contract_hash,
            "template_hash": tpl_hash,
            "output_hash": out_hash,
            "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
            "renderer_version": "0.1.0",
            "output": str(out_rel),
        }
        receipts.append(receipt)
        # write receipt alongside
        receipt_path = out_path.with_suffix(out_path.suffix + ".receipt.json")
        receipt_path.write_text(json.dumps(receipt, sort_keys=True, indent=2) + "\n")
    return receipts


# template -> output relative path
TPL_OUTPUT_MAP = {
    "audit.sh.tpl": "scripts/audit.sh",
    "S0-BASELINE.md.tpl": "docs/ci-audit/S0-BASELINE.md",
    "s0-audit.yml.tpl": ".github/workflows/s0-audit.yml",
    "README.md.tpl": "docs/ci-audit/README.md",
}

if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("usage: render.py <contract.av> <out_dir>", file=sys.stderr)
        sys.exit(2)
    reps = render_contract(sys.argv[1], sys.argv[2])
    for r in reps:
        print(json.dumps(r, sort_keys=True))
