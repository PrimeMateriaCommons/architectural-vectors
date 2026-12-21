import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { performance } from "node:perf_hooks";
import { fileURLToPath } from "node:url";
import { runWasmBounded } from "../src/runtime/av_resolver.mjs";
import { compactCanonical } from "../src/avmail/avmail_service.mjs";
import { mdCanon, sha256Prefixed } from "../src/gate/transmission_gate.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const AV_DIR = path.resolve(__dirname, "../..");

function percentile(sorted, p) {
  const idx = Math.min(sorted.length - 1, Math.floor((p / 100) * sorted.length));
  return sorted[idx];
}

function bench(name, fn, { warmup = 20, iterations = 200, maxP95Ms = 5.0 } = {}) {
  for (let i = 0; i < warmup; i++) fn();
  const samples = [];
  for (let i = 0; i < iterations; i++) {
    const t0 = performance.now();
    fn();
    samples.push(performance.now() - t0);
  }
  samples.sort((a, b) => a - b);
  const medianMs = percentile(samples, 50);
  const p95Ms = percentile(samples, 95);
  assert.ok(p95Ms <= maxP95Ms, `${name} p95 ${p95Ms.toFixed(3)}ms > ${maxP95Ms}ms`);
  return { name, iterations, medianMs, p95Ms, maxP95Ms };
}

test("Benchmark Suite: mdCanon, compactCanonical, and runWasmBounded within SLA", () => {
  const mdRaw = fs.readFileSync(path.join(AV_DIR, "contracts/ADR-0004-kappa-producer.md"), "utf8");
  const sampleEnv = { spec: "av/mail/v1", from: "avmail:a", to: "avmail:b", body: "benchmark-payload", seq: 1 };
  const tmpDir = fs.mkdtempSync(path.join(os.tmpdir(), "av-bench-"));
  fs.mkdirSync(path.join(tmpDir, "mailboxes"), { recursive: true });

  const results = [
    bench("mdCanon + sha256", () => sha256Prefixed(Buffer.from(mdCanon(mdRaw), "utf8")), { maxP95Ms: 5.0 }),
    bench("compactCanonical(av/mail/v1)", () => compactCanonical(sampleEnv), { maxP95Ms: 2.0 }),
    bench("runWasmBounded", () => runWasmBounded({ dataDir: tmpDir, targetPath: "mailboxes/b.av", botBudget: 5 }), { maxP95Ms: 2.0 }),
  ];

  const report = {
    chain_verdict: "NOT_EVALUATED",
    runtime: `node-${process.version}`,
    benchmarks: results,
  };
  assert.equal(report.chain_verdict, "NOT_EVALUATED");
  for (const r of results) {
    console.log(`BENCH ${r.name}: median=${r.medianMs.toFixed(4)}ms p95=${r.p95Ms.toFixed(4)}ms (SLA <= ${r.maxP95Ms}ms)`);
  }
});
