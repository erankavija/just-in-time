import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fullId, HIERARCHY, makeSnapshot } from './fixture.js';
import { levelTones, prepareOpenWork } from './openwork.js';
import { readParams } from './params.js';

test('test_levelTones_tones_types_by_declared_level_rank_with_the_deepest_level_neutral', () => {
  const tones = levelTones({ ...HIERARCHY, icons: { inner: 'I' } });
  assert.deepEqual(['outer', 'inner', 'leaf', 'leafish'].map(tones.tone), ['lv-0', 'lv-1', 'lv-leaf', 'lv-leaf']);
  assert.equal(tones.tone('undeclared'), 'lv-none');
  assert.equal(tones.tone(null), 'lv-none');
  assert.equal(tones.icon('inner'), 'I');
  assert.equal(tones.icon('outer'), '');
  assert.deepEqual(
    tones.legend.map((r) => [r.tone, r.types.map((t) => t.name)]),
    [
      ['lv-0', ['outer']],
      ['lv-1', ['inner']],
      ['lv-leaf', ['leaf', 'leafish']],
    ],
  );
});

test('test_levelTones_follows_a_differently_declared_hierarchy', () => {
  const tones = levelTones({ types: { a: 10, b: 20, c: 30, d: 40, e: 50, f: 60, g: 70 }, strategic_types: [], icons: {} });
  assert.deepEqual(['a', 'b', 'e', 'f', 'g'].map(tones.tone), ['lv-0', 'lv-1', 'lv-4', 'lv-4', 'lv-leaf']);
});

/** One outer container of six inner ones, each holding three open leaves. */
const wide = makeSnapshot([
  { id: 'o', type: 'outer' },
  ...['a', 'b', 'c', 'd', 'e', 'f'].flatMap((k) => [
    { id: `i${k}`, type: 'inner', parent: 'o' },
    ...[1, 2, 3].map((n) => ({ id: `l${k}${n}`, type: 'leaf', parent: `i${k}`, state: 'ready' })),
  ]),
]);

test('test_prepareOpenWork_shows_cards_when_they_fit_and_steps_up_a_level_when_groups_do_not', () => {
  const params = readParams('');
  const roomy = prepareOpenWork(wide, params, { width: 5000, height: 5000 }, 12);
  assert.equal(roomy.scene.mode, 'cards');
  assert.equal(roomy.movedFrom, null);
  // Six inner groups do not fit one row of this height; the one outer group does.
  const low = { width: 1000, height: 70 };
  const moved = prepareOpenWork(wide, params, low, 12);
  assert.deepEqual([moved.scene.mode, moved.level, moved.movedFrom], ['groups', 1, moved.defaultLevel]);
  assert.equal(moved.defaultLevel, 2);
  // A level the URL chose stays, and expanding a group never moves the level.
  assert.equal(prepareOpenWork(wide, { ...params, level: 2 }, low, 12).level, 2);
  const expanded = prepareOpenWork(wide, { ...params, expanded: new Set([`group:${fullId('o')}`]) }, low, 12);
  assert.equal(expanded.level, 1);
  assert.equal(expanded.scene.frames.length, 1);
});
