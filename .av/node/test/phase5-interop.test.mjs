import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  assertTransmissionAuthorized,
  mdCanon,
  sha256Prefixed,
} from "../src/gate/transmission_gate.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const AV_DIR = path.resolve(__dirname, "../..");

test("Phase 5: mdCanon matches Python md_canon.py on ADR-0004-kappa-producer.md", () => {
  const kappa = JSON.parse(fs.readFileSync(path.join(AV_DIR, "kappa/ADR-0004-kappa-producer.kappa"), "utf8"));
  const mdRaw = fs.readFileSync(path.join(AV_DIR, "contracts/ADR-0004-kappa-producer.md"), "utf8");
  const digest = sha256Prefixed(Buffer.from(mdCanon(mdRaw), "utf8"));
  assert.equal(digest, kappa.source_hash);
});

test("Phase 5: transmission_authorized refuses local and processing labels", () => {
  assert.doesNotThrow(() => assertTransmissionAuthorized("transmission"));
  assert.throws(() => assertTransmissionAuthorized("local"), /TRANSMISSION_NOT_AUTHORIZED/);
  assert.throws(() => assertTransmissionAuthorized("processing"), /TRANSMISSION_NOT_AUTHORIZED/);
});
