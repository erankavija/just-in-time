// Open-work model: a pure function of `/api/graph` and `/api/config/hierarchy`.
// Both stacks import it unchanged, so their views differ only in rendering.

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
 */
/** @typedef {{from: string, to: string}} GraphEdge  `from` depends on `to`. */
/** @typedef {{count: number, nodes: GraphNode[], edges: GraphEdge[]}} GraphData */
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

/**
 * @typedef {object} SceneNode
 * @property {string} key
 * @property {'card'|'group'} kind
 * @property {GraphNode} [issue]
 * @property {Group} [group]
 */
/** @typedef {{from: string, to: string, weight: number}} SceneEdge  `from` is laid out before `to`. */
/** @typedef {{mode: 'cards'|'groups', nodes: SceneNode[], edges: SceneEdge[], groups: Group[], last: Set<string>}} Scene */

/** The product's non-terminal states; terminal states are done, rejected, and archived. */
export const OPEN_STATES = new Set(['backlog', 'ready', 'in_progress', 'gated']);

export const UNGROUPED_KEY = 'group:ungrouped';

/** @param {GraphNode} node */
export const isOpen = (node) => OPEN_STATES.has(node.state);

/**
 * Declared levels that can hold a lower level, most strategic first. The
 * deepest declared level holds nothing, so it is not a container level.
 * @param {Hierarchy} hierarchy
 * @returns {Level[]}
 */
export function containerLevels(hierarchy) {
  const levels = [...new Set(Object.values(hierarchy.types))].sort((a, b) => a - b);
  return levels.slice(0, -1).map((level) => ({
    level,
    types: Object.entries(hierarchy.types)
      .filter(([, l]) => l === level)
      .map(([name]) => name)
      .sort(),
  }));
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
export const chooseLevel = (levels, requested, fallback) =>
  levels.some((l) => l.level === requested) ? requested : fallback;

/**
 * Open issues in dependency order (ties by short id), with closed dependencies folded into counts.
 * @param {GraphData} graph
 * @param {number} [limit]  Keep only the first `limit` open issues of that order.
 * @returns {OpenWork}
 */
export function openWork(graph, limit) {
  const byId = new Map(graph.nodes.map((n) => [n.id, n]));
  const open = graph.nodes.filter(isOpen);
  const openIds = new Set(open.map((n) => n.id));
  const depsOf = groupBy(
    graph.edges.filter((e) => openIds.has(e.from) && byId.has(e.to)),
    (e) => e.from,
  );
  const ordered = topologicalOrder(
    open,
    (n) => (depsOf.get(n.id) ?? []).map((e) => e.to).filter((id) => openIds.has(id)),
  );
  const issues = limit === undefined ? ordered : ordered.slice(0, limit);
  const kept = new Set(issues.map((n) => n.id));
  const deps = (/** @type {string} */ id) => (depsOf.get(id) ?? []).map((e) => e.to);
  return {
    issues,
    byId,
    openDeps: new Map(issues.map((n) => [n.id, deps(n.id).filter((d) => kept.has(d))])),
    closedDeps: new Map(
      issues.map((n) => [n.id, deps(n.id).filter((d) => !openIds.has(d)).length]),
    ),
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
  /** @type {Set<string>} */
  const seen = new Set();
  /** @type {GraphNode|undefined} */
  let current = node;
  while (current && !seen.has(current.id)) {
    seen.add(current.id);
    const own = current.type === null ? undefined : types[current.type];
    if (own === level) return current;
    if (own !== undefined && own < level) return null;
    current = current.parent ? byId.get(current.parent) : undefined;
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
  const byContainer = groupBy(
    work.issues,
    (n) => containerAt(n, level, work.byId, hierarchy.types)?.id ?? null,
  );
  const groups = [...byContainer].map(([id, members]) => ({
    id,
    container: id === null ? null : (work.byId.get(id) ?? null),
    members,
  }));
  const rank = (/** @type {Group} */ g) => (g.id === null ? 1 : 0);
  return groups.sort(
    (a, b) =>
      rank(a) - rank(b) ||
      b.members.length - a.members.length ||
      (a.container?.short_id ?? '').localeCompare(b.container?.short_id ?? ''),
  );
}

/** @param {Group} group */
export const groupKey = (group) => (group.id === null ? UNGROUPED_KEY : `group:${group.id}`);

/**
 * Cards up to `threshold` open issues; above it, one node per group except the
 * expanded groups, whose members appear as cards.
 * @param {OpenWork} work
 * @param {Hierarchy} hierarchy
 * @param {{level: number|null, threshold: number, expanded: Set<string>}} options
 *   `expanded` holds group keys.
 * @returns {Scene}
 */
export function buildScene(work, hierarchy, { level, threshold, expanded }) {
  const groups = level === null ? [] : groupAt(work, hierarchy, level);
  const mode = work.issues.length <= threshold || level === null ? 'cards' : 'groups';
  /** @type {Map<string, string>} */
  const keyOf = new Map();
  /** @type {SceneNode[]} */
  const nodes = [];
  if (mode === 'cards') {
    work.issues.forEach((issue) => {
      keyOf.set(issue.id, issue.id);
      nodes.push({ key: issue.id, kind: 'card', issue });
    });
  } else {
    groups.forEach((group) => {
      const key = groupKey(group);
      if (expanded.has(key)) {
        group.members.forEach((issue) => {
          keyOf.set(issue.id, issue.id);
          nodes.push({ key: issue.id, kind: 'card', issue });
        });
      } else {
        group.members.forEach((issue) => {
          keyOf.set(issue.id, key);
        });
        nodes.push({ key, kind: 'group', group });
      }
    });
  }
  /** @type {Map<string, SceneEdge>} */
  const edges = new Map();
  work.openDeps.forEach((deps, dependent) => {
    deps.forEach((dependency) => {
      const from = /** @type {string} */ (keyOf.get(dependency));
      const to = /** @type {string} */ (keyOf.get(dependent));
      if (from === to) return;
      const id = `${from}\u0000${to}`;
      const edge = edges.get(id);
      edges.set(id, { from, to, weight: (edge?.weight ?? 0) + 1 });
    });
  });
  return {
    mode,
    nodes,
    edges: [...edges.values()],
    groups,
    last: new Set(mode === 'groups' ? [UNGROUPED_KEY] : []),
  };
}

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
 * @template T, K
 * @param {T[]} items
 * @param {(item: T) => K} key
 * @returns {Map<K, T[]>}
 */
function groupBy(items, key) {
  return items.reduce((map, item) => {
    const k = key(item);
    map.set(k, [...(map.get(k) ?? []), item]);
    return map;
  }, /** @type {Map<K, T[]>} */ (new Map()));
}
