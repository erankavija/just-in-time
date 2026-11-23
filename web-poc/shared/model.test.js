import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fullId, HIERARCHY, makeSnapshot } from './fixture.js';
import { buildScene, containerLevels, coverage, defaultLevel, groupAt, openWork, UNGROUPED_KEY } from './model.js';

/** Two inner containers under one outer, plus loose leaves. */
const store = () =>
  makeSnapshot([
    { id: 'o1', type: 'outer' },
    { id: 'i1', type: 'inner', parent: 'o1' },
    { id: 'i2', type: 'inner', parent: 'o1' },
    { id: 'a', parent: 'i1' },
    { id: 'b', parent: 'i1', deps: ['a', 'x'] },
    { id: 'c', parent: 'i2', deps: ['b'] },
    { id: 'x', parent: 'i2', state: 'done' },
    { id: 'loose' },
  ]);

test('test_containerLevels_excludes_the_deepest_declared_level', () => {
  const levels = containerLevels(HIERARCHY).map((l) => l.level);
  assert.deepEqual(levels, [1, 2]);
});

test('test_defaultLevel_picks_the_lowest_level_covering_more_than_half', () => {
  const s = store();
  const work = openWork(s.graph);
  const covered = coverage(work.issues, work.byId, s.hierarchy);
  const level = defaultLevel(covered);
  const chosen = covered.find((c) => c.level === level);
  assert.ok(chosen && 2 * chosen.covered > chosen.total);
  assert.ok(covered.filter((c) => c.level > (level ?? 0)).every((c) => 2 * c.covered <= c.total));
});

test('test_defaultLevel_without_a_majority_takes_the_best_coverage_and_ties_go_lower', () => {
  assert.equal(defaultLevel([{ level: 1, covered: 2, total: 10 }, { level: 2, covered: 4, total: 10 }]), 2);
  assert.equal(defaultLevel([{ level: 1, covered: 3, total: 10 }, { level: 2, covered: 3, total: 10 }]), 2);
  assert.equal(defaultLevel([]), null);
});

test('test_openWork_orders_dependencies_first_and_folds_closed_dependencies_into_counts', () => {
  const work = openWork(store().graph);
  const position = new Map(work.issues.map((n, i) => [n.id, i]));
  work.openDeps.forEach((deps, id) =>
    deps.forEach((d) => assert.ok((position.get(d) ?? -1) < (position.get(id) ?? -1))),
  );
  assert.equal(work.closedDeps.get(fullId('b')), 1);
  assert.ok(work.issues.every((n) => n.state !== 'done'));
});

test('test_openWork_limit_keeps_a_dependency_closed_prefix', () => {
  const work = openWork(store().graph, 3);
  const kept = new Set(work.issues.map((n) => n.id));
  assert.equal(kept.size, 3);
  work.openDeps.forEach((deps) => deps.forEach((d) => assert.ok(kept.has(d))));
});

test('test_groupAt_puts_issues_without_a_container_in_one_ungrouped_group_last', () => {
  const s = store();
  const groups = groupAt(openWork(s.graph), s.hierarchy, 2);
  assert.equal(groups.at(-1)?.id, null);
  assert.equal(groups.filter((g) => g.id === null).length, 1);
  assert.ok(groups.at(-1)?.members.some((m) => m.id === fullId('loose')));
});

test('test_buildScene_shows_cards_up_to_the_threshold_and_groups_above_it', () => {
  const s = store();
  const work = openWork(s.graph);
  const at = (/** @type {number} */ threshold) => buildScene(work, s.hierarchy, { level: 2, threshold, expanded: new Set() });
  assert.equal(at(work.issues.length).mode, 'cards');
  assert.equal(at(work.issues.length).nodes.length, work.issues.length);
  const grouped = at(work.issues.length - 1);
  assert.equal(grouped.mode, 'groups');
  assert.ok(grouped.nodes.every((n) => n.kind === 'group'));
});

test('test_buildScene_expands_a_group_into_cards_and_weights_edges_between_groups', () => {
  const s = store();
  const work = openWork(s.graph);
  const key = `group:${fullId('i1')}`;
  const scene = buildScene(work, s.hierarchy, { level: 2, threshold: 0, expanded: new Set([key]) });
  const cards = scene.nodes.filter((n) => n.kind === 'card').map((n) => n.key);
  assert.deepEqual(new Set(cards), new Set(['i1', 'a', 'b'].map(fullId)));
  assert.ok(scene.edges.some((e) => e.from === fullId('b') && e.to === `group:${fullId('i2')}`));
  const collapsed = buildScene(work, s.hierarchy, { level: 2, threshold: 0, expanded: new Set() });
  assert.ok(collapsed.edges.every((e) => e.from !== e.to && e.weight >= 1));
  assert.ok(collapsed.last.has(UNGROUPED_KEY));
});
