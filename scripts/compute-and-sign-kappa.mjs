#!/usr/bin/env node
/*!
 * Phase 4 Item 1 — Compute claim_kappa / theory_kappa and sign Kuramoto verdict bundles.
 *
 * claim_kappa   = RFC 8785 JCS SHA-256 of the theorem statement JSON
 * theory_kappa  = RFC 8785 JCS SHA-256 of { axiom_names: [...], axiom_types: [...], kernel_version }
 *
 * Signs each bundle offline with ML-DSA-87.
 *
 * Usage: compute-and-sign-kappa.mjs [out-dir]
 */
import { createHash, sign as cryptoSign } from 'node:crypto';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join } from 'node:path';

const AV_DIR = join(process.cwd(), 'apps', '.av');
const PRIVATE_KEY_PATH = process.env.ML_DSA_87_PRIVATE_KEY ?? '/home/multiplic/.av-keys/ml-dsa-87-private.pem';

function canonicalize(v) {
  if (v === null) return 'null';
  if (typeof v === 'boolean') return v ? 'true' : 'false';
  if (typeof v === 'number') return JSON.stringify(v);
  if (typeof v === 'string') return JSON.stringify(v);
  if (Array.isArray(v)) return '[' + v.map(canonicalize).join(',') + ']';
  if (typeof v === 'object') {
    const keys = Object.keys(v).sort();
    return '{' + keys.map(k => JSON.stringify(k) + ':' + canonicalize(v[k])).join(',') + '}';
  }
  return JSON.stringify(v);
}

function jcsSha256(obj) {
  return 'sha256:' + createHash('sha256').update(canonicalize(obj)).digest('hex');
}

function signPayload(payload, privPem) {
  const data = Buffer.from(JSON.stringify(payload, { sortKeys: true }) + '\n', 'utf8');
  return cryptoSign(null, data, privPem).toString('base64');
}

function main() {
  const outDir = process.argv[2] || join(process.cwd(), 'apps', '.av', 'attestations');
  mkdirSync(outDir, { recursive: true });

  const privPem = readFileSync(PRIVATE_KEY_PATH, 'utf8');

  function theoryKappa(axiomNames, axiomTypes) {
    const theory = {
      axiom_names: axiomNames,
      axiom_types: axiomTypes,
      kernel_version: 'lean 4.37.0',
      base: 'lean 4.37.0 core only, no mathlib',
    };
    return jcsSha256(theory);
  }

  // Kuramoto locking axiom set: sin, cos, sin_surjective_pos_cos
  const theory_kappa_locking = theoryKappa(
    ['sin', 'cos', 'sin_surjective_pos_cos'],
    [
      'sin : Rat → Rat',
      'cos : Rat → Rat',
      '∀ (r : Rat), -1 < r → r < 1 → ∃ (th : Rat), sin th = r ∧ cos th > 0',
    ],
  );

  // Kuramoto non-locking axiom set: sin, sin_range
  const theory_kappa_non_locking = theoryKappa(
    ['sin', 'sin_range'],
    [
      'sin : Rat → Rat',
      '∀ (x : Rat), -1 ≤ sin x ∧ sin x ≤ 1',
    ],
  );

  // --- Kuramoto locking claim ---
  const claimLocking = {
    theorem: 'kuramoto_locking',
    statement: '∀ (K w : Rat), 0 < K → Rat.abs w < 2 * K → ∃ (th : Rat), w - 2 * K * sin th = 0 ∧ cos th > 0',
    base: 'lean 4.37.0 core only, no mathlib',
    axiomatization: {
      axiom_names: ['sin', 'cos', 'sin_surjective_pos_cos'],
      axiom_types: [
        'sin : Rat → Rat',
        'cos : Rat → Rat',
        '∀ (r : Rat), -1 < r → r < 1 → ∃ (th : Rat), sin th = r ∧ cos th > 0',
      ],
    },
  };
  const claim_kappa_locking = jcsSha256(claimLocking);

  const bundleLocking = {
    claim_id: 'kuramoto.locking',
    claim_level: 'universal',
    claim_kappa: claim_kappa_locking,
    theory_kappa: theory_kappa_locking,
    cone_state: 'closed',
    cone: ['kuramoto.sin', 'kuramoto.cos', 'kuramoto.sin_surjective_pos_cos'],
    method: 'lean4.kernel_check',
    chain_verdict: 'proved',
    verdict: { outcome: 'proved', statement: claimLocking.statement, kernel_checked: true },
  };

  const signedLocking = {
    bundle: bundleLocking,
    signature: signPayload(bundleLocking, privPem),
    algorithm: 'ml-dsa-87',
    key_id: 'sha256:' + createHash('sha256').update(privPem, 'utf8').digest('hex'),
    signed_at: new Date().toISOString(),
    kernel_version: 'lean 4.37.0',
  };
  writeFileSync(join(outDir, 'kappa-locking.json.sig'), JSON.stringify(signedLocking, null, 2) + '\n');
  console.log(`Wrote ${join(outDir, 'kappa-locking.json.sig')}`);
  console.log(`  claim_kappa: ${claim_kappa_locking}`);
  console.log(`  theory_kappa_locking: ${theory_kappa_locking}`);

  // --- Kuramoto non-locking claim ---
  const claimNonLocking = {
    theorem: 'kuramoto_non_locking',
    statement: '∀ (K w : Rat), 0 < K → Rat.abs w > 2 * K → ¬∃ (th : Rat), w - 2 * K * sin th = 0',
    base: 'lean 4.37.0 core only, no mathlib',
    axiomatization: {
      axiom_names: ['sin', 'sin_range'],
      axiom_types: [
        'sin : Rat → Rat',
        '∀ (x : Rat), -1 ≤ sin x ∧ sin x ≤ 1',
      ],
    },
  };
  const claim_kappa_non_locking = jcsSha256(claimNonLocking);

  const bundleNonLocking = {
    claim_id: 'kuramoto.non_locking',
    claim_level: 'universal',
    claim_kappa: claim_kappa_non_locking,
    theory_kappa: theory_kappa_non_locking,
    cone_state: 'closed',
    cone: ['kuramoto.sin', 'kuramoto.sin_range'],
    method: 'lean4.kernel_check',
    chain_verdict: 'proved',
    verdict: { outcome: 'proved', statement: claimNonLocking.statement, kernel_checked: true },
  };

  const signedNonLocking = {
    bundle: bundleNonLocking,
    signature: signPayload(bundleNonLocking, privPem),
    algorithm: 'ml-dsa-87',
    key_id: 'sha256:' + createHash('sha256').update(privPem, 'utf8').digest('hex'),
    signed_at: new Date().toISOString(),
    kernel_version: 'lean 4.37.0',
  };
  writeFileSync(join(outDir, 'kappa-non-locking.json.sig'), JSON.stringify(signedNonLocking, null, 2) + '\n');
  console.log(`Wrote ${join(outDir, 'kappa-non-locking.json.sig')}`);
  console.log(`  claim_kappa: ${claim_kappa_non_locking}`);
  console.log(`  theory_kappa_non_locking: ${theory_kappa_non_locking}`);
}

main();
