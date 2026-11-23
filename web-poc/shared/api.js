// The three reads the open-work graph needs, loaded once per refresh. The
// change stream is not read: the server's watcher counts its own reads as
// changes, so subscribing would refetch in a loop.

/** @typedef {import('./model.js').GraphData} GraphData */
/** @typedef {import('./model.js').Hierarchy} Hierarchy */
/** @typedef {{graph: GraphData, hierarchy: Hierarchy, project: string}} Snapshot */

/** @param {string} url */
async function getJson(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
  return response.json();
}

/** @param {string} origin @returns {Promise<Snapshot>} */
export async function loadSnapshot(origin) {
  const [graph, hierarchy, health] = await Promise.all([
    getJson(`${origin}/api/graph`),
    getJson(`${origin}/api/config/hierarchy`),
    getJson(`${origin}/api/health`),
  ]);
  return { graph, hierarchy, project: health.project_name };
}
