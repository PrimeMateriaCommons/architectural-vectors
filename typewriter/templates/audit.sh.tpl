#!/usr/bin/env python3
# Generated from {{contract_id}} by typewriter
# Contract hash: {{contract_hash}}
# S0 Baseline Pipeline Audit enumerator
import json, os, glob, re, sys

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
WORKFLOWS = sorted(glob.glob(os.path.join(REPO, ".github", "workflows", "*.yml")))
OUT = os.path.join(REPO, "docs", "ci-audit", "S0-BASELINE.md")

def parse_workflows():
    jobs = []
    for wf in WORKFLOWS:
        wname = os.path.basename(wf)
        text = open(wf).read()
        try:
            import yaml
            data = yaml.safe_load(text)
            for jname, jbody in (data.get("jobs", {}) or {}).items():
                runs = []
                for s in (jbody.get("steps", []) or []):
                    if isinstance(s, dict):
                        if "run" in s: runs.append(s["run"])
                        if "uses" in s: runs.append("uses: " + s["uses"])
                path_read = " ".join(runs)[:200] if runs else "N/A"
                jobs.append({"job": f"{wname}/{jname}", "path_read": path_read, "source": "workflow"})
        except Exception:
            for m in re.finditer(r"^\s{2}(\w[\w-]*):\s*$", text, re.M):
                jobs.append({"job": f"{wname}/{m.group(1)}", "path_read": "(yaml module unavailable)", "source": "workflow"})
    return jobs

def main():
    jobs = parse_workflows()
    justfile = os.path.join(REPO, "justfile")
    if os.path.exists(justfile):
        for line in open(justfile):
            m = re.match(r"^(\w[\w-]*)\s*:", line)
            if m:
                jobs.append({"job": f"justfile/{m.group(1)}", "path_read": "justfile", "source": "justfile"})
    lines = []
    lines.append("# S0 Baseline Pipeline Audit")
    lines.append("")
    lines.append(f"Jobs enumerated: {len(jobs)}")
    lines.append("")
    lines.append("| job | path_read | assertion | instance | name_matches_assertion | status | blocker/skip/fixable |")
    lines.append("|---|---|---|---|---|---|---|")
    for j in jobs:
        lines.append(f"| {j['job']} | {j['path_read'][:80]} | TBD | TBD | TBD | TBD | TBD |")
    lines.append("")
    lines.append("## Notes")
    lines.append("Assertions, instances, statuses require classification per S0 contract.")
    out_text = "\n".join(lines) + "\n"
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    with open(OUT, "w") as f:
        f.write(out_text)
    print(f"Wrote {OUT} with {len(jobs)} job rows")

if __name__ == "__main__":
    main()