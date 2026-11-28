// The reads the views need: the snapshot, loaded once per refresh, and
// per-issue and configuration reads on demand. The change stream is not read:
// the server's watcher counts its own reads as changes, so subscribing would
// refetch in a loop.

import { firstAdded } from './doclist.js';

/** @typedef {import('./model.js').GraphData} GraphData */
/** @typedef {import('./model.js').Hierarchy} Hierarchy */
/** @typedef {import('./time.js').IssueRecord} IssueRecord */
/**
 * @typedef {object} Snapshot
 * @property {GraphData} graph
 * @property {Hierarchy} hierarchy
 * @property {string} project
 * @property {IssueRecord[]} issues  Full records; the only read that carries timestamps.
 * @property {Map<string, import('./model.js').GraphNode>} byId
 * @property {Map<string, IssueRecord>} records
 * @property {number} loadedAt
 */

/** A failed API read: its status, and the server's `{error: {code, message}}` when the body carries one. */
export class ApiError extends Error {
  /** @param {number} status @param {string|null} code @param {string} message */
  constructor(status, code, message) {
    super(message);
    this.status = status;
    this.code = code;
  }
}

/** The error a failed response describes. @param {Response} response */
export async function failure(response) {
  const body = await response.json().catch(() => null);
  return new ApiError(response.status, body?.error?.code ?? null, body?.error?.message ?? `HTTP ${response.status}`);
}

/** A failure as one line of text. @param {unknown} e */
export const errorText = (e) => (e instanceof Error ? e.message : String(e));

/** @param {string} url */
async function getJson(url) {
  const response = await fetch(url);
  if (!response.ok) throw await failure(response);
  return response.json();
}

/**
 * Gate runs of one issue, read when the detail pane first needs them.
 * @param {string} origin
 * @param {string} issueId
 * @returns {Promise<import('./gates.js').GateRun[]>}
 */
export const loadGateRuns = (origin, issueId) =>
  getJson(`${origin}/api/issues/${encodeURIComponent(issueId)}/gate-runs`);

/**
 * When a document was first committed, from its git history; null when it has none.
 * @param {string} origin @param {string} issueId @param {string} path
 */
export const loadAddedAt = (origin, issueId, path) =>
  getJson(`${origin}/api/issues/${encodeURIComponent(issueId)}/documents/${encodeURIComponent(path)}/history`).then(firstAdded);

/**
 * The Project screen's configuration reads: item kinds, gates, and namespaces.
 * @param {string} origin
 * @returns {Promise<{kinds: import('./project.js').ItemKind[], gates: import('./project.js').GateDefinition[],
 *   namespaces: Record<string, {description: string, unique: boolean}>}>}
 */
export async function loadProject(origin) {
  const [kinds, gates, namespaces] = await Promise.all([
    getJson(`${origin}/api/config/item-kinds`),
    getJson(`${origin}/api/gates`),
    getJson(`${origin}/api/config/namespaces`),
  ]);
  return { kinds: kinds.item_kinds, gates, namespaces: namespaces.namespaces };
}

/**
 * Every item of `kind` (every kind when empty), or with `q` the items matching it.
 * @param {string} origin @param {string} kind @param {string} [q]
 * @returns {Promise<{count: number, items: import('./project.js').Item[]}>}
 */
export function loadItems(origin, kind, q) {
  const query = new URLSearchParams(Object.entries({ q, kind }).filter((e) => Boolean(e[1])).map(([k, v]) => [k, String(v)]));
  return getJson(`${origin}/api/items${q ? '/search' : ''}?${query}`);
}

/**
 * The item an engine address resolves to.
 * @param {string} origin @param {string} address
 * @returns {Promise<{item: import('./project.js').Item, issue_full_id: string|null, issue_title: string|null}>}
 */
export const showItem = (origin, address) => getJson(`${origin}/api/items/show?${new URLSearchParams({ id: address })}`);

/**
 * A page of the event log, newest first: `limit` events before `before`
 * (a `next` from an earlier page), or from the log's end.
 * @param {string} origin @param {number} limit @param {number|null} [before]
 * @returns {Promise<{count: number, events: import('./feed.js').JitEvent[], next: number|null}>}
 */
export const loadEvents = (origin, limit, before = null) =>
  getJson(`${origin}/api/events?${new URLSearchParams({ limit: String(limit), ...(before === null ? {} : { before: String(before) }) })}`);

/**
 * The snapshot reads. `/api/issues` leaves archived issues out by default, so
 * their records are read separately; the graph already holds their nodes.
 * @param {string} origin
 * @param {(url: string) => Promise<any>} [get]  The JSON read; tests pass a fake.
 * @returns {Promise<Snapshot>}
 */
export async function loadSnapshot(origin, get = getJson) {
  const [graph, hierarchy, health, issues, archived] = await Promise.all([
    get(`${origin}/api/graph`),
    get(`${origin}/api/config/hierarchy`),
    get(`${origin}/api/health`),
    get(`${origin}/api/issues`),
    get(`${origin}/api/issues?state=archived`),
  ]);
  return toSnapshot(graph, hierarchy, health.project_name, [...issues, ...archived], Date.now());
}

/**
 * @param {GraphData} graph
 * @param {Hierarchy} hierarchy
 * @param {string} project
 * @param {IssueRecord[]} issues
 * @param {number} loadedAt
 * @returns {Snapshot}
 */
export function toSnapshot(graph, hierarchy, project, issues, loadedAt) {
  return {
    graph,
    hierarchy,
    project,
    issues,
    byId: new Map(graph.nodes.map((n) => [n.id, n])),
    records: new Map(issues.map((r) => [r.id, r])),
    loadedAt,
  };
}
