// Renders the shared markdown blocks; Preact escapes every text node.
// Headings carry their slug as `id`, the target of a `#<heading-slug>` fragment.
// Math is typeset by KaTeX, an on-demand renderer: its module, style sheet, and
// fonts load the first time a page shows math, and the TeX source shows until then.

import { createContext, h } from 'preact';
import { useContext, useEffect, useState } from 'preact/hooks';
import htm from 'htm';
import { slugify } from '../shared/documents.js';
import { resolveLink } from '../shared/links.js';
import { hasMath, parseMarkdown } from '../shared/markdown.js';

const html = htm.bind(h);

/** @typedef {import('../shared/markdown.js').Span} Span */
/** @typedef {import('../shared/markdown.js').Block} Block */

/** @type {{renderToString: (tex: string, options: object) => string}|null} */
let katex = null;
/** @type {Promise<void>|null} */
let loading = null;

/** Loads KaTeX once: the module through the import map, its style sheet beside it. */
function loadKatex() {
  loading ??= import('katex').then((m) => {
    const css = Object.assign(document.createElement('link'), { rel: 'stylesheet', href: import.meta.resolve('katex').replace(/[^/]+$/, 'katex.min.css') });
    document.head.append(css);
    katex = m.default;
  });
  return loading;
}

/** Typeset math, or its source: while KaTeX loads, or marked when it does not parse. @param {{text: string, display: boolean}} s */
function math(s) {
  const cls = s.display ? ' display' : '';
  try {
    if (katex) return h('span', { class: `math${cls}`, dangerouslySetInnerHTML: { __html: katex.renderToString(s.text, { displayMode: s.display, throwOnError: true }) } });
  } catch (e) {
    return h('span', { class: `tex error${cls}`, title: String(e) }, s.text);
  }
  return h('span', { class: `tex${cls}` }, s.text);
}

/**
 * @typedef {object} LinkEnv  Where a markdown link leads and how the viewer goes there.
 * @property {string} base  The holding document's folder; empty for a description.
 * @property {string|null} issueId  Short id of the holding issue, preferred for a listed document.
 * @property {Map<string, string[]>} documents  `documentIndex` of the snapshot.
 * @property {(change: Partial<import('../shared/params.js').Params>) => void} go
 * @property {(change: Partial<import('../shared/params.js').Params>) => string} href
 * @property {(frag: string) => void} [select]  Selects a fragment of the holding document.
 * @property {string} api  API origin, for the item-kind configuration labels link through.
 */
/** Links in markdown resolve through this; without it they open their raw href in a new tab. */
export const LinkContext = createContext(/** @type {LinkEnv|null} */ (null));

/** @param {{span: Extract<Span, {type: 'link'}>}} props */
function MdLink({ span }) {
  const env = useContext(LinkContext);
  const text = inline(span.spans, true);
  const t = env ? resolveLink(span.href, env) : /** @type {const} */ ({ kind: 'external', href: span.href });
  if (t.kind === 'external') return html`<a class="mdlink" href=${t.href} target="_blank" rel="noopener noreferrer">${text}</a>`;
  if (t.kind === 'unresolvable' || !env) return html`<span class="mdlink unresolved" title=${`Unresolvable link: ${span.href}`}>${text}</span>`;
  const change = t.kind === 'anchor' ? null
    : t.kind === 'item' ? { view: /** @type {const} */ ('item'), id: t.address, path: null, frag: '' }
    : { view: /** @type {'doc'|'file'} */ (t.kind), id: t.kind === 'doc' ? t.issueId : null, path: t.path, frag: t.frag, sel: null };
  const click = follow(() => {
    if (change) env.go(change);
    else if (t.kind === 'anchor') env.select ? env.select(t.frag) : document.getElementById(t.frag)?.scrollIntoView({ block: 'start' });
  });
  return html`<a class="mdlink" href=${change ? env.href(change) : `#${t.kind === 'anchor' ? t.frag : ''}`} onClick=${click}>${text}</a>`;
}

/** A click handler that runs `go` in place and leaves modified clicks to the browser. @param {() => void} go */
const follow = (go) => (/** @type {MouseEvent} */ e) => {
  if (e.ctrlKey || e.metaKey || e.shiftKey || e.button) return;
  e.preventDefault();
  go();
};

/**
 * A link to an item address's page, or to the issue for `@/issue/<short-id>`;
 * its children as they are without a link context.
 * @param {{route: {view: 'issue'|'item', id: string}, children?: any}} props
 */
export function AddressLink({ route, children }) {
  const env = useContext(LinkContext);
  if (!env) return children;
  const change = { view: route.view, id: route.id, sel: null, path: null, frag: '' };
  return html`<a class="mdlink" href=${env.href(change)} onClick=${follow(() => env.go(change))}>${children}</a>`;
}

/** @param {Span[]} spans @param {boolean} [inLink]  Inside link text, where an address stays unlinked. @returns {any[]} */
const inline = (spans, inLink = false) =>
  spans.map((s) =>
    s.type === 'address'
      ? ((body) => (inLink ? body : h(AddressLink, { route: s.route }, body)))(s.code ? html`<code>${s.text}</code>` : s.text)
      : s.type === 'math'
      ? math(s)
      : s.type === 'code'
      ? html`<code>${s.text}</code>`
      : s.type === 'strong'
        ? html`<strong>${s.text}</strong>`
        : s.type === 'em'
          ? html`<em>${s.text}</em>`
          : s.type === 'link'
            ? h(MdLink, { span: s })
            : s.text,
  );

/** @param {Block} b */
function block(b) {
  switch (b.type) {
    case 'heading':
      return h(`h${Math.min(b.level + 3, 6)}`, { id: slugify(b.spans.map((x) => x.text).join('')) }, inline(b.spans));
    case 'code':
      return html`<pre><code>${b.text}</code></pre>`;
    case 'rule':
      return html`<hr />`;
    case 'quote':
      return html`<blockquote>${inline(b.spans)}</blockquote>`;
    case 'list':
      return h(b.ordered ? 'ol' : 'ul', null, b.items.map((it) => html`<li style=${{ marginLeft: `${it.depth}em` }}>${inline(it.spans)}</li>`));
    case 'table':
      return html`<div class="tablewrap"><table>
        <thead><tr>${b.head.map((c) => html`<th>${inline(c)}</th>`)}</tr></thead>
        <tbody>${b.rows.map((r) => html`<tr>${r.map((c) => html`<td>${inline(c)}</td>`)}</tr>`)}</tbody>
      </table></div>`;
    default:
      return html`<p>${inline(b.spans)}</p>`;
  }
}

/** @param {{source: string}} props */
export function Markdown({ source }) {
  const blocks = parseMarkdown(source);
  const needs = !katex && hasMath(blocks);
  const [, setLoaded] = useState(false);
  useEffect(() => {
    if (needs) loadKatex().then(() => setLoaded(true), () => {});
  }, [needs]);
  return html`<div class="md">${blocks.map(block)}</div>`;
}
