import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { runWasmBounded, SandboxError } from "../src/runtime/av_resolver.mjs";

const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "av-sandbox-"));
fs.mkdirSync(path.join(tmpDir, "mailboxes"), { recursive: true });

test("Phase 3: valid bounded WASM execution succeeds", () => {
  const res = runWasmBounded({
    dataDir: tmpDir,
    targetPath: "mailboxes/inbox.av",
    botBudget: 5,
  });
  assert.equal(res.ok, true);
});

test("Phase 3: directory traversal fails closed", () => {
  assert.throws(
    () => runWasmBounded({ dataDir: tmpDir, targetPath: "mailboxes/../../etc/passwd" }),
    (err) => err instanceof SandboxError && err.code === "PATH_TRAVERSAL"
  );
});

test("Phase 3: unauthorized subdir fails closed", () => {
  assert.throws(
    () => runWasmBounded({ dataDir: tmpDir, targetPath: "secrets/key.pem" }),
    (err) => err instanceof SandboxError && err.code === "EGRESS_PATH_DENIED"
  );
});

test("Phase 3: network egress disabled by default", () => {
  assert.throws(
    () => runWasmBounded({ dataDir: tmpDir, targetPath: "mailboxes/a.av", networkRequested: true, peer: "evil.example" }),
    (err) => err instanceof SandboxError && err.code === "NETWORK_EGRESS_DENIED"
  );
});

test("Phase 3: bot_budget > 10 fails closed", () => {
  assert.throws(
    () => runWasmBounded({ dataDir: tmpDir, targetPath: "mailboxes/a.av", botBudget: 11 }),
    (err) => err instanceof SandboxError && err.code === "BUDGET_EXCEEDED"
  );
});
