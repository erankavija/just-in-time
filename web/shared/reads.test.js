import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NOW } from './fixture.js';
import { readParams } from './params.js';
import { listKey, viewReads } from './reads.js';
import { timelineRange } from './timeline.js';

test('test_viewReads_asks_each_view_for_its_scoped_reads_only', () => {
  const reads = (/** @type {string} */ query) => viewReads(readParams(query), NOW);
  assert.deepEqual(reads('?view=graph&sel=abc'), { record: null, around: null, list: null, days: false });
  assert.deepEqual(reads('?view=issue&id=abc'), { record: 'abc', around: 'abc', list: null, days: false });
  assert.deepEqual(reads('?view=container&id=box&sel=abc'), { record: 'box', around: 'box', list: { under: 'box' }, days: false });
  const range = timelineRange(readParams(''), NOW);
  assert.deepEqual(reads(''), { record: null, around: null, list: { from: range.start, to: range.end }, days: true });
  assert.notEqual(listKey(reads('').list), listKey(reads('?view=container&id=box').list));
});
