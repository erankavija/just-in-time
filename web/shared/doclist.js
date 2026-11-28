// Document lists grouped by issue: roll-up counts per kind, folders folded to
// their one page or to a count, and three orders. Pure; each stack's renderer
// table supplies the kind of a document.

/** @typedef {import('./documents.js').DocumentEntry} DocumentEntry */
/** @typedef {import('./time.js').IssueRecord} IssueRecord */
/** @typedef {'page'|'markdown'|'image'|'data'|'code'|'style'} DocKind */
/** @typedef {'type'|'created'} DocSort */
/**
 * @typedef {object} DocFile
 * @property {string} key  Unique in a list: issue id and path.
 * @property {IssueRecord} rec  The issue the document belongs to.
 * @property {DocumentEntry} doc
 * @property {DocKind} kind
 * @property {string|null} folder  The folder it folds under; null at the top.
 * @property {string} name  Its path inside the folder.
 */
/**
 * @typedef {object} DocEntry  A file, or a folder folded to its one file or page (`lead`) or to a count.
 * @property {string} key
 * @property {IssueRecord} rec
 * @property {string|null} folder
 * @property {DocFile|null} lead
 * @property {DocFile[]} files  Every file of the entry, the lead included.
 * @property {number} rank  Position of its kind in `DOC_KINDS`.
 */

/** Kinds in the owner's priority, with plural and singular labels. */
export const DOC_KINDS = /** @type {const} */ ([
  ['page', 'Pages', 'page'],
  ['markdown', 'Markdown', 'markdown'],
  ['image', 'Images', 'image'],
  ['data', 'Data', 'data'],
  ['code', 'Code', 'code'],
  ['style', 'Styles', 'style'],
]);
export const DOC_SORTS = /** @type {const} */ ([['type', 'File type'], ['created', 'Issue created']]);

/** @param {DocKind} kind */
const rank = (kind) => DOC_KINDS.findIndex(([k]) => k === kind);
const isPage = (/** @type {DocFile} */ f) => (f.kind === 'page' || f.kind === 'markdown') && !f.name.includes('/');
/** Extension, or `file` for none (a dotfile has none). @param {string} path */
const ext = (path) => path.match(/[^/]\.([^./]+)$/)?.[1]?.toLowerCase() ?? 'file';

/**
 * Where a document folds: below the issue's own directory (a segment that
 * starts with its short id), its first folder there; elsewhere its directory.
 * @param {string} shortId @param {string} path
 * @returns {{folder: string|null, name: string}}
 */
export function place(shortId, path) {
  const segments = path.split('/');
  const dir = segments.findIndex((s) => s.startsWith(shortId));
  const inside = dir === -1 ? [] : segments.slice(dir + 1);
  if (inside.length > 1) return { folder: `${inside[0]}/`, name: inside.slice(1).join('/') };
  if (inside.length === 1 || segments.length === 1) return { folder: null, name: segments.at(-1) ?? path };
  return { folder: `${segments.slice(0, -1).join('/')}/`, name: segments.at(-1) ?? path };
}

/**
 * @param {{rec: IssueRecord, docs: DocumentEntry[]}[]} groups
 * @param {(doc: DocumentEntry) => DocKind} kindOf
 * @returns {DocFile[]}
 */
export const toFiles = (groups, kindOf) =>
  groups.flatMap(({ rec, docs }) =>
    docs.map((doc) => ({ key: `${rec.id}/${doc.path}`, rec, doc, kind: kindOf(doc), ...place(rec.short_id, doc.path) })),
  );

/** Counts per kind in `DOC_KINDS` order, kinds without files left out. @param {DocFile[]} files */
export const kindCounts = (files) =>
  DOC_KINDS.map(([kind, label]) => ({ kind, label, count: files.filter((f) => f.kind === kind).length })).filter((k) => k.count > 0);

/**
 * `md 12, json 3`: counts by extension, most first.
 * @param {DocFile[]} files @param {string} [join]
 */
export function rollup(files, join = ', ') {
  const counts = new Map();
  for (const f of files) counts.set(ext(f.doc.path), (counts.get(ext(f.doc.path)) ?? 0) + 1);
  return [...counts]
    .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
    .map(([e, n]) => `${e} ${n}`)
    .join(join);
}

/** `3 styles + 1 image`: the files a page folds, by kind. @param {DocFile[]} files */
export const foldedKinds = (files) =>
  kindCounts(files)
    .map(({ kind, count }) => {
      const [, plural, singular] = DOC_KINDS[rank(kind)];
      return `${count} ${count === 1 ? singular : plural.toLowerCase()}`;
    })
    .join(' + ');

/** `3 svg + 1 py`. @param {DocFile[]} files */
export const folderCounts = (files) => rollup(files, ' + ').replace(/(\S+) (\d+)/g, '$2 $1');

/**
 * The files folded into entries: one per top-level file and one per folder.
 * @param {DocFile[]} files
 * @returns {DocEntry[]}
 */
export function foldEntries(files) {
  /** @type {Map<string, DocFile[]>} */
  const folders = new Map();
  files.forEach((f) => {
    const key = f.folder === null ? f.key : `${f.rec.id}/${f.folder}`;
    folders.set(key, [...(folders.get(key) ?? []), f]);
  });
  return [...folders].map(([key, members]) => {
    const first = members[0];
    const pages = members.filter(isPage);
    const lead = first.folder === null || members.length === 1 ? first : pages.length === 1 ? pages[0] : null;
    const kinds = members.map((f) => rank(f.kind));
    return { key, rec: first.rec, folder: first.folder, lead, files: members, rank: lead ? rank(lead.kind) : Math.min(...kinds) };
  });
}

/** Entries by kind then name. @param {DocEntry[]} entries */
export function sortEntries(entries) {
  const name = (/** @type {DocEntry} */ e) => e.folder ?? e.lead?.name ?? '';
  return [...entries].sort((a, b) => a.rank - b.rank || name(a).localeCompare(name(b)));
}

/**
 * Groups for `sort`: by file type, those holding the highest-priority kind
 * first; by issue created, newest first. Stable otherwise.
 * @template {{rec: IssueRecord, files: DocFile[]}} G
 * @param {G[]} groups @param {DocSort} sort
 */
export function sortGroups(groups, sort) {
  const best = (/** @type {G} */ g) => Math.min(...g.files.map((f) => rank(f.kind)));
  const created = (/** @type {G} */ g) => Date.parse(g.rec.created_at);
  return [...groups].sort(sort === 'created' ? (a, b) => created(b) - created(a) : (a, b) => best(a) - best(b));
}

