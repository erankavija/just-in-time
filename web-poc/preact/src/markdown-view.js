// Renders the shared markdown blocks; Preact escapes every text node.
// Headings carry their slug as `id`, the target of a `#<heading-slug>` fragment.

import { h } from 'preact';
import htm from 'htm';
import { slugify } from '../shared/documents.js';
import { parseMarkdown } from '../shared/markdown.js';

const html = htm.bind(h);

/** @typedef {import('../shared/markdown.js').Span} Span */
/** @typedef {import('../shared/markdown.js').Block} Block */

/** @param {Span[]} spans */
const inline = (spans) =>
  spans.map((s) =>
    s.type === 'code'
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
  return html`<div class="md">${parseMarkdown(source).map(block)}</div>`;
}
