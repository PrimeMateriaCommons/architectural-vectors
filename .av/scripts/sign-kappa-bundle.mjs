#!/usr/bin/env node
/*!
 * Phase 4 Item 1 — Offline ML-DSA-87 signing of (claim_kappa, theory_kappa, verdict) bundles.
 *
 * Reads a JSON bundle file:
 *   {
 *     "claim_id": "kuramoto.locking",
 *     "claim_level": "universal",
 *     "claim_kappa": "sha256:...",
 *     "theory_kappa": "sha256:...",
 *     "cone_state": "closed",
 *     "method": "lean4.kernel_check",
 *     "chain_verdict": "proved",
 *     "cone": ["kuramoto.sin_range", "kuramoto.sin_surjective_pos_cos"],
 *     "verdict": { ... }
 * }
 *
 * Writes:
 *   {
 *     "bundle": <input>,
 *     "signature": "<base64 ml-dsa-87 signature>",
 *     "algorithm": "ml-dsa-87",
 *     "key_id": "sha256:<hex of public key>",
 *     "signed_at": "<ISO timestamp>",
 *     "kernel_version": "lean 4.37.0"
 * }
 *
 * Usage: sign-kappa-bundle.mjs <bundle.json> <out.json> [private-key.pem]
 * Default private key: apps/.av/keys/ml-dsa-87-private.pem (or av-keys/ml-dsa-87-private.pem)
 */
import { createHash, createPublicKey, sign as cryptoSign } from 'node:crypto';
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { canonicalize } from './jcs-sign.mjs';

const AV_DIR = join(process.cwd(), 'apps', '.av');
const DEFAULT_PRIVATE_KEYS = [
  join(process.cwd(), 'av-keys', 'ml-dsa-87-private.pem'),
  join(AV_DIR, 'keys', 'ml-dsa-87-private.pem'),
];

function findPrivateKey(cliKey) {
  if (cliKey && existsSync(cliKey)) return cliKey;
  for (const p of DEFAULT_PRIVATE_KEYS) if (existsSync(p)) return p;
  throw new Error('No ML-DSA-87 private key found. Pass one as 3rd arg or place it at av-keys/ml-dsa-87-private.pem or apps/.av/keys/ml-dsa-87-private.pem');
}

function keyIdFromPrivatePem(privPem) {
  const pubPem = createPublicKey(privPem).export({ type: 'spki', format: 'pem' });
  return 'sha256:' + createHash('sha256').update(pubPem, 'utf8').digest('hex');
}

function main() {
  const [bundlePath, outPath, keyPath] = process.argv.slice(2);
  if (!bundlePath || !outPath) {
    console.error('Usage: sign-kappa-bundle.mjs <bundle.json> <out.json> [private-key.pem]');
    process.exit(2);
  }
  const bundle = JSON.parse(readFileSync(bundlePath, 'utf8'));
  const privPem = readFileSync(findPrivateKey(keyPath), 'utf8');
  const payload = Buffer.from(canonicalize(bundle), 'utf8');
  const sig = cryptoSign(null, Buffer.from(payload, 'utf8'), privPem);
  const out = {
    bundle,
    signature: sig.toString('base64'),
    algorithm: 'ml-dsa-87',
    key_id: keyIdFromPrivatePem(privPem),
    signed_at: new Date().toISOString(),
    kernel_version: 'lean 4.37.0',
  };
  writeFileSync(outPath, JSON.stringify(out, null, 2) + '\n');
  console.log(`Signed bundle written to ${outPath} (key ${out.key_id})`);
}

main();
