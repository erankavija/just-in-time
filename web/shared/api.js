// The reads the views need, each bounded by what it selects: the open graph
// once per refresh, and per view a subtree, a completion range, one issue and
// its neighbours, or an event page, each with the graph nodes that place it.

/** @typedef {import('./model.js').GraphData} GraphData */
/** @typedef {import('./model.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Hierarchy} Hierarchy */
/** @typedef {import('./time.js').IssueRecord} IssueRecord */
/** @typedef {{count: number, issues: IssueRecord[], nodes: GraphNode[]}} IssueList */
/**
 * What one view loaded, composed for the view models.
 * @typedef {object} Snapshot
 * @property {GraphData} graph  The loaded nodes and the edges between them.
 * @property {Hierarchy} hierarchy
 * @property {string} project
 * @property {number} total  Issues in the repository.
 * @property {IssueRecord[]} issues  The loaded full records.
 * @property {Map<string, GraphNode>} byId
 * @property {Map<string, IssueRecord>} records
 * @property {number} loadedAt
 */
/** @typedef {{graph: GraphData, hierarchy: Hierarchy, project: string, loadedAt: number}} Base */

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
 * @returns {Promise<{count: number, events: import('./feed.js').JitEvent[], next: number|null, nodes: GraphNode[]}>}
 */
export const loadEvents = (origin, limit, before = null) =>
  getJson(`${origin}/api/events?${new URLSearchParams({ limit: String(limit), ...(before === null ? {} : { before: String(before) }) })}`);

/**
 * The reads every view shares: the open graph, the hierarchy, and the project name.
 * @param {string} origin
 * @param {(url: string) => Promise<any>} [get]  The JSON read; tests pass a fake.
 * @returns {Promise<Base>}
 */
export async function loadBase(origin, get = getJson) {
  const [graph, hierarchy, health] = await Promise.all([
    get(`${origin}/api/graph?scope=open`),
    get(`${origin}/api/config/hierarchy`),
    get(`${origin}/api/health`),
  ]);
  return { graph, hierarchy, project: health.project_name, loadedAt: Date.now() };
}

/** One issue's record, by id or unique prefix. @param {string} origin @param {string} id @returns {Promise<IssueRecord>} */
export const loadIssue = (origin, id) => getJson(`${origin}/api/issues/${encodeURIComponent(id)}`);

/** One issue with its ancestors, dependencies, and dependents. @param {string} origin @param {string} id @returns {Promise<GraphData>} */
export const loadAround = (origin, id) => getJson(`${origin}/api/graph?${new URLSearchParams({ scope: 'around', id })}`);

/** The records of an issue's containment subtree, without descriptions. @param {string} origin @param {string} id @returns {Promise<IssueList>} */
export const loadUnder = (origin, id) => getJson(`${origin}/api/issues?${new URLSearchParams({ under: id, brief: 'true' })}`);

/**
 * The records first completed in `[from, to)`, without descriptions.
 * @param {string} origin @param {number} from @param {number} to
 * @returns {Promise<IssueList>}
 */
export const loadClosed = (origin, from, to) =>
  getJson(`${origin}/api/issues?${new URLSearchParams({ closed_after: new Date(from).toISOString(), closed_before: new Date(to).toISOString(), brief: 'true' })}`);

/** First completions per UTC day. @param {string} origin @returns {Promise<{count: number, days: {day: string, count: number}[]}>} */
export const loadCompletions = (origin) => getJson(`${origin}/api/completions`);

/**
 * The whole graph and every visible record, for the item page's linking
 * issues and gate use until the server resolves them.
 * @param {string} origin
 * @returns {Promise<{graph: GraphData, list: IssueList}>}
 */
export const loadWhole = async (origin) => {
  const [graph, list] = await Promise.all([getJson(`${origin}/api/graph`), getJson(`${origin}/api/issues`)]);
  return { graph, list };
};

/**
 * The base composed with what a view loaded: graph parts merge by node id,
 * and records join them.
 * @param {Base & {total?: number}} base
 * @param {{graphs?: GraphData[], lists?: IssueList[], records?: IssueRecord[]}} loaded
 * @returns {Snapshot}
 */
export function toSnapshot(base, { graphs = [], lists = [], records = [] } = {}) {
  const parts = [base.graph, ...graphs, ...lists.map((l) => ({ count: l.nodes.length, nodes: l.nodes, edges: [] }))];
  const byId = new Map(parts.flatMap((g) => g.nodes).map((n) => [n.id, n]));
  const edges = [...new Map(parts.flatMap((g) => g.edges).map((e) => [`${e.from} ${e.to}`, e])).values()];
  const issues = [...new Map([...lists.flatMap((l) => l.issues), ...records].map((r) => [r.id, r])).values()];
  return {
    graph: { count: byId.size, nodes: [...byId.values()], edges, total: base.graph.total },
    hierarchy: base.hierarchy,
    project: base.project,
    total: base.graph.total ?? byId.size,
    issues,
    byId,
    records: new Map(issues.map((r) => [r.id, r])),
    loadedAt: base.loadedAt,
  };
}
