import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fullId, HIERARCHY, makeSnapshot } from './fixture.js';
import { containerLevels, coverage, defaultLevel, groupAt, hierarchyLevels, openWork } from './model.js';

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
  assert.equal(
    defaultLevel([
      { level: 1, covered: 2, total: 10 },
      { level: 2, covered: 4, total: 10 },
    ]),
    2,
  );
  assert.equal(
    defaultLevel([
      { level: 1, covered: 3, total: 10 },
      { level: 2, covered: 3, total: 10 },
    ]),
    2,
  );
  assert.equal(defaultLevel([]), null);
});

test('test_openWork_orders_dependencies_first_and_keeps_only_open_issues', () => {
  const work = openWork(store().graph);
  const position = new Map(work.issues.map((n, i) => [n.id, i]));
  work.openDeps.forEach((deps, id) => deps.forEach((d) => assert.ok((position.get(d) ?? -1) < (position.get(id) ?? -1))));
  assert.ok(work.issues.every((n) => n.state !== 'done'));
});

test('test_openWork_counts_closed_dependencies_a_scoped_graph_leaves_out_from_the_server', () => {
  const { graph } = store();
  const open = graph.nodes.filter((n) => n.state !== 'done');
  const ids = new Set(open.map((n) => n.id));
  const scoped = { ...graph, nodes: open, edges: graph.edges.filter((e) => ids.has(e.to)) };
  const work = openWork(scoped);
  for (const n of open) assert.equal(work.closedDeps.get(n.id), n.closed_dependencies);
  assert.ok(open.some((n) => (n.closed_dependencies ?? 0) > 0));
});

test('test_groupAt_puts_issues_without_a_container_in_one_ungrouped_group_last', () => {
  const s = store();
  const groups = groupAt(openWork(s.graph), s.hierarchy, 2);
  assert.equal(groups.at(-1)?.id, null);
  assert.equal(groups.filter((g) => g.id === null).length, 1);
  assert.ok(groups.at(-1)?.members.some((m) => m.id === fullId('loose')));
});

test('test_hierarchyLevels_groups_types_by_level_outermost_first', () => {
  const levels = hierarchyLevels(HIERARCHY);
  assert.deepEqual(
    levels.map((l) => l.level),
    [...new Set(Object.values(HIERARCHY.types))].sort(),
  );
  assert.deepEqual(levels.flatMap((l) => l.types).sort(), Object.keys(HIERARCHY.types).sort());
  assert.deepEqual(
    levels.flatMap((l) => l.strategic),
    HIERARCHY.strategic_types,
  );
});
