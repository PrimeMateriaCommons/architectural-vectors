import test from 'node:test';
import assert from 'node:assert';
import { validatePayload } from './server.js';

test('validatePayload accepts valid webhook payload', () => {
  const json = JSON.stringify({ event: 'build.complete', timestamp: 1730400000, data: { ok: true } });
  const result = validatePayload(json);
  assert.strictEqual(result.event, 'build.complete');
  assert.strictEqual(result.timestamp, 1730400000);
});

test('validatePayload rejects invalid JSON', () => {
  assert.throws(() => {
    validatePayload('not json');
  }, /Payload validation failed/);
});

test('validatePayload rejects missing event or timestamp', () => {
  assert.throws(() => {
    validatePayload(JSON.stringify({ event: 'test' }));
  }, /Invalid payload structure/);
});
