#!/usr/bin/env node
/*!
 * Phase 3 — Offline ML-DSA-87 signing of OTA payloads + firmware digest (ADR-AIPI-0003).
 *
 * Input JSON (unsigned OTA payload):
 *   {
 *     "version": "1.2.3",
 *     "version_code": 123,
 *     "firmware_url": "http://aipi-lite.av/ota/firmware.bin",
 *     "firmware_sha256": "<hex>",
 *     "firmware_size": 1234567,
 *     "min_version_code": 100   // anti-rollback floor
 *   }
 *
 * Output (signed OTA bundle):
 *   {
 *     "bundle": <input>,
 *     "signature": "<base64 ml-dsa-87>",
 *     "algorithm": "ml-dsa-87",
 *     "key_id": "sha256:<hex of public key>",
 *     "signed_at": "<ISO timestamp>"
 *   }
 *
 * Usage: sign-ota.mjs <ota.json> <out.json> [private-key.pem]
 * Default private key: /home/multiplic/.av-keys/ml-dsa-87-domain-aipi-lite-private.pem
 */
import { createHash, createPublicKey, sign as cryptoSign } from 'node:crypto';
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { canonicalize } from './jcs-sign.mjs';

const DEFAULT_PRIVATE_KEYS = [
  '/home/multiplic/.av-keys/ml-dsa-87-domain-aipi-lite-private.pem',
  join(process.cwd(), 'av-keys', 'ml-dsa-87-private.pem'),
  join(process.cwd(), 'apps', '.av', 'keys', 'ml-dsa-87-private.pem'),
];

function findPrivateKey(cliKey) {
  if (cliKey && existsSync(cliKey)) return cliKey;
  for (const p of DEFAULT_PRIVATE_KEYS) if (existsSync(p)) return p;
  throw new Error('No ML-DSA-87 private key found. Pass one as 3rd arg.');
}

function keyIdFromPrivatePem(privPem) {
  const pubPem = createPublicKey(privPem).export({ type: 'spki', format: 'pem' });
  return 'sha256:' + createHash('sha256').update(pubPem, 'utf8').digest('hex');
}

function main() {
  const [bundlePath, outPath, keyPath] = process.argv.slice(2);
  if (!bundlePath || !outPath) {
    console.error('Usage: sign-ota.mjs <ota.json> <out.json> [private-key.pem]');
    process.exit(2);
  }
  const bundle = JSON.parse(readFileSync(bundlePath, 'utf8'));
  if (bundle.version === undefined || bundle.version_code === undefined) {
    console.error('OTA payload must contain version and version_code');
    process.exit(2);
  }
  const privPem = readFileSync(findPrivateKey(keyPath), 'utf8');
  const sig = cryptoSign(null, Buffer.from(canonicalize(bundle), 'utf8'), privPem);
  const out = {
    bundle,
    signature: sig.toString('base64'),
    algorithm: 'ml-dsa-87',
    key_id: keyIdFromPrivatePem(privPem),
    signed_at: new Date().toISOString(),
  };
  writeFileSync(outPath, JSON.stringify(out, null, 2) + '\n');
  console.log(`Signed OTA written to ${outPath} (key ${out.key_id}, version ${bundle.version})`);
}

main();
