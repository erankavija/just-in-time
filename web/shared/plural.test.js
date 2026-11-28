import assert from 'node:assert/strict';
import { test } from 'node:test';
import { counted } from './plural.js';

test('test_counted_uses_the_singular_for_one_and_the_plural_otherwise', () => {
  assert.equal(counted(1, 'container'), '1 container');
  assert.equal(counted(0, 'container'), '0 containers');
  assert.equal(counted(2, 'match', 'matches'), '2 matches');
});
