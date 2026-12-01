import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fullId, makeSnapshot } from './fixture.js';
import { findIssues, MIN_QUERY } from './search.js';

const TITLES = new Map([
  ['aa1', 'Rebase the branches'],
  ['bb1', 'Carry verdicts across a rebase'],
  ['cc1', 'Prebuilt binaries'],
  ['dd1', 'Unrelated'],
  ['reb', 'Unrelated too'],
]);
const nodes = makeSnapshot([...TITLES.keys()].map((id) => ({ id, state: id === 'bb1' ? 'done' : 'ready' }))).graph.nodes.map((n) => ({
  ...n,
  label: [...TITLES].find(([id]) => fullId(id) === n.id)?.[1] ?? n.label,
}));
const find = (/** @type {string} */ q, described = new Set()) => findIssues(nodes, q, described, 10);

test('test_findIssues_ranks_id_then_title_word_start_then_inside_a_word_then_description', () => {
  const hits = find('reb', new Set([fullId('dd1')]));
  assert.deepEqual(
    hits.map((h) => [h.node.id, h.where]),
    [
      [fullId('reb'), 'id'],
      [fullId('aa1'), 'title'],
      [fullId('bb1'), 'title'],
      [fullId('cc1'), 'title'],
      [fullId('dd1'), 'description'],
    ],
  );
});

test('test_findIssues_puts_open_issues_before_closed_ones_within_a_place', () => {
  const hits = find('rebase');
  assert.deepEqual(
    hits.map((h) => h.node.id),
    [fullId('aa1'), fullId('bb1')],
  );
});

test('test_findIssues_ignores_case_and_a_query_shorter_than_the_minimum', () => {
  assert.equal(find('REBASE').length, 2);
  assert.deepEqual(find('r'.repeat(MIN_QUERY - 1)), []);
});

test('test_findIssues_returns_at_most_the_limit', () => {
  assert.equal(findIssues(nodes, 'ase', new Set(), 1).length, 1);
});
