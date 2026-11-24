import assert from 'node:assert/strict';
import { test } from 'node:test';
import { HIERARCHY, makeSnapshot } from './fixture.js';
import { RESULT_CAP, capItems, defaultKind, gateFor, hierarchyLevels, linkingIssues, orderKinds, parseAddress, requiredBy } from './project.js';

/** @param {Partial<import('./project.js').ItemKind> & {name: string}} k @returns {import('./project.js').ItemKind} */
const kind = (k) => ({ aliases: [], scope: 'project', source_of_truth: 'markdown-first', source: null, link_namespaces: [], ...k });
const KINDS = [
  kind({ name: 'zeta', scope: 'issue', link_namespaces: ['cites'] }),
  kind({ name: 'rulebook', aliases: ['rb'], link_namespaces: ['obeys', 'cites'] }),
  kind({ name: 'check', source: 'store/gates.toml', source_of_truth: 'registry-first' }),
];
/** @param {string} kindName @param {string} scope @param {string} selfId @returns {import('./project.js').Item} */
const item = (kindName, scope, selfId) => ({ kind: kindName, scope, self_id: selfId, qualified_id: '', text: '' });

test('test_orderKinds_puts_project_kinds_first_and_defaultKind_picks_the_first', () => {
  assert.deepEqual(orderKinds(KINDS).map((k) => k.name), ['check', 'rulebook', 'zeta']);
  assert.equal(defaultKind(KINDS), 'check');
  assert.equal(defaultKind([KINDS[0]]), 'zeta');
  assert.equal(defaultKind([]), null);
});

test('test_parseAddress_resolves_aliases_and_both_scopes_and_rejects_sugar', () => {
  assert.deepEqual(parseAddress(KINDS, '@/rb/R-1'), { kind: 'rulebook', scope: '@', selfId: 'R-1' });
  assert.deepEqual(parseAddress(KINDS, '@/issue/abcd1234/zeta/Z-2'), { kind: 'zeta', scope: 'abcd1234', selfId: 'Z-2' });
  assert.equal(parseAddress(KINDS, 'abcd1234/Z-2'), null);
  assert.equal(parseAddress(KINDS, '@/unknown/X'), null);
});

test('test_linkingIssues_matches_only_the_kinds_link_namespaces_and_the_same_item', () => {
  const snapshot = makeSnapshot([
    { id: 'a', labels: ['obeys:@/rb/R-1'] },
    { id: 'b', labels: ['cites:@/rulebook/R-1', 'obeys:@/rulebook/R-1'] },
    { id: 'c', labels: ['other:@/rulebook/R-1', 'obeys:@/rulebook/R-2'] },
    { id: 'd', labels: ['cites:@/issue/abcd/zeta/Z-1'] },
  ]);
  const links = linkingIssues(snapshot, KINDS, item('rulebook', '@', 'R-1'));
  assert.deepEqual(links.map((l) => [l.node.label, l.via]), [['Title a', ['obeys']], ['Title b', ['cites', 'obeys']]]);
  const issueLinks = linkingIssues(snapshot, KINDS, item('zeta', 'abcd1234', 'Z-1'));
  assert.deepEqual(issueLinks.map((l) => l.node.label), ['Title d']);
});

test('test_gateFor_needs_a_gate_registry_kind_and_a_declared_key', () => {
  const gates = [{ key: 'lint', title: 'Lint', stage: 'precheck', mode: 'auto' }];
  assert.equal(gateFor(gates, KINDS, item('check', '@', 'lint'))?.title, 'Lint');
  assert.equal(gateFor(gates, KINDS, item('check', '@', 'other')), null);
  assert.equal(gateFor(gates, KINDS, item('rulebook', '@', 'lint')), null);
});

test('test_requiredBy_lists_the_issues_requiring_the_gate', () => {
  const snapshot = makeSnapshot([{ id: 'a', gates: ['lint'] }, { id: 'b', gates: ['test'] }, { id: 'c' }]);
  assert.deepEqual(requiredBy(snapshot, 'lint').map((r) => r.title), ['Title a']);
});

test('test_hierarchyLevels_groups_types_by_level_outermost_first', () => {
  const levels = hierarchyLevels(HIERARCHY);
  assert.deepEqual(levels.map((l) => l.level), [...new Set(Object.values(HIERARCHY.types))].sort());
  assert.deepEqual(levels.flatMap((l) => l.types).sort(), Object.keys(HIERARCHY.types).sort());
  assert.deepEqual(levels.flatMap((l) => l.strategic), HIERARCHY.strategic_types);
});

test('test_capItems_keeps_the_first_entries_and_the_total', () => {
  const capped = capItems(Array.from({ length: RESULT_CAP + 5 }, (_, i) => i));
  assert.deepEqual([capped.shown.length, capped.total, capped.shown[0]], [RESULT_CAP, RESULT_CAP + 5, 0]);
});
