import assert from 'node:assert/strict';
import { test } from 'node:test';
import { capItems, defaultKind, orderKinds, RESULT_CAP } from './project.js';

/** @param {Partial<import('./project.js').ItemKind> & {name: string}} k @returns {import('./project.js').ItemKind} */
const kind = (k) => ({ aliases: [], scope: 'project', source_of_truth: 'markdown-first', source: null, link_namespaces: [], ...k });
const KINDS = [
  kind({ name: 'zeta', scope: 'issue', link_namespaces: ['cites'] }),
  kind({ name: 'rulebook', aliases: ['rb'], link_namespaces: ['obeys', 'cites'] }),
  kind({ name: 'check', source: 'store/gates.toml', source_of_truth: 'registry-first' }),
];

test('test_orderKinds_puts_project_kinds_first', () => {
  assert.deepEqual(
    orderKinds(KINDS).map((k) => k.name),
    ['check', 'rulebook', 'zeta'],
  );
});

test('test_defaultKind_picks_the_first_ordered_kind_or_none', () => {
  assert.equal(defaultKind(KINDS), 'check');
  assert.equal(defaultKind([KINDS[0]]), 'zeta');
  assert.equal(defaultKind([]), null);
});

test('test_capItems_keeps_the_first_entries_and_the_total', () => {
  const capped = capItems(Array.from({ length: RESULT_CAP + 5 }, (_, i) => i));
  assert.deepEqual([capped.shown.length, capped.total, capped.shown[0]], [RESULT_CAP, RESULT_CAP + 5, 0]);
});
