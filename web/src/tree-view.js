// Collapsible tree for structured documents (JSON, JSON Lines, TOML). The root
// is open, as is every node on the fragment's path; a branch draws its children
// only while open, at most `MAX_NODES` of them. A key click selects its path as
// the fragment. Text that does not parse falls back to the text renderer.

import htm from 'htm';
import { h } from 'preact';
import { useState } from 'preact/hooks';
import { lineFragment } from '../shared/documents.js';
import { childPath, children, isBranch, leafText, MAX_NODES, onPath, resolves, tryParse } from '../shared/structured.js';

const html = htm.bind(h);

/** @typedef {import('./renderers.js').Renderer} Renderer */
/** @typedef {import('./renderers.js').RenderProps} RenderProps */

/** The element id of the node at `path`. @param {string} path */
const nodeId = (path) => `tree:${path}`;

/**
 * @param {{name: string, value: unknown, path: string, fragment: string, select: (f: string) => void}} props
 */
function TreeNode({ name, value, path, fragment, select }) {
  const [open, setOpen] = useState(onPath(path, fragment));
  const label = html`<button type="button" class=${`tk${path === fragment ? ' hit' : ''}`} onClick=${(/** @type {Event} */ e) => {
    e.preventDefault();
    select(path);
  }}>${name}</button>`;
  if (!isBranch(value))
    return html`<div class="tl" id=${nodeId(path)}>${label}: <span class=${`tv tv-${typeof value}`}>${leafText(value)}</span></div>`;
  const kids = children(value);
  const shape = Array.isArray(value) ? `[${kids.length}]` : `{${kids.length}}`;
  return html`<details class="tb" id=${nodeId(path)} open=${open}
    onToggle=${(/** @type {Event} */ e) => setOpen(/** @type {HTMLDetailsElement} */ (e.currentTarget).open)}>
    <summary>${label} <span class="muted">${shape}</span></summary>
    ${open && kids.slice(0, MAX_NODES).map(([k, v]) => html`<${TreeNode} key=${k} name=${k} value=${v} path=${childPath(path, k)} fragment=${fragment} select=${select} />`)}
    ${open && kids.length > MAX_NODES && html`<p class="muted">First ${MAX_NODES} of ${kids.length} entries.</p>`}
  </details>`;
}

/**
 * A renderer table entry for one structured format.
 * @param {import('../shared/structured.js').StructuredKind} name
 * @param {string[]} extensions
 * @param {Renderer} text  The fallback for text that does not parse.
 * @returns {Renderer}
 */
export function treeRenderer(name, extensions, text) {
  return {
    name,
    formats: [name],
    extensions,
    accepts: (f, body) => {
      const parsed = tryParse(name, body);
      return parsed ? resolves(parsed.value, f) : text.accepts(f, body);
    },
    target: (f) => (lineFragment(f) ? text.target(f) : nodeId(f)),
    component: (/** @type {RenderProps} */ props) => {
      const parsed = tryParse(name, props.text);
      if (!parsed)
        return html`<div class="notice">This file does not parse as ${name}; showing it as text.</div><${text.component} ...${props} />`;
      return html`<div class="doc-tree"><${TreeNode} name=${name === 'jsonl' ? 'lines' : 'root'} value=${parsed.value} path=""
        fragment=${props.fragment} select=${props.select} /></div>`;
    },
  };
}
