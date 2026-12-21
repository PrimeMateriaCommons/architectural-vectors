#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const testDir = path.resolve(__dirname, "../test");

const tests = [
  path.join(testDir, "phase3-sandbox.test.mjs"),
  path.join(testDir, "phase4-avmail.test.mjs"),
  path.join(testDir, "phase5-interop.test.mjs"),
];

const res = spawnSync(process.execPath, ["--test", ...tests], { stdio: "inherit" });
if (res.status !== 0) {
  process.exit(res.status ?? 1);
}
console.log("NODE RELEASE GATE PASS (chain_verdict: NOT_EVALUATED preserved)");
