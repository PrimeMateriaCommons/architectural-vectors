import { createHash, sign as cryptoSign } from 'node:crypto';

export function canonicalize(v) {
  if (v === null) return 'null';
  if (typeof v === 'boolean') return v ? 'true' : 'false';
  if (typeof v === 'number') return JSON.stringify(v);
  if (typeof v === 'string') return JSON.stringify(v);
  if (Array.isArray(v)) return '[' + v.map(canonicalize).join(',') + ']';
  if (typeof v === 'object') {
    const keys = Object.keys(v).sort();
    return '{' + keys.map((k) => JSON.stringify(k) + ':' + canonicalize(v[k])).join(',') + '}';
  }
  throw new Error('Unsupported type: ' + typeof v);
}

export function jcsSha256(obj) {
  return 'sha256:' + createHash('sha256').update(canonicalize(obj), 'utf8').digest('hex');
}

export function signPayload(payload, privPem) {
  const bytes = Buffer.from(canonicalize(payload), 'utf8');
  return cryptoSign(null, bytes, privPem).toString('base64');
}

export function keyIdFromPublicPem(pubPem) {
  return 'sha256:' + createHash('sha256').update(pubPem, 'utf8').digest('hex');
}
