/**
 * ADR-0403: Local kappa-derived alias for `.av` domains.
 *
 * alias = base32_rfc4648_lower_nopad( sha256( utf8(canonical_domain_name) || 0x00 || utf8(canonical_key_id) ) )[0:10]
 *
 * Stable across head-pointer updates / retracts / re-publishes; changes only on key rotation.
 * No external service, no token, no outbound dependency.
 *
 * Test vector (reproduce before shipping):
 *   domain:    myapp.av
 *   key_id:    sha256:4d37eb08cf76418088d702c7a0713a1a01e67998d0ca3aa306fbc8f67821385b
 *   sha256:    41574b958af0fd8143ff54e7076ab4c9827471ec74e34d8623db5872f54e37e7
 *   base32:    ifluxfmk6d6ycq77kttqo2vuzgbhi4pmotru3brd3nmhf5kog7tq
 *   alias(10): ifluxfmk6d
 *   alias(12): ifluxfmk6d6y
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

/** Prefixed form `sha256:<64 lowercase hex>`. Bare hex normalized to prefixed form. */
export function normalizeKeyId(keyId: string): string {
  const k = String(keyId ?? '').toLowerCase();
  return k.startsWith('sha256:') ? k : `sha256:${k}`;
}

/** Full alias derivation: sha256(name || NUL || key_id) then base32, sliced to `length`. */
export function deriveAlias(domain: string, keyId: string, length = 10): string {
  const input = Buffer.concat([
    Buffer.from(normalizeName(domain), 'utf8'),
    Buffer.from([0x00]),
    Buffer.from(normalizeKeyId(keyId), 'utf8'),
  ]);
  return base32Encode(createHash('sha256').update(input).digest()).slice(0, length);
}
