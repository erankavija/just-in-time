import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HIERARCHY } from './fixture.js';
import { levelTones } from './openwork.js';

test('test_levelTones_tones_types_by_declared_level_rank_with_the_deepest_level_neutral', () => {
  const tones = levelTones({ ...HIERARCHY, icons: { inner: 'I' } });
  assert.deepEqual(['outer', 'inner', 'leaf', 'leafish'].map(tones.tone), ['lv-0', 'lv-1', 'lv-leaf', 'lv-leaf']);
  assert.equal(tones.tone('undeclared'), 'lv-none');
  assert.equal(tones.tone(null), 'lv-none');
  assert.equal(tones.icon('inner'), 'I');
  assert.equal(tones.icon('outer'), '');
  assert.deepEqual(tones.legend.map((r) => [r.tone, r.types.map((t) => t.name)]), [['lv-0', ['outer']], ['lv-1', ['inner']], ['lv-leaf', ['leaf', 'leafish']]]);
});

test('test_levelTones_follows_a_differently_declared_hierarchy', () => {
  const tones = levelTones({ types: { a: 10, b: 20, c: 30, d: 40, e: 50, f: 60, g: 70 }, strategic_types: [], icons: {} });
  assert.deepEqual(['a', 'b', 'e', 'f', 'g'].map(tones.tone), ['lv-0', 'lv-1', 'lv-4', 'lv-4', 'lv-leaf']);
});
