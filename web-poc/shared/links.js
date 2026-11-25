// Markdown link targets: where a link written in a document or a description
// leads. A relative path resolves against the folder of the document holding
// it, a `/`-rooted one against the repository root, as jit's core does
// (`LinkValidator::resolve_target`); descriptions have no folder, so theirs
// resolve against the root. This is a PoC-only copy of that computation
// (`@/inv/one-computation`): the rebuild should read resolved targets from the
// core. Unlike the core, which clamps a path that climbs above the root, the
// viewer marks it unresolvable.

/**
 * @typedef {{kind: 'external', href: string} | {kind: 'anchor', frag: string} | {kind: 'item', address: string}
 *   | {kind: 'doc', issueId: string, path: string, frag: string} | {kind: 'file', path: string, frag: string}
 *   | {kind: 'unresolvable', href: string}} LinkTarget
 */

/** A URI scheme, as the core's `reference_scheme` reads it. */
const SCHEME = /^[A-Za-z][A-Za-z0-9+.-]*:/;
/** Schemes that open outside the viewer. */
const EXTERNAL = /^(https?|mailto):/i;

/** The folder of a repository path, with a trailing `/`; empty at the root. @param {string} path */
export const folderOf = (path) => path.slice(0, path.lastIndexOf('/') + 1);

/**
 * `base` + `relative` with `.` and `..` resolved; null when it climbs above the root.
 * @param {string} base  A folder, empty or ending in `/`.
 * @param {string} relative
 */
export function joinPath(base, relative) {
  /** @type {string[]} */
  const out = [];
  for (const segment of (relative.startsWith('/') ? relative : base + relative).split('/')) {
    if (segment === '..') {
      if (!out.length) return null;
      out.pop();
    } else if (segment && segment !== '.') out.push(segment);
  }
  return out.join('/');
}

/**
 * Repository paths of every listed document, to the short ids of the issues listing each.
 * @param {import('./api.js').Snapshot} snapshot
 * @returns {Map<string, string[]>}
 */
export function documentIndex(snapshot) {
  const index = new Map();
  for (const rec of snapshot.records.values()) {
    for (const doc of rec.documents ?? []) index.set(doc.path, [...(index.get(doc.path) ?? []), rec.short_id]);
  }
  return index;
}

/**
 * Where `href` leads from a document in `base`.
 * @param {string} href
 * @param {{base: string, documents: Map<string, string[]>, issueId?: string|null}} from
 *   `base` is the holding document's folder; `issueId`, its issue's short id, preferred among the issues listing a target.
 * @returns {LinkTarget}
 */
export function resolveLink(href, { base, documents, issueId }) {
  const target = href.trim();
  if (target.startsWith('@/')) return { kind: 'item', address: target };
  if (target.startsWith('#')) return { kind: 'anchor', frag: target.slice(1) };
  if (SCHEME.test(target)) return EXTERNAL.test(target) ? { kind: 'external', href: target } : { kind: 'unresolvable', href: target };
  const [written, ...rest] = target.split('#');
  const frag = rest.join('#');
  let decoded = written;
  try {
    decoded = decodeURI(written);
  } catch {
    return { kind: 'unresolvable', href: target };
  }
  const path = joinPath(base, decoded.split('?')[0]);
  if (path === null || path === '') return { kind: 'unresolvable', href: target };
  const owners = documents.get(path) ?? [];
  const owner = owners.find((id) => id === issueId) ?? owners[0];
  return owner ? { kind: 'doc', issueId: owner, path, frag } : { kind: 'file', path, frag };
}

// Item addresses (docs/reference/item-addresses.md; parser
// `parse_kind_segmented_address` in crates/jit/src/domain/item.rs): `@`, an
// optional project name, then `<kind>/<self-id>`, or
// `issue/<short-id>/<kind>/<self-id>` with the bare `@`. Segments are
// non-empty and hold no `:`. The core parses whole strings and never scans
// prose, so the token boundary here is the viewer's: a segment is letters,
// digits, `_`, `+`, `-`, and inner `.`, so trailing punctuation stays outside.
// `@/issue/<short-id>` is not an address to the core; the viewer links it to
// the issue. A PoC-only copy (`@/inv/one-computation`): the rebuild should get
// resolved addresses from the core.
const SEGMENT = '[\\p{L}\\p{N}_+-](?:[\\p{L}\\p{N}_.+-]*[\\p{L}\\p{N}_+-])?';
/** An address candidate in prose: not inside a word, path, or e-mail. */
export const ADDRESS_SOURCE = `(?<![\\p{L}\\p{N}_@./\\\\-])@(?:${SEGMENT})?(?:/${SEGMENT}){2,4}(?![\\p{L}\\p{N}_/-])`;
const WHOLE = new RegExp(`^@(?:${SEGMENT})?(?:/${SEGMENT}){2,4}$`, 'u');

/**
 * Where an address opens: `@/issue/<short>` the issue, any other address its
 * item page; null for text the grammar rejects.
 * @param {string} text
 * @returns {{view: 'issue'|'item', id: string}|null}
 */
export function addressRoute(text) {
  if (!WHOLE.test(text)) return null;
  const [scope, ...rest] = text.split('/');
  if (rest[0] === 'issue') {
    if (scope !== '@' || rest.length === 3) return null;
    return rest.length === 2 ? { view: 'issue', id: rest[1] } : { view: 'item', id: text };
  }
  return rest.length === 2 ? { view: 'item', id: text } : null;
}

/**
 * A label's link: its value when its namespace is a link namespace of a
 * declared item kind and the value is an address (`@/…` or `<short-id>/<self-id>`).
 * @param {string} label
 * @param {Set<string>} linkNamespaces
 * @returns {{namespace: string, value: string, route: {view: 'issue'|'item', id: string}}|null}
 */
export function labelLink(label, linkNamespaces) {
  const colon = label.indexOf(':');
  const namespace = label.slice(0, colon);
  const value = label.slice(colon + 1);
  if (colon < 1 || !linkNamespaces.has(namespace)) return null;
  const route = value.startsWith('@') ? addressRoute(value) : /^[^/:\s]+\/[^/:\s]+$/.test(value) ? { view: /** @type {const} */ ('item'), id: value } : null;
  return route && { namespace, value, route };
}
