// The Project screen's model: declared item kinds, the issues that link to an
// item, a gate item's definition, and the hierarchy as levels. Everything
// named here comes from the store's configuration.

/**
 * @typedef {object} ItemKind  One entry of `/api/config/item-kinds`.
 * @property {string} name
 * @property {string[]} aliases
 * @property {'project'|'issue'} scope
 * @property {string} source_of_truth
 * @property {string|null} source  Markdown source or TOML registry of a project kind.
 * @property {string[]} link_namespaces
 */
/**
 * @typedef {object} Item  One addressable item, as `jit item list --json` lists it.
 * @property {string} kind
 * @property {string} qualified_id
 * @property {string} self_id
 * @property {string} scope  An issue short id, or `@` for the project.
 * @property {string} text
 * @property {string[]} [links]
 */
/**
 * @typedef {object} GateDefinition  One entry of `/api/gates`.
 * @property {string} key
 * @property {string} title
 * @property {string} [description]
 * @property {string} stage
 * @property {string} mode
 * @property {{type: string, command?: string, timeout_seconds?: number}|null} [checker]
 */

/** Item results shown at most; a longer list asks for a narrower search. */
export const RESULT_CAP = 200;

/** Project kinds first, then issue kinds, each in name order. @param {ItemKind[]} kinds */
export const orderKinds = (kinds) =>
  [...kinds].sort((a, b) => Number(a.scope !== 'project') - Number(b.scope !== 'project') || a.name.localeCompare(b.name));

/** The tab shown without a `kind` parameter: the first project kind, else the first kind. @param {ItemKind[]} kinds */
export const defaultKind = (kinds) => orderKinds(kinds)[0]?.name ?? null;

/** Whether a kind's items are listed in full; issue kinds are reached by search. @param {ItemKind|undefined} kind */
export const listsAll = (kind) => kind?.scope === 'project';

/**
 * The item an engine address names, with an alias resolved to its kind; null
 * for anything else, the engine's two-segment sugar included.
 * @param {ItemKind[]} kinds
 * @param {string} address
 * @returns {{kind: string, scope: string, selfId: string}|null}
 */
export function parseAddress(kinds, address) {
  const issue = address.match(/^@\/issue\/([^/]+)\/([^/]+)\/(.+)$/);
  const project = address.match(/^@[^/]*\/([^/]+)\/(.+)$/);
  const [scope, name, selfId] = issue ? issue.slice(1) : project ? ['@', ...project.slice(1)] : [];
  const kind = kinds.find((k) => k.name === name || k.aliases.includes(name ?? ''));
  return kind && scope && selfId ? { kind: kind.name, scope, selfId } : null;
}

/** Same scope; issue short ids match on a prefix either way. @param {string} a @param {string} b */
const sameScope = (a, b) => a === b || (a !== '@' && b !== '@' && (a.startsWith(b) || b.startsWith(a)));

/**
 * Issues carrying a label `<ns>:<address>` where `<ns>` is one of the item's
 * kind's link namespaces and the address names the item, in short-id order,
 * each with the namespaces it links through.
 * @param {import('./api.js').Snapshot} snapshot
 * @param {ItemKind[]} kinds
 * @param {Item} item
 */
export function linkingIssues(snapshot, kinds, item) {
  const namespaces = new Set(kinds.find((k) => k.name === item.kind)?.link_namespaces ?? []);
  const via = (/** @type {string} */ label) => {
    const at = label.indexOf(':');
    const ns = label.slice(0, at);
    const target = at > 0 && namespaces.has(ns) ? parseAddress(kinds, label.slice(at + 1)) : null;
    return target && target.kind === item.kind && target.selfId === item.self_id && sameScope(target.scope, item.scope) ? [ns] : [];
  };
  return snapshot.graph.nodes
    .map((node) => ({ node, via: [...new Set(node.labels.flatMap(via))] }))
    .filter((link) => link.via.length > 0)
    .sort((a, b) => a.node.short_id.localeCompare(b.node.short_id));
}

/** Last path segment. @param {string|null} path */
const basename = (path) => (path ?? '').split('/').pop() ?? '';

/**
 * The gate an item declares: the item's kind reads the gate registry
 * (`gates.toml`, where `@/charter/D-2` declares gates) and the self-id is a gate key.
 * @param {GateDefinition[]} gates
 * @param {ItemKind[]} kinds
 * @param {Item} item
 */
export function gateFor(gates, kinds, item) {
  const kind = kinds.find((k) => k.name === item.kind);
  return kind?.scope === 'project' && basename(kind.source) === 'gates.toml'
    ? (gates.find((g) => g.key === item.self_id) ?? null)
    : null;
}

/** Issues whose required gates include `key`. @param {import('./api.js').Snapshot} snapshot @param {string} key */
export const requiredBy = (snapshot, key) => snapshot.issues.filter((r) => (r.gates_required ?? []).includes(key));

/**
 * Declared type levels, outermost first, with each level's types in name order.
 * @param {import('./model.js').Hierarchy} hierarchy
 */
export function hierarchyLevels(hierarchy) {
  /** @type {Map<number, string[]>} */
  const levels = new Map();
  Object.entries(hierarchy.types).forEach(([type, level]) => {
    levels.set(level, [...(levels.get(level) ?? []), type].sort());
  });
  return [...levels.entries()]
    .sort(([a], [b]) => a - b)
    .map(([level, types]) => ({ level, types, strategic: types.filter((t) => hierarchy.strategic_types.includes(t)) }));
}

/**
 * A list cut to `RESULT_CAP` entries, with its full length.
 * @template T
 * @param {T[]} items
 */
export const capItems = (items) => ({ shown: items.slice(0, RESULT_CAP), total: items.length });
