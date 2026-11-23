// The reads the three views need, loaded once per refresh. The
// change stream is not read: the server's watcher counts its own reads as
// changes, so subscribing would refetch in a loop.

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

/** @param {string} url */
async function getJson(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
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

/** @param {string} origin @returns {Promise<Snapshot>} */
export async function loadSnapshot(origin) {
  const [graph, hierarchy, health, issues] = await Promise.all([
    getJson(`${origin}/api/graph`),
    getJson(`${origin}/api/config/hierarchy`),
    getJson(`${origin}/api/health`),
    getJson(`${origin}/api/issues`),
  ]);
  return toSnapshot(graph, hierarchy, health.project_name, issues, Date.now());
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
