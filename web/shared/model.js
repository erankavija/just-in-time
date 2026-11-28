// Open-work model: pure functions of graph nodes and the declared hierarchy.

/**
 * @typedef {object} GraphNode
 * @property {string} id
 * @property {string} short_id
 * @property {string} label
 * @property {string} state
 * @property {string} priority
 * @property {string|null} assignee
 * @property {string[]} labels
 * @property {boolean} blocked
 * @property {string|null} type
 * @property {string|null} parent
 * @property {string[]} children
 * @property {number} [closed_dependencies]  Dependencies that are not open work, counted by the server; a
 *   graph read carries it, including for the dependencies its scope leaves out.
 */
/** @typedef {{from: string, to: string}} GraphEdge  `from` depends on `to`. */
/** @typedef {{count: number, nodes: GraphNode[], edges: GraphEdge[], total?: number}} GraphData  `total` counts the repository's issues. */
/** @typedef {{types: Record<string, number>, strategic_types: string[], icons: Record<string, string>}} Hierarchy */
/** @typedef {{level: number, types: string[]}} Level */

/**
 * @typedef {object} OpenWork
 * @property {GraphNode[]} issues  Open issues, dependencies before dependents.
 * @property {Map<string, GraphNode>} byId  Every node, closed ones included.
 * @property {Map<string, string[]>} openDeps  Open dependencies of each open issue.
 * @property {Map<string, number>} closedDeps  Count of closed dependencies folded into each card.
 */

/**
 * @typedef {object} Group
 * @property {string|null} id  Container issue id; null for Ungrouped.
 * @property {GraphNode|null} container
 * @property {GraphNode[]} members
 */

/** The product's non-terminal states; terminal states are done, rejected, and archived. */
export const OPEN_STATES = new Set(['backlog', 'ready', 'in_progress', 'gated']);

/** Whether `state` is open work. @param {string} state */
export const isOpenState = (state) => OPEN_STATES.has(state);

export const UNGROUPED_KEY = 'group:ungrouped';

/** @param {GraphNode} node */
const isOpen = (node) => isOpenState(node.state);

/**
 * Declared levels that can hold a lower level, most strategic first. The
 * deepest declared level holds nothing, so it is not a container level.
 * @param {Hierarchy} hierarchy
 * @returns {Level[]}
 */
export function containerLevels(hierarchy) {
  return hierarchyLevels(hierarchy)
    .slice(0, -1)
    .map(({ level, types }) => ({ level, types }));
}

/**
 * Declared type levels, outermost first, with each level's types in name order
 * and its strategic ones.
 * @param {Hierarchy} hierarchy
 * @returns {(Level & {strategic: string[]})[]}
 */
export function hierarchyLevels(hierarchy) {
  /** @type {Map<number, string[]>} */
  const levels = new Map();
  for (const [type, level] of Object.entries(hierarchy.types)) levels.set(level, [...(levels.get(level) ?? []), type].sort());
  return [...levels.entries()]
    .sort(([a], [b]) => a - b)
    .map(([level, types]) => ({ level, types, strategic: types.filter((t) => hierarchy.strategic_types.includes(t)) }));
}

/**
 * `node` and its ancestors along the core's resolved `parent` chain, nearest
 * first; a cycle ends the walk.
 * @param {GraphNode|undefined} node
 * @param {Map<string, GraphNode>} byId
 * @returns {Generator<GraphNode>}
 */
export function* ancestry(node, byId) {
  const seen = new Set();
  for (let n = node; n && !seen.has(n.id); n = n.parent ? byId.get(n.parent) : undefined) {
    seen.add(n.id);
    yield n;
  }
}

/**
 * Share of `issues` that have a container at each container level.
 * @param {GraphNode[]} issues
 * @param {Map<string, GraphNode>} byId
 * @param {Hierarchy} hierarchy
 * @returns {{level: number, covered: number, total: number}[]}  Most strategic level first.
 */
export function coverage(issues, byId, hierarchy) {
  return containerLevels(hierarchy).map(({ level }) => ({
    level,
    covered: issues.filter((n) => containerAt(n, level, byId, hierarchy.types)).length,
    total: issues.length,
  }));
}

/**
 * The lowest container level at which more than half of `issues` have a
 * container; failing that, the best-covered level, ties toward the lower level.
 * Null when the repository declares fewer than two levels.
 * @param {ReturnType<typeof coverage>} covered
 */
export function defaultLevel(covered) {
  const lowestFirst = [...covered].reverse();
  const majority = lowestFirst.find((c) => 2 * c.covered > c.total);
  const best = lowestFirst.reduce(
    (/** @type {typeof lowestFirst[number] | null} */ top, c) => (top && top.covered >= c.covered ? top : c),
    null,
  );
  return (majority ?? best)?.level ?? null;
}

/**
 * The requested level when it is a declared container level, else `fallback`.
 * @param {Level[]} levels
 * @param {number|null} requested
 * @param {number|null} fallback
 */
export const chooseLevel = (levels, requested, fallback) => (levels.some((l) => l.level === requested) ? requested : fallback);

/**
 * Open issues in dependency order (ties by short id), with the server's count of each one's closed dependencies.
 * @param {GraphData} graph
 * @returns {OpenWork}
 */
export function openWork(graph) {
  const byId = new Map(graph.nodes.map((n) => [n.id, n]));
  const open = graph.nodes.filter(isOpen);
  const openIds = new Set(open.map((n) => n.id));
  const depsOf = groupBy(
    graph.edges.filter((e) => openIds.has(e.from) && byId.has(e.to)),
    (e) => e.from,
  );
  const ordered = topologicalOrder(open, (n) => (depsOf.get(n.id) ?? []).map((e) => e.to).filter((id) => openIds.has(id)));
  const issues = ordered;
  const kept = new Set(issues.map((n) => n.id));
  const deps = (/** @type {string} */ id) => (depsOf.get(id) ?? []).map((e) => e.to);
  return {
    issues,
    byId,
    openDeps: new Map(issues.map((n) => [n.id, deps(n.id).filter((d) => kept.has(d))])),
    closedDeps: new Map(issues.map((n) => [n.id, n.closed_dependencies ?? 0])),
  };
}

/**
 * The container of `node` at `level`, following the core's resolved `parent`
 * chain. A node at `level` is its own container.
 * @param {GraphNode} node
 * @param {number} level
 * @param {Map<string, GraphNode>} byId
 * @param {Record<string, number>} types
 * @returns {GraphNode|null}
 */
export function containerAt(node, level, byId, types) {
  for (const current of ancestry(node, byId)) {
    const own = current.type === null ? undefined : types[current.type];
    if (own === level) return current;
    if (own !== undefined && own < level) return null;
  }
  return null;
}

/**
 * Groups at `level`, largest first, with Ungrouped last.
 * @param {OpenWork} work
 * @param {Hierarchy} hierarchy
 * @param {number} level
 * @returns {Group[]}
 */
export function groupAt(work, hierarchy, level) {
  const byContainer = groupBy(work.issues, (n) => containerAt(n, level, work.byId, hierarchy.types)?.id ?? null);
  const groups = [...byContainer].map(([id, members]) => ({
    id,
    container: id === null ? null : (work.byId.get(id) ?? null),
    members,
  }));
  const rank = (/** @type {Group} */ g) => (g.id === null ? 1 : 0);
  return groups.sort(
    (a, b) =>
      rank(a) - rank(b) || b.members.length - a.members.length || (a.container?.short_id ?? '').localeCompare(b.container?.short_id ?? ''),
  );
}

/** @param {Group} group */
export const groupKey = (group) => (group.id === null ? UNGROUPED_KEY : `group:${group.id}`);

/**
 * Kahn's algorithm; ties and any cycle remainder fall back to short-id order.
 * @param {GraphNode[]} nodes
 * @param {(n: GraphNode) => string[]} depsOf
 * @returns {GraphNode[]}
 */
function topologicalOrder(nodes, depsOf) {
  const bySid = [...nodes].sort((a, b) => a.short_id.localeCompare(b.short_id));
  const pending = new Map(bySid.map((n) => [n.id, new Set(depsOf(n))]));
  /** @type {GraphNode[]} */
  const out = [];
  while (pending.size) {
    const ready = bySid.filter((n) => pending.get(n.id)?.size === 0);
    const batch = ready.length ? ready : bySid.filter((n) => pending.has(n.id)).slice(0, 1);
    batch.forEach((n) => {
      pending.delete(n.id);
      out.push(n);
    });
    pending.forEach((deps) => {
      batch.forEach((n) => {
        deps.delete(n.id);
      });
    });
  }
  return out;
}

/**
 * `items` by `key`, each group in input order; linear in `items`.
 * @template T, K
 * @param {T[]} items
 * @param {(item: T) => K} key
 * @returns {Map<K, T[]>}
 */
export function groupBy(items, key) {
  /** @type {Map<K, T[]>} */
  const map = new Map();
  for (const item of items) {
    const k = key(item);
    const group = map.get(k);
    if (group) group.push(item);
    else map.set(k, [item]);
  }
  return map;
}
