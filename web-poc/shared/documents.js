// Documents of an issue: addresses, read URLs, renderer choice, CSV parsing,
// and fragment resolution. Pure; each stack's renderer table names the
// components.

/**
 * @typedef {object} DocumentEntry  One entry of an issue record's `documents`.
 * @property {string} path  Repository-relative path.
 * @property {'owned'|'external'|string} [origin]
 * @property {string|null} [label]
 * @property {string|null} [doc_type]
 * @property {string|null} [format]
 */
/**
 * @typedef {object} RendererSpec
 * @property {string} name
 * @property {string[]} formats  Declared `format` values it renders.
 * @property {string[]} extensions  File extensions it renders, lower case.
 * @property {boolean} [binary]  Shown from its URL; the text is not fetched.
 * @property {(fragment: string, text: string) => boolean} accepts  Whether the fragment names a part of `text`.
 */

/** @param {string} path */
export const extension = (path) => (path.match(/\.([^./]+)$/)?.[1] ?? '').toLowerCase();

/**
 * The renderer for `doc`: by extension; for a path without one, by declared
 * format; otherwise the `fallback` (text). The declared format is a last
 * resort because stores declare `markdown` for files of other types. Binary
 * content found on load is handled by the caller.
 * @template {RendererSpec} R
 * @param {R[]} registry
 * @param {DocumentEntry} doc
 * @param {string} fallback  Name of the renderer used when nothing matches.
 * @returns {R}
 */
export function pickRenderer(registry, doc, fallback) {
  const ext = extension(doc.path);
  const byName = (/** @type {string} */ name) => registry.find((r) => r.name === name);
  return /** @type {R} */ (
    registry.find((r) => r.extensions.includes(ext)) ??
      registry.find((r) => !ext && doc.format && r.formats.includes(doc.format)) ??
      byName(fallback)
  );
}

/** Content types read as text. @param {string} type */
export const isTextual = (type) => /^text\/|json|xml|javascript|toml|yaml|csv|markdown/.test(type);

/**
 * The body as text when its content type says text or it decodes as UTF-8
 * without NUL bytes; null for binary content. The server types files by
 * extension, so shell scripts, extensionless files, and formats it does not
 * know (`.lean`, `.sage`, `.patch`) arrive as `application/x-sh` or
 * `application/octet-stream`.
 * @param {string} type
 * @param {ArrayBuffer} bytes
 */
export function decodeText(type, bytes) {
  try {
    const text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    return isTextual(type) || !text.includes('\0') ? text : null;
  } catch {
    return isTextual(type) ? new TextDecoder().decode(bytes) : null;
  }
}

/**
 * The document's path in its address: below the issue's document directory
 * for an owned file, the linked path otherwise. The API does not report the
 * directory, so an owned path is cut after the segment that starts with the
 * issue's short id (the store's `docs/<short-id>[-slug]/` layout).
 * @param {string} shortId
 * @param {DocumentEntry} doc
 */
export function addressPath(shortId, doc) {
  if (doc.origin !== 'owned') return doc.path;
  const segments = doc.path.split('/');
  const dir = segments.findIndex((s) => s.startsWith(shortId));
  return dir === -1 ? doc.path : segments.slice(dir + 1).join('/');
}

/** `<short-id>/doc/<path>[#fragment]`. @param {string} shortId @param {DocumentEntry} doc @param {string} [fragment] */
export const docAddress = (shortId, doc, fragment) =>
  `${shortId}/doc/${addressPath(shortId, doc)}${fragment ? `#${fragment}` : ''}`;

/** Issue-scoped raw read; the path is one percent-encoded segment. @param {string} api @param {string} id @param {string} path */
export const rawUrl = (api, id, path) => `${api}/api/issues/${id}/documents/${encodeURIComponent(path)}/raw`;

/** Repository-wide raw read; each path segment is encoded. @param {string} api @param {string} path */
export const repoRawUrl = (api, path) => `${api}/api/raw/${path.split('/').map(encodeURIComponent).join('/')}`;

/**
 * CSV rows without `#` comment lines; quoted fields may hold commas, quotes, and newlines.
 * @param {string} text
 * @returns {string[][]}
 */
export function parseCsv(text) {
  /** @type {string[][]} */
  const rows = [];
  /** @type {string[]} */
  let row = [];
  let field = '';
  let quoted = false;
  let i = 0;
  const endRow = () => {
    row.push(field);
    if (row.some((f) => f !== '')) rows.push(row);
    row = [];
    field = '';
  };
  while (i < text.length) {
    const c = text[i];
    if (!quoted && row.length === 0 && field === '' && c === '#') {
      while (i < text.length && text[i] !== '\n') i++;
    } else if (quoted && c === '"' && text[i + 1] === '"') {
      field += '"';
      i++;
    } else if (c === '"') quoted = !quoted;
    else if (quoted) field += c;
    else if (c === ',') {
      row.push(field);
      field = '';
    } else if (c === '\n') endRow();
    else if (c !== '\r') field += c;
    i++;
  }
  if (field !== '' || row.length) endRow();
  return rows;
}

/** `row-N`: the Nth data row after the header, from 1. @param {string} fragment */
export const rowFragment = (fragment) => Number(fragment.match(/^row-([1-9]\d*)$/)?.[1] ?? 0) || null;

/** `L10` or `L10-L20`: a line range, from 1. @param {string} fragment */
export function lineFragment(fragment) {
  const m = fragment.match(/^L([1-9]\d*)(?:-L([1-9]\d*))?$/);
  if (!m) return null;
  const from = Number(m[1]);
  const to = Number(m[2] ?? m[1]);
  return to >= from ? { from, to } : null;
}

/** A heading's fragment: lower case, punctuation dropped, spaces as hyphens. @param {string} text */
export const slugify = (text) =>
  text
    .toLowerCase()
    .replace(/[^\p{L}\p{N}\s-]/gu, '')
    .trim()
    .replace(/\s+/g, '-');

/**
 * Issues with documents in the subtree of `rootId`, following the resolved
 * `children` of `/api/graph`: the root first, then depth first.
 * @param {import('./api.js').Snapshot} snapshot
 * @param {string} rootId
 */
export function artifactsUnder(snapshot, rootId) {
  /** @type {string[]} */
  const order = [];
  /** @type {Set<string>} */
  const seen = new Set();
  /** @param {string} id */
  const visit = (id) => {
    if (seen.has(id)) return;
    seen.add(id);
    order.push(id);
    (snapshot.byId.get(id)?.children ?? []).forEach(visit);
  };
  visit(rootId);
  return order
    .map((id) => ({ rec: snapshot.records.get(id), docs: snapshot.records.get(id)?.documents ?? [] }))
    .filter((g) => g.rec && g.docs.length > 0)
    .map((g) => ({ rec: /** @type {import('./time.js').IssueRecord} */ (g.rec), docs: g.docs }));
}
