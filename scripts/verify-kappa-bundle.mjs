#!/usr/bin/env node
import { createHash, verify } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { canonicalize } from './jcs-sign.mjs';

const [, , bundlePath, pubKeyPath] = process.argv;
if (!bundlePath || !pubKeyPath) {
  console.error('usage: verify-kappa-bundle.mjs <bundle.sig> <ml-dsa-87-public.pem>');
  process.exit(2);
}

const pubPem = readFileSync(pubKeyPath, 'utf8');
const signed = JSON.parse(readFileSync(bundlePath, 'utf8'));
if (!signed || typeof signed !== 'object' || typeof signed.signature !== 'string' || !signed.bundle || typeof signed.bundle !== 'object') {
  console.error(`VERIFY FAIL: ${bundlePath} missing signature or bundle`);
  process.exit(1);
}

const payload = Buffer.from(canonicalize(signed.bundle), 'utf8');
const ok = verify(null, payload, pubPem, Buffer.from(signed.signature, 'base64'));
if (!ok) {
  console.error(`VERIFY FAIL: ${bundlePath} ML-DSA-87 signature invalid`);
  process.exit(1);
}
console.log(`VERIFY PASS: ${bundlePath} (key sha256:${createHash('sha256').update(pubPem, 'utf8').digest('hex')})`);
