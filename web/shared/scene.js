// The open-work scene: what the graph draws (cards, group nodes, and the frames
// of expanded groups, nested one declared level at a time) and where. Pure.

import { layoutDag } from './layout.js';
import { containerLevels, groupAt, groupKey, UNGROUPED_KEY } from './model.js';

/** @typedef {import('./model.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Group} Group */
/** @typedef {import('./model.js').OpenWork} OpenWork */
/** @typedef {import('./model.js').Hierarchy} Hierarchy */
/** @typedef {import('./layout.js').Geometry} Geometry */

/**
 * @typedef {object} SceneNode
 * @property {string} key
 * @property {'card'|'group'} kind
 * @property {GraphNode} [issue]
 * @property {Group} [group]
 * @property {string|null} frame  Key of the innermost frame holding it.
 */
/** @typedef {{key: string, group: Group, frame: string|null}} Frame  An expanded group; `frame` holds it. */
/** @typedef {{from: string, to: string, weight: number}} SceneEdge  `from` is laid out before `to`. */
/**
 * @typedef {{mode: 'cards'|'groups', nodes: SceneNode[], frames: Frame[], order: string[], edges: SceneEdge[], groups: Group[], last: Set<string>}} Scene
 *   `frames` lists each frame before the frames it holds; `order` has every node and frame key in placement
 *   order, so a frame takes its group node's rank among its siblings.
 */

/**
 * In `cards` mode, or without a level, one card per open issue; in `groups`
 * mode, one node per group at `level`. An expanded group is a frame holding its members grouped at the
 * next declared level, those groups expandable in turn; members with no
 * container at that level, or every member at the deepest level, are cards.
 * A group whose only open member is its container is that container's card.
 * An open container above `level` is a card beside the groups, so the edges
 * from the groups it depends on reach it rather than Ungrouped.
 * @param {OpenWork} work
 * @param {Hierarchy} hierarchy
 * @param {{level: number|null, mode: 'cards'|'groups', expanded: Set<string>}} options  `expanded` holds group keys.
 * @returns {Scene}
 */
export function buildScene(work, hierarchy, { level, mode: asked, expanded }) {
  const levels = containerLevels(hierarchy).map((l) => l.level);
  const groups = level === null ? [] : groupAt(work, hierarchy, level);
  const mode = level === null ? 'cards' : asked;
  /** @type {Map<string, string>} */
  const keyOf = new Map();
  /** @type {SceneNode[]} */
  const nodes = [];
  /** @type {Frame[]} */
  const frames = [];
  /** @type {string[]} */
  const order = [];
  const card = (/** @type {GraphNode} */ issue, /** @type {string|null} */ frame) => {
    keyOf.set(issue.id, issue.id);
    order.push(issue.id);
    nodes.push({ key: issue.id, kind: 'card', issue, frame });
  };
  /** @param {Group} group @param {number} at @param {string|null} frame */
  const place = (group, at, frame) => {
    const key = groupKey(group);
    if (group.members.length === 1 && group.members[0].id === group.id) return card(group.members[0], frame);
    order.push(key);
    if (!expanded.has(key)) {
      for (const m of group.members) keyOf.set(m.id, key);
      nodes.push({ key, kind: 'group', group, frame });
      return;
    }
    frames.push({ key, group, frame });
    const next = levels.find((l) => l > at);
    const subs =
      next === undefined
        ? [{ id: null, container: null, members: group.members }]
        : groupAt({ ...work, issues: group.members }, hierarchy, next);
    for (const sub of subs) {
      if (sub.id === null) for (const m of sub.members) card(m, key);
      else place(sub, /** @type {number} */ (next), key);
    }
  };
  if (mode === 'cards') for (const issue of work.issues) card(issue, null);
  else {
    const above = new Set(containerLevels(hierarchy).flatMap((l) => (l.level < /** @type {number} */ (level) ? l.types : [])));
    for (const group of groups) {
      const isAbove = (/** @type {GraphNode} */ m) => group.id === null && m.type !== null && above.has(m.type);
      for (const m of group.members.filter(isAbove)) card(m, null);
      const rest = { ...group, members: group.members.filter((m) => !isAbove(m)) };
      if (rest.members.length) place(rest, /** @type {number} */ (level), null);
    }
  }
  /** @type {Map<string, SceneEdge>} */
  const edges = new Map();
  work.openDeps.forEach((deps, dependent) => {
    for (const dependency of deps) {
      const from = /** @type {string} */ (keyOf.get(dependency));
      const to = /** @type {string} */ (keyOf.get(dependent));
      if (from === to) continue;
      const id = `${from}\u0000${to}`;
      edges.set(id, { from, to, weight: (edges.get(id)?.weight ?? 0) + 1 });
    }
  });
  return { mode, nodes, frames, order, edges: [...edges.values()], groups, last: new Set(mode === 'groups' ? [UNGROUPED_KEY] : []) };
}

/** @typedef {{x: number, y: number, width: number, height: number}} Box */

/**
 * The scene laid out: each frame's contents as their own DAG, the frame a
 * node of its parent's DAG sized to hold them under a header, so a group's
 * members stay together. An edge into a frame counts as an edge to the frame.
 * @param {Scene} scene
 * @param {Geometry} g
 * @param {{width: number, height: number}} available
 */
export function layoutScene(scene, g, available) {
  /** @type {Map<string, string|null>} */
  const parent = new Map([...scene.nodes, ...scene.frames].map((n) => [n.key, n.frame]));
  /** The member of `frame` that holds `key`, or `key` itself; undefined outside `frame`. */
  const lift = (/** @type {string} */ key, /** @type {string|null} */ frame) => {
    /** @type {string|null|undefined} */
    let k = key;
    while (k != null && parent.get(k) !== frame) k = parent.get(k);
    return k ?? undefined;
  };
  /** @type {Map<string, Box>} */
  const boxes = new Map();
  /** Lays out `frame`'s members at the origin; returns its layout. @param {string|null} frame @param {{width: number, height: number}} area */
  const lay = (frame, area) => {
    const keys = scene.order.filter((k) => parent.get(k) === frame);
    const inner = { width: area.width - 2 * g.framePad, height: area.height - 2 * g.framePad - g.frameHead };
    const sizes = new Map(
      scene.frames
        .filter((f) => f.frame === frame)
        .map((f) => {
          const l = lay(f.key, inner);
          return [f.key, { width: l.width + 2 * g.framePad, height: l.height + 2 * g.framePad + g.frameHead }];
        }),
    );
    const edges = scene.edges
      .map((e) => ({ from: lift(e.from, frame), to: lift(e.to, frame) }))
      .filter((e) => e.from !== undefined && e.to !== undefined);
    const layout = layoutDag(keys, /** @type {{from: string, to: string}[]} */ (edges), scene.last, g, area, sizes);
    for (const k of keys) {
      const p = /** @type {{x: number, y: number}} */ (layout.positions.get(k));
      boxes.set(k, { ...p, ...(sizes.get(k) ?? { width: g.width, height: g.height }) });
    }
    return layout;
  };
  const top = lay(null, available);
  // Members were placed relative to their frame's content corner; shift them, outermost frame first.
  for (const f of scene.frames) {
    const at = /** @type {Box} */ (boxes.get(f.key));
    for (const [k, p] of parent) {
      if (p !== f.key) continue;
      const b = /** @type {Box} */ (boxes.get(k));
      boxes.set(k, { ...b, x: b.x + at.x + g.framePad, y: b.y + at.y + g.framePad + g.frameHead });
    }
  }
  return { ...top, positions: /** @type {Map<string, {x: number, y: number}>} */ (new Map(boxes)), boxes };
}
