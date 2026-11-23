// Artifacts tab of a container: the documents of the container and of every
// issue under it in the resolved hierarchy, grouped by issue.

import { h } from 'preact';
import htm from 'htm';
import { addressPath, artifactsUnder } from '../shared/documents.js';

const html = htm.bind(h);

/**
 * @param {{snapshot: import('../shared/api.js').Snapshot, rootId: string,
 *   open: (issueId: string, path: string) => void}} props
 */
export function Artifacts({ snapshot, rootId, open }) {
  const groups = artifactsUnder(snapshot, rootId);
  if (!groups.length) return html`<p class="muted">No documents in this container or under it.</p>`;
  return html`<div class="artifacts">${groups.map(({ issue, docs }) => html`<section key=${issue?.id}>
    <h4><span class="mono">${issue?.short_id}</span> ${issue?.label}</h4>
    ${docs.map((d) => html`<${DocRow} key=${d.path} doc=${d} shortId=${issue?.short_id ?? ''} onOpen=${() => issue && open(issue.id, d.path)} />`)}
  </section>`)}</div>`;
}

/**
 * One document entry; without a label it is named by its address path.
 * @param {{doc: import('../shared/documents.js').DocumentEntry, shortId: string, onOpen: () => void}} props
 */
export function DocRow({ doc, shortId, onOpen }) {
  const name = doc.label || addressPath(shortId, doc);
  return html`<div class="docrow" onClick=${onOpen}>
    <span class="link">${name}</span>
    <span class="mono muted">${[doc.doc_type, doc.format, doc.origin].filter(Boolean).join(' · ')}</span>
    ${name !== doc.path && html`<span class="mono muted path">${doc.path}</span>`}
  </div>`;
}
