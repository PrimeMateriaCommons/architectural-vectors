/**
 * ADR-0403: Local kappa-derived alias for `.av` domains.
 *
 * alias = base32_rfc4648_lower_nopad( sha256( utf8(canonical_domain_name) || 0x00 || utf8(canonical_key_id) ) )[0:10]
 *
 * Stable across head-pointer updates / retracts / re-publishes; changes only on key rotation.
 * No external service, no token, no outbound dependency.
 *
 * Test vectors (reproduce before shipping):
 *   myapp.av + sha256:4d37... → alias(10): ifluxfmk6d   (alias.ts vector)
 *   aipi-lite.av + aipi-lite-domain-v1 → alias(10): xfs3ho7abt   (ADR-AIPI-0002 pinned vector)
 */

import { createHash } from 'node:crypto';

const BASE32_ALPHABET = 'abcdefghijklmnopqrstuvwxyz234567';

function base32Encode(buf: Buffer): string {
  let bits = 0;
  let value = 0;
  let out = '';
  for (const byte of buf) {
    value = (value << 8) | byte;
    bits += 8;
    while (bits >= 5) {
      out += BASE32_ALPHABET[(value >>> (bits - 5)) & 31];
      bits -= 5;
    }
  }
  if (bits > 0) out += BASE32_ALPHABET[(value << (5 - bits)) & 31];
  return out;
}

/** Lowercase, NFC-normalized, trailing dot stripped. IDN→punycode not implemented (no IDN inputs expected locally). */
export function normalizeName(name: string): string {
  return String(name ?? '').toLowerCase().normalize('NFC').replace(/\.$/, '');
}

/** Canonical form: lowercase only. The key_id is hashed verbatim (per ADR-0403 / ADR-AIPI-0002);
 *  do NOT prefix with `sha256:`, that would change the derived alias. */
export function normalizeKeyId(keyId: string): string {
  return String(keyId ?? '').toLowerCase();
}

/** Full alias derivation: sha256(name || NUL || key_id) then base32, sliced to `length`. */
export function deriveAlias(domain: string, keyId: string, length = 10): string {
  // key_id is hashed verbatim (canonical lowercase only); see normalizeKeyId.
  const input = Buffer.concat([
    Buffer.from(normalizeName(domain), 'utf8'),
    Buffer.from([0x00]),
    Buffer.from(normalizeKeyId(keyId), 'utf8'),
  ]);
  return base32Encode(createHash('sha256').update(input).digest()).slice(0, length);
}
