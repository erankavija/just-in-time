// Renders the shared markdown blocks; Preact escapes every text node.
// Headings carry their slug as `id`, the target of a `#<heading-slug>` fragment.
// Math is typeset by KaTeX, an on-demand renderer: its module, style sheet, and
// fonts load the first time a page shows math, and the TeX source shows until then.

import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import htm from 'htm';
import { slugify } from '../shared/documents.js';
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

/** @param {Span[]} spans */
const inline = (spans) =>
  spans.map((s) =>
    s.type === 'math'
      ? math(s)
      : s.type === 'code'
      ? html`<code>${s.text}</code>`
      : s.type === 'strong'
        ? html`<strong>${s.text}</strong>`
        : s.type === 'em'
          ? html`<em>${s.text}</em>`
          : s.type === 'link'
            ? html`<a class="mdlink" href=${s.href} target="_blank" rel="noopener noreferrer">${s.text}</a>`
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
