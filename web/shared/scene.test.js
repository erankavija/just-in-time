import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fullId, makeSnapshot, rng } from './fixture.js';
import { geometryFor } from './layout.js';
import { openWork, UNGROUPED_KEY } from './model.js';
import { frameKeys } from './openwork.js';
import { buildScene, layoutScene } from './scene.js';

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
    { id: 'd', parent: 'o1' },
    { id: 'i3', type: 'inner', parent: 'o1' },
    { id: 'loose' },
  ]);
const group = (/** @type {string} */ id) => `group:${fullId(id)}`;
const AREA = { width: 1400, height: 800 };

test('test_buildScene_draws_one_card_per_open_issue_in_cards_mode_and_groups_in_groups_mode', () => {
  const s = store();
  const work = openWork(s.graph);
  const at = (/** @type {'cards'|'groups'} */ mode) => buildScene(work, s.hierarchy, { level: 2, mode, expanded: new Set() });
  assert.equal(at('cards').mode, 'cards');
  assert.equal(at('cards').nodes.length, work.issues.length);
  const grouped = at('groups');
  assert.equal(grouped.mode, 'groups');
  assert.ok(grouped.nodes.every((n) => n.kind === 'group' || [fullId('i3'), fullId('o1')].includes(n.key)));
  assert.ok(grouped.last.has(UNGROUPED_KEY));
});

test('test_buildScene_expands_a_deepest_level_group_into_a_frame_of_cards_and_weights_edges_between_groups', () => {
  const s = store();
  const work = openWork(s.graph);
  const scene = buildScene(work, s.hierarchy, { level: 2, mode: 'groups', expanded: new Set([group('i1')]) });
  assert.deepEqual(
    scene.frames.map((f) => f.key),
    [group('i1')],
  );
  const cards = scene.nodes.filter((n) => n.frame === group('i1'));
  assert.deepEqual(new Set(cards.map((n) => n.key)), new Set(['i1', 'a', 'b'].map(fullId)));
  assert.ok(cards.every((n) => n.kind === 'card'));
  assert.ok(scene.edges.some((e) => e.from === fullId('b') && e.to === group('i2')));
  const collapsed = buildScene(work, s.hierarchy, { level: 2, mode: 'groups', expanded: new Set() });
  assert.ok(collapsed.edges.every((e) => e.from !== e.to && e.weight >= 1));
});

test('test_buildScene_expands_a_group_into_its_next_level_groups_and_expands_those_in_turn', () => {
  const s = store();
  const work = openWork(s.graph);
  const outer = buildScene(work, s.hierarchy, { level: 1, mode: 'groups', expanded: new Set([group('o1')]) });
  const inside = outer.nodes.filter((n) => n.frame === group('o1'));
  assert.deepEqual(new Set(inside.filter((n) => n.kind === 'group').map((n) => n.key)), new Set([group('i1'), group('i2')]));
  // The outer container and a member with no inner container are cards.
  assert.deepEqual(new Set(inside.filter((n) => n.kind === 'card').map((n) => n.key)), new Set(['o1', 'd', 'i3'].map(fullId)));
  const nested = buildScene(work, s.hierarchy, { level: 1, mode: 'groups', expanded: new Set([group('o1'), group('i1')]) });
  assert.deepEqual(
    nested.frames.map((f) => [f.key, f.frame]),
    [
      [group('o1'), null],
      [group('i1'), group('o1')],
    ],
  );
  assert.ok(nested.nodes.some((n) => n.key === fullId('a') && n.frame === group('i1')));
  // A nested key under a collapsed group has no effect.
  const hidden = buildScene(work, s.hierarchy, { level: 1, mode: 'groups', expanded: new Set([group('i1')]) });
  assert.equal(hidden.frames.length, 0);
});

test('test_buildScene_draws_a_container_whose_only_open_member_is_itself_as_a_card', () => {
  const s = store();
  const scene = buildScene(openWork(s.graph), s.hierarchy, { level: 2, mode: 'groups', expanded: new Set() });
  assert.ok(scene.nodes.some((n) => n.key === fullId('i3') && n.kind === 'card'));
  assert.ok(scene.nodes.every((n) => n.kind === 'card' || n.group?.members.some((m) => m.id !== n.group?.id)));
});

test('test_buildScene_draws_an_open_container_above_the_grouping_level_as_a_card_outside_ungrouped', () => {
  const s = store();
  const scene = buildScene(openWork(s.graph), s.hierarchy, { level: 2, mode: 'groups', expanded: new Set() });
  assert.ok(scene.nodes.some((n) => n.key === fullId('o1') && n.kind === 'card' && n.frame === null));
  const ungrouped = scene.nodes.find((n) => n.key === UNGROUPED_KEY);
  assert.ok(ungrouped?.group?.members.length && ungrouped.group.members.every((m) => m.type !== 'outer'));
});

test('test_frameKeys_holds_a_frame_and_every_frame_inside_it', () => {
  const s = store();
  const scene = buildScene(openWork(s.graph), s.hierarchy, { level: 1, mode: 'groups', expanded: new Set([group('o1'), group('i1')]) });
  assert.deepEqual(frameKeys(scene, group('o1')), new Set([group('o1'), group('i1')]));
  assert.deepEqual(frameKeys(scene, group('i1')), new Set([group('i1')]));
});

/** A random three-level store with random dependencies and expansions; ids end in `z` so zero padding keeps them distinct. @param {number} seed */
function randomCase(seed) {
  const r = rng(seed);
  const outers = Array.from({ length: 1 + Math.floor(r() * 3) }, (_, i) => ({ id: `o${i}`, type: 'outer' }));
  const inners = Array.from({ length: 1 + Math.floor(r() * 5) }, (_, i) => ({
    id: `i${i}`,
    type: 'inner',
    parent: r() < 0.8 ? outers[Math.floor(r() * outers.length)].id : null,
  }));
  const leaves = Array.from({ length: 2 + Math.floor(r() * 30) }, (_, i) => ({
    id: `l${i}z`,
    parent: r() < 0.85 ? inners[Math.floor(r() * inners.length)].id : null,
  }));
  const specs = [
    ...outers,
    ...inners,
    ...leaves.map((l, i) => ({
      ...l,
      deps: leaves
        .slice(0, i)
        .filter(() => r() < 0.06)
        .map((d) => d.id),
    })),
  ];
  const expanded = new Set([...outers, ...inners].filter(() => r() < 0.6).map((c) => group(c.id)));
  if (r() < 0.3) expanded.add(UNGROUPED_KEY);
  return { snapshot: makeSnapshot(specs), expanded };
}

for (const orientation of /** @type {const} */ (['lr', 'tb'])) {
  test(`test_layoutScene_keeps_each_frames_members_inside_it_and_every_other_node_outside_${orientation}`, () => {
    const g = geometryFor(12, orientation);
    for (let seed = 1; seed <= 100; seed++) {
      const { snapshot, expanded } = randomCase(seed);
      const scene = buildScene(openWork(snapshot.graph), snapshot.hierarchy, { level: 1, mode: 'groups', expanded });
      const { boxes } = layoutScene(scene, g, AREA);
      const holder = new Map([...scene.nodes, ...scene.frames].map((n) => [n.key, n.frame]));
      const within = (/** @type {string} */ k, /** @type {string} */ f) => {
        for (let p = holder.get(k); p != null; p = holder.get(p)) if (p === f) return true;
        return false;
      };
      const all = [...holder.keys()];
      const box = (/** @type {string} */ k) => /** @type {import('./scene.js').Box} */ (boxes.get(k));
      const contains = (/** @type {string} */ f, /** @type {string} */ k) =>
        box(k).x >= box(f).x &&
        box(k).y >= box(f).y + g.frameHead &&
        box(k).x + box(k).width <= box(f).x + box(f).width &&
        box(k).y + box(k).height <= box(f).y + box(f).height;
      const apart = (/** @type {string} */ a, /** @type {string} */ b) =>
        box(a).x + box(a).width <= box(b).x ||
        box(b).x + box(b).width <= box(a).x ||
        box(a).y + box(a).height <= box(b).y ||
        box(b).y + box(b).height <= box(a).y;
      for (const [i, a] of all.entries()) {
        for (const b of all.slice(i + 1)) {
          const ok = within(a, b) ? contains(b, a) : within(b, a) ? contains(a, b) : apart(a, b);
          assert.ok(ok, `seed ${seed}: ${a} / ${b}`);
        }
      }
    }
  });
}

for (const orientation of /** @type {const} */ (['lr', 'tb'])) {
  test(`test_layoutScene_puts_an_expanded_frame_at_its_group_nodes_rank_among_its_siblings_${orientation}`, () => {
    const g = geometryFor(12, orientation);
    for (let seed = 1; seed <= 100; seed++) {
      const { snapshot, expanded } = randomCase(seed);
      const work = openWork(snapshot.graph);
      const open = buildScene(work, snapshot.hierarchy, { level: 1, mode: 'groups', expanded });
      for (const f of open.frames) {
        const shut = buildScene(work, snapshot.hierarchy, {
          level: 1,
          mode: 'groups',
          expanded: new Set([...expanded].filter((k) => !frameKeys(open, f.key).has(k))),
        });
        // Siblings of `f` in reading order: along the main axis, then across it.
        const sequence = (/** @type {import('./scene.js').Scene} */ scene) => {
          const { boxes } = layoutScene(scene, g, AREA);
          const holder = new Map([...scene.nodes, ...scene.frames].map((n) => [n.key, n.frame]));
          const at = (/** @type {string} */ k) => /** @type {import('./scene.js').Box} */ (boxes.get(k));
          const [m, c] = orientation === 'lr' ? ['x', 'y'] : ['y', 'x'];
          return scene.order
            .filter((k) => holder.get(k) === f.frame && holder.has(k))
            .sort((a, b) => at(a)[m] - at(b)[m] || at(a)[c] - at(b)[c]);
        };
        assert.deepEqual(sequence(shut), sequence(open), `seed ${seed}: ${f.key}`);
      }
    }
  });
}
