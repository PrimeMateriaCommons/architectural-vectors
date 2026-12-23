#!/usr/bin/env python3
"""Verify gate_flags in s8-sealed-state.json match Dockerfile.av ENV block."""
import json, os, re, sys

av_dir = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
s8_path = os.path.join(av_dir, "attestations", "s8-sealed-state.json")
docker_path = os.path.join(av_dir, "Dockerfile.av")

def test_gate_flags_enforcement():
    s8 = json.load(open(s8_path))
    gf = s8.get("predicate", {}).get("gate_flags", {})
    assert gf, "gate_flags not recorded in s8-sealed-state.json predicate"

    docker_text = open(docker_path).read()
    env_match = re.search(r"ENV\s+(.*?)(?=\n\n|\nEXPOSE|\nENTRYPOINT|\nCMD|\nLABEL|\n#)", docker_text, re.DOTALL)
    env_block = env_match.group(1) if env_match else ""
    env_flags = {}
    for line in env_block.replace("\\\n", " ").split():
        if "=" in line and "PRIME" in line:
            k, v = line.split("=", 1)
            env_flags[k.strip()] = v.strip().rstrip("\\").strip()

    for flag, expected in gf.items():
        env_val = env_flags.get(flag)
        assert env_val is not None, f"gate_flag {flag} not found in Dockerfile.av ENV"
        assert env_val == expected, f"gate_flag {flag}: s8={expected} != Dockerfile.av={env_val}"

    print(f"gate_flags enforced: {gf}")

if __name__ == "__main__":
    test_gate_flags_enforcement()
    print("PASS")
