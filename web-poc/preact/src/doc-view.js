// Document view: one document of an issue, full width, drawn by the renderer
// the table picks, with its address and fragment in the URL.

import { h } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import htm from 'htm';
import { findIssue } from '../shared/container.js';
import { docAddress, isTextual, pickRenderer, rawUrl } from '../shared/documents.js';
import { RENDERERS } from './renderers.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */

/** Copies `text`; without the Clipboard API (plain HTTP off localhost) through a hidden field. @param {string} text */
async function copy(text) {
  if (navigator.clipboard && isSecureContext) return navigator.clipboard.writeText(text);
  const field = Object.assign(document.createElement('textarea'), { value: text });
  document.body.append(field);
  field.select();
  document.execCommand('copy');
  field.remove();
}

/** @param {{snapshot: import('../shared/api.js').Snapshot, params: Params, update: (p: Partial<Params>) => void}} props */
export function DocView({ snapshot, params, update }) {
  const issue = findIssue(snapshot, params.id);
  const doc = issue && snapshot.records.get(issue.id)?.documents?.find((d) => d.path === params.path);
  const spec = doc && pickRenderer(RENDERERS, doc, 'text');
  const url = issue && doc ? rawUrl(params.api, issue.short_id, doc.path) : '';
  const [body, setBody] = useState(/** @type {{url: string, text?: string, binary?: boolean, error?: string} | null} */ (null));
  const [copied, setCopied] = useState(false);
  const root = useRef(/** @type {HTMLElement|null} */ (null));
  useEffect(() => {
    if (!url || spec?.binary) return;
    fetch(url)
      .then(async (r) => {
        if (!r.ok) throw new Error(`HTTP ${r.status}`);
        const binary = !isTextual(r.headers.get('content-type') ?? '');
        setBody({ url, binary, text: binary ? '' : await r.text() });
      })
      .catch((e) => setBody({ url, error: String(e) }));
  }, [url]);
  const loaded = spec?.binary || (body?.url === url && body.text !== undefined);
  const text = body?.url === url ? (body.text ?? '') : '';
  const accepted = !params.frag || (loaded && !!spec?.accepts(params.frag, text));
  useEffect(() => {
    const id = accepted && params.frag && spec ? spec.target(params.frag) : '';
    const el = id ? root.current?.querySelector(`[id="${CSS.escape(id)}"]`) : null;
    if (el) el.scrollIntoView({ block: 'center' });
    else if (loaded) root.current?.scrollTo(0, 0);
  }, [loaded, params.frag, text]);
  if (!issue || !doc || !spec) return html`<div class="message">No document ${params.path ?? ''} on issue ${params.id ?? ''}.</div>`;
  const address = docAddress(issue.short_id, doc, params.frag);
  const back = issue.parent
    ? { view: /** @type {const} */ ('container'), id: issue.parent, sel: issue.id, tab: /** @type {const} */ ('time') }
    : { view: /** @type {const} */ ('timeline') };
  const Body = body?.binary ? DownloadLink : spec.component;
  return html`<div class="docview" ref=${root}>
    <div class="mono muted"><span class="link" onClick=${() => update({ ...back, path: null, frag: '' })}>${issue.short_id}</span> ${issue.label}</div>
    <div class="h2" style=${{ fontSize: '16px', margin: '4px 0' }}>${doc.label || doc.path}</div>
    <div class="tools muted">
      <span class="mono">${[doc.doc_type, doc.format ?? spec.name, doc.origin].filter(Boolean).join(' · ')}</span>
      <button type="button" onClick=${() => copy(address).then(() => setCopied(true))} title=${address}>${copied ? 'Copied' : 'Copy address'}</button>
      <a class="link" href=${url} download>Raw file</a>
    </div>
    <div class="mono muted addr">${address}</div>
    ${params.frag && loaded && !accepted && html`<div class="notice">This file has no part #${params.frag}; showing it from the top.</div>`}
    ${body?.error ? html`<div class="notice">Could not load the file: ${body.error}</div>`
      : loaded ? html`<${Body} text=${text} url=${url} fragment=${accepted ? params.frag : ''} select=${(/** @type {string} */ f) => update({ frag: f })} />`
      : html`<div class="muted">Loading…</div>`}
  </div>`;
}

/** @param {{url: string}} props */
const DownloadLink = ({ url }) => html`<p>This file is not text. <a class="link" href=${url} download>Download it</a>.</p>`;
