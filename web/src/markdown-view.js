// Renders the shared markdown blocks; Preact escapes every text node.
// Headings carry their slug as `id`, the target of a `#<heading-slug>` fragment.
// Math is typeset by KaTeX, an on-demand renderer: its module, style sheet, and
// fonts load the first time a page shows math, and the TeX source shows until then.

import { createContext, h } from 'preact';
import { useContext, useEffect, useState } from 'preact/hooks';
import htm from 'htm';
import { slugify } from '../shared/documents.js';
import { loadResolution } from '../shared/api.js';
import { hasMath, parseMarkdown, references } from '../shared/markdown.js';
import { destinationRoute } from '../shared/routes.js';
import { loaded, useLoad } from './load.js';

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
 * @typedef {object} LinkEnv  Where references in markdown are written and how the viewer follows them.
 * @property {string|null} issue  The holding issue's id, preferred among the issues listing a document.
 * @property {string|null} document  The holding document's repository path; null for a description.
 * @property {(change: Partial<import('../shared/params.js').Params>) => void} go
 * @property {(change: Partial<import('../shared/params.js').Params>) => string} href
 * @property {(frag: string) => void} [select]  Selects a fragment of the holding document.
 * @property {string} api  API origin, whose server resolves the references.
 */
/** Links in markdown resolve through this; without it they open their raw href in a new tab. */
export const LinkContext = createContext(/** @type {LinkEnv|null} */ (null));
/** Where the references of the markdown being rendered lead, once the server has answered. */
const Resolved = createContext(/** @type {import('../shared/api.js').Resolution|undefined} */ (undefined));

/** A click handler that runs `go` in place and leaves modified clicks to the browser. @param {() => void} go */
const follow = (go) => (/** @type {MouseEvent} */ e) => {
  if (e.ctrlKey || e.metaKey || e.shiftKey || e.button) return;
  e.preventDefault();
  go();
};

/**
 * A link to where a reference leads; its children as they are without a link context.
 * @param {{to: import('../shared/api.js').Destination, children?: any}} props
 */
export function DestinationLink({ to, children }) {
  const env = useContext(LinkContext);
  if (to.kind === 'external') return html`<a class="mdlink" href=${to.href} target="_blank" rel="noopener noreferrer">${children}</a>`;
  if (to.kind === 'dangling') return html`<span class="mdlink dangling" title=${`No item at ${to.address}`}>${children}</span>`;
  if (!env) return children;
  const change = destinationRoute(to);
  const go = () => {
    if (change) env.go(change);
    else if (to.kind === 'anchor') env.select ? env.select(to.fragment) : document.getElementById(to.fragment)?.scrollIntoView({ block: 'start' });
  };
  return html`<a class="mdlink" href=${change ? env.href(change) : `#${to.kind === 'anchor' ? to.fragment : ''}`} onClick=${follow(go)}>${children}</a>`;
}

/** @param {{span: Extract<Span, {type: 'link'}>}} props */
function MdLink({ span }) {
  const env = useContext(LinkContext);
  const resolved = useContext(Resolved);
  const text = inline(span.spans, true);
  if (!env) return html`<a class="mdlink" href=${span.href} target="_blank" rel="noopener noreferrer">${text}</a>`;
  const to = resolved?.links[span.href];
  if (to) return h(DestinationLink, { to }, text);
  return html`<span class=${`mdlink${to === null ? ' unresolved' : ''}`} title=${to === null ? `Unresolvable link: ${span.href}` : undefined}>${text}</span>`;
}

/** An `@`-token: the address the server found at its start, linked, then the rest. @param {{span: Extract<Span, {type: 'address'}>}} props */
function Address({ span }) {
  const found = useContext(Resolved)?.addresses[span.text];
  const wrap = (/** @type {string} */ t) => (span.code ? html`<code>${t}</code>` : t);
  if (!found) return wrap(span.text);
  return html`${h(DestinationLink, { to: found.destination }, wrap(found.address))}${span.text.slice(found.address.length)}`;
}

/** @param {Span[]} spans @param {boolean} [inLink]  Inside link text, where an address stays unlinked. @returns {any[]} */
const inline = (spans, inLink = false) =>
  spans.map((s) =>
    s.type === 'address'
      ? inLink ? (s.code ? html`<code>${s.text}</code>` : s.text) : h(Address, { span: s })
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

/**
 * Markdown blocks with their references resolved as `resolved` says; a
 * reference not yet resolved shows as text.
 * @param {{blocks: Block[], resolved?: import('../shared/api.js').Resolution}} props
 */
export const MarkdownBody = ({ blocks, resolved }) =>
  html`<${Resolved.Provider} value=${resolved}><div class="md">${blocks.map(block)}</div><//>`;

/** @param {{source: string}} props */
export function Markdown({ source }) {
  const env = useContext(LinkContext);
  const blocks = parseMarkdown(source);
  const needs = !katex && hasMath(blocks);
  const [, setLoaded] = useState(false);
  useEffect(() => {
    if (needs) loadKatex().then(() => setLoaded(true), () => {});
  }, [needs]);
  const refs = references(blocks);
  const asked = env && (refs.links.length || refs.addresses.length) ? { issue: env.issue, document: env.document, ...refs } : null;
  const resolved = useLoad(asked && `resolve ${env?.api} ${JSON.stringify(asked)}`, () => loadResolution(env?.api ?? '', asked ?? {}));
  return h(MarkdownBody, { blocks, resolved: loaded(resolved) });
}
