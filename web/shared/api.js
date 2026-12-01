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
 * @property {Map<string, string>} named  The full id the server resolved each id a read named to.
 * @property {number} loadedAt
 */
/** @typedef {{graph: GraphData, hierarchy: Hierarchy, project: string, loadedAt: number}} Base */

/** The API's origin: the page's own, which serves the UI. */
export const ORIGIN = '';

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
export const loadGateRuns = (origin, issueId) => getJson(`${origin}/api/issues/${encodeURIComponent(issueId)}/gate-runs`);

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
  const query = new URLSearchParams(
    Object.entries({ q, kind })
      .filter((e) => Boolean(e[1]))
      .map(([k, v]) => [k, String(v)]),
  );
  return getJson(`${origin}/api/items${q ? '/search' : ''}?${query}`);
}

/**
 * The items issue `id` declares, read from its record alone.
 * @param {string} origin @param {string} id
 * @returns {Promise<{count: number, items: import('./project.js').Item[]}>}
 */
export const loadIssueItems = (origin, id) => getJson(`${origin}/api/items?${new URLSearchParams({ issue: id })}`);

/**
 * The item an engine address resolves to, with the issues linking it and,
 * for an item of the gate registry, its gate and how many issues require it.
 * @param {string} origin @param {string} address
 * @returns {Promise<{item: import('./project.js').Item, issue_full_id: string|null, issue_short_id: string|null, issue_title: string|null,
 *   linked_from: {node: GraphNode, via: string[]}[], gate: import('./project.js').GateDefinition|null, required_by: number|null}>}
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

/** Every issue's graph node, open or closed: what the header search looks through. @param {string} origin @returns {Promise<GraphData>} */
export const loadAllNodes = (origin) => getJson(`${origin}/api/graph`);

/**
 * Ids of the issues whose title, description, or id holds `q`, as the
 * server's search finds them. Its document matches come first and share the
 * limit, so a query common in documents can crowd issues out.
 * @param {string} origin @param {string} q @returns {Promise<Set<string>>}
 */
export async function searchIssueIds(origin, q) {
  /** @type {{results: {issue_id: string|null}[]}} */
  const found = await getJson(`${origin}/api/search?${new URLSearchParams({ q, limit: '1000' })}`);
  return new Set(found.results.flatMap((r) => (r.issue_id ? [r.issue_id] : [])));
}

/** One issue's record, by id or unique prefix. @param {string} origin @param {string} id @returns {Promise<IssueRecord>} */
export const loadIssue = (origin, id) => getJson(`${origin}/api/issues/${encodeURIComponent(id)}`);

/** One issue with its ancestors, dependencies, and dependents. @param {string} origin @param {string} id @returns {Promise<GraphData>} */
export const loadAround = (origin, id) => getJson(`${origin}/api/graph?${new URLSearchParams({ scope: 'around', id })}`);

/** The records of an issue's containment subtree. @param {string} origin @param {string} id @returns {Promise<IssueList>} */
export const loadUnder = (origin, id) => getJson(`${origin}/api/issues?${new URLSearchParams({ under: id })}`);

/**
 * The records first completed in `[from, to)`, brief: what places each in time.
 * @param {string} origin @param {number} from @param {number} to
 * @returns {Promise<IssueList>}
 */
export const loadClosed = (origin, from, to) =>
  getJson(
    `${origin}/api/issues?${new URLSearchParams({ closed_after: new Date(from).toISOString(), closed_before: new Date(to).toISOString(), brief: 'true' })}`,
  );

/** First completions per UTC day. @param {string} origin @returns {Promise<{count: number, days: {day: string, count: number}[]}>} */
export const loadCompletions = (origin) => getJson(`${origin}/api/completions`);

/**
 * @typedef {{kind: 'issue', id: string} | {kind: 'item', address: string}
 *   | {kind: 'document', issue: string, path: string, fragment: string} | {kind: 'file', path: string, fragment: string}
 *   | {kind: 'external', href: string} | {kind: 'anchor', fragment: string} | {kind: 'dangling', address: string}} Destination  `dangling`: an address naming no existing item.
 * @typedef {{links: Record<string, Destination|null>, addresses: Record<string, {address: string, destination: Destination}|null>,
 *   labels: Record<string, Destination|null>}} Resolution
 */

/**
 * Where references written in an issue's description, or in a document (a
 * repository path), lead: link destinations, prose `@`-tokens, and labels.
 * @param {string} origin
 * @param {{issue?: string|null, document?: string|null, links?: string[], addresses?: string[], labels?: string[]}} asked
 * @returns {Promise<Resolution>}
 */
export function loadResolution(origin, { issue, document, links = [], addresses = [], labels = [] }) {
  const query = new URLSearchParams();
  if (issue) query.set('issue', issue);
  if (document) query.set('document', document);
  for (const [key, values] of /** @type {const} */ ([
    ['link', links],
    ['address', addresses],
    ['label', labels],
  ])) {
    for (const value of values) query.append(key, value);
  }
  return getJson(`${origin}/api/resolve?${query}`);
}

/**
 * The base composed with what a view loaded: graph parts merge by node id,
 * field by field, and records join them.
 * @param {Base & {total?: number}} base
 * @param {{graphs?: GraphData[], lists?: IssueList[], records?: IssueRecord[], named?: [string, string][]}} loaded
 *   `named` pairs an id a read named with the full id of the record the server returned for it.
 * @returns {Snapshot}
 */
export function toSnapshot(base, { graphs = [], lists = [], records = [], named = [] } = {}) {
  const parts = [base.graph, ...graphs, ...lists.map((l) => ({ count: l.nodes.length, nodes: l.nodes, edges: [] }))];
  // Field by field, later parts winning: a brief list's slim node keeps what a fuller read said.
  /** @type {Map<string, GraphNode>} */
  const byId = new Map();
  for (const n of parts.flatMap((g) => g.nodes)) byId.set(n.id, { ...byId.get(n.id), ...n });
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
    named: new Map(named),
    loadedAt: base.loadedAt,
  };
}
