// Renderer table for documents. Adding a format is one entry here and one
// component: `accepts` says whether a fragment names a part of the text, and
// `target` names the element id the view scrolls to.

import htm from 'htm';
import { h } from 'preact';
import { useRef } from 'preact/hooks';
import { extension, lineFragment, parseCsv, pickRenderer, rowFragment, slugify } from '../shared/documents.js';
import { parseMarkdown } from '../shared/markdown.js';
import { Markdown } from './markdown-view.js';
import { treeRenderer } from './tree-view.js';

const html = htm.bind(h);

/** Rows drawn before a table is cut short. */
const MAX_ROWS = 2000;

/**
 * @typedef {{text: string, url: string, fragment: string, select: (fragment: string) => void}} RenderProps
 * @typedef {import('../shared/documents.js').RendererSpec & {target: (fragment: string) => string, component: (p: RenderProps) => any}} Renderer
 */

/** @param {import('../shared/markdown.js').Span[]} spans */
const plain = (spans) => spans.map((s) => s.text).join('');

/** @type {Renderer} */
const TEXT = {
  name: 'text',
  formats: ['text'],
  extensions: [],
  accepts: (f, text) => (lineFragment(f)?.to ?? Infinity) <= text.split('\n').length,
  target: (f) => `L${lineFragment(f)?.from ?? ''}`,
  component: TextLines,
};

/** @type {Renderer[]} */
export const RENDERERS = [
  {
    name: 'markdown',
    formats: ['markdown'],
    extensions: ['md', 'markdown'],
    accepts: (f, text) => parseMarkdown(text).some((b) => b.type === 'heading' && slugify(plain(b.spans)) === f),
    target: (f) => f,
    component: ({ text }) => html`<${Markdown} source=${text} />`,
  },
  {
    name: 'csv',
    formats: ['csv'],
    extensions: ['csv'],
    accepts: (f, text) => (rowFragment(f) ?? Infinity) < parseCsv(text).length,
    target: (f) => f,
    component: CsvTable,
  },
  {
    name: 'image',
    formats: [],
    extensions: ['png', 'jpg', 'jpeg', 'gif', 'svg', 'webp', 'avif'],
    binary: true,
    accepts: () => false,
    target: () => '',
    component: ({ url }) => html`<img class="doc-image" src=${url} alt="" />`,
  },
  {
    name: 'html',
    formats: ['html'],
    extensions: ['html', 'htm'],
    binary: true,
    accepts: () => true,
    target: () => '',
    component: HtmlFrame,
  },
  treeRenderer('json', ['json'], TEXT),
  treeRenderer('jsonl', ['jsonl', 'ndjson'], TEXT),
  treeRenderer('toml', ['toml'], TEXT),
  TEXT,
];

/** Document-list kind of each renderer; a text file is code unless its extension names a style sheet or a web font. */
const KINDS = /** @type {Record<string, import('../shared/doclist.js').DocKind>} */ ({
  html: 'page',
  markdown: 'markdown',
  image: 'image',
  csv: 'data',
  json: 'data',
  jsonl: 'data',
  toml: 'data',
});
const STYLES = ['css', 'scss', 'sass', 'less', 'woff', 'woff2', 'ttf', 'otf'];

/** @param {import('../shared/documents.js').DocumentEntry} doc */
export const docKind = (doc) =>
  KINDS[pickRenderer(RENDERERS, doc, 'text').name] ?? (STYLES.includes(extension(doc.path)) ? 'style' : 'code');

/** @param {RenderProps} props */
function CsvTable({ text, fragment, select }) {
  const [head = [], ...rows] = parseCsv(text);
  const marked = rowFragment(fragment);
  return html`<div class="tablewrap doc-table"><table>
    <thead><tr><th>#</th>${head.map((c) => html`<th>${c}</th>`)}</tr></thead>
    <tbody>${rows.slice(0, MAX_ROWS).map(
      (r, i) => html`<tr id=${`row-${i + 1}`} class=${marked === i + 1 ? 'hit' : ''}>
      <td class="ln" onClick=${() => select(`row-${i + 1}`)}>${i + 1}</td>${r.map((c) => html`<td>${c}</td>`)}</tr>`,
    )}</tbody>
  </table>${rows.length > MAX_ROWS && html`<p class="muted">First ${MAX_ROWS} of ${rows.length} rows.</p>`}</div>`;
}

/** @param {RenderProps} props */
function TextLines({ text, fragment, select }) {
  const range = lineFragment(fragment);
  /** @param {MouseEvent} e @param {number} n */
  const pick = (e, n) => select(e.shiftKey && range ? `L${Math.min(range.from, n)}-L${Math.max(range.from, n)}` : `L${n}`);
  return html`<pre class="doc-text">${text.split('\n').map(
    (line, i) => html`<div id=${`L${i + 1}`}
    class=${range && i + 1 >= range.from && i + 1 <= range.to ? 'hit' : ''}><span class="ln"
    onClick=${(/** @type {MouseEvent} */ e) => pick(e, i + 1)}>${i + 1}</span>${line}</div>`,
  )}</pre>`;
}

/** @param {RenderProps} props */
function HtmlFrame({ url, fragment }) {
  const frame = useRef(/** @type {HTMLIFrameElement|null} */ (null));
  const src = fragment ? `${url}#${fragment}` : url;
  return html`<div class="doc-frame">
    <div class="tools"><button type="button" onClick=${() => frame.current?.requestFullscreen()}>Full screen</button>
      <a class="link" href=${src} target="_blank" rel="noopener">Open in a new tab</a></div>
    <iframe ref=${frame} src=${src} sandbox="allow-scripts allow-popups" allow="fullscreen" title="document"></iframe>
  </div>`;
}
