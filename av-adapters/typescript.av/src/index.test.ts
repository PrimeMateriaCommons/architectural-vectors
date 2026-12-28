import test from 'node:test';
import assert from 'node:assert';
import { validateGovernanceIntent } from './index.js';

test('validateGovernanceIntent accepts valid intent', () => {
  const json = JSON.stringify({ action: 'execute', payload: { id: 1 }, timestamp: 1730400000 });
  const res = validateGovernanceIntent(json);
  assert.strictEqual(res.action, 'execute');
  assert.strictEqual(res.timestamp, 1730400000);
});

test('validateGovernanceIntent rejects malformed intent', () => {
  assert.throws(() => {
    validateGovernanceIntent(JSON.stringify({ action: 'test' }));
  }, /Malformed governance intent structure/);
});
