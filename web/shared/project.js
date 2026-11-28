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
