// Document view: one document of an issue (`view=doc`) or any repository file
// (`view=file`, read from `/api/raw/<path>`), full width, drawn by the renderer
// the table picks, with its address and fragment in the URL. Markdown links in
// it resolve against the file's own folder.

import { h } from 'preact';
import { useContext, useEffect, useRef, useState } from 'preact/hooks';
import htm from 'htm';
import { findIssue } from '../shared/container.js';
import { failure } from '../shared/api.js';
import { decodeText, docAddress, pickRenderer, rawUrl, repoRawUrl } from '../shared/documents.js';
import { folderOf } from '../shared/links.js';
import { CopyButton } from './copy-button.js';
import { LinkContext } from './markdown-view.js';
import { RENDERERS } from './renderers.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */

/** @param {{snapshot: import('../shared/api.js').Snapshot, params: Params, update: (p: Partial<Params>) => void}} props */
export function DocView({ snapshot, params, update }) {
  const file = params.view === 'file';
  const issue = file ? null : findIssue(snapshot, params.id);
  const doc = file
    ? params.path ? { path: params.path } : undefined
    : issue && snapshot.records.get(issue.id)?.documents?.find((d) => d.path === params.path);
  const spec = doc && pickRenderer(RENDERERS, doc, 'text');
  const url = !doc ? '' : issue ? rawUrl(params.api, issue.short_id, doc.path) : repoRawUrl(params.api, doc.path);
  const [body, setBody] = useState(/** @type {{url: string, text?: string, binary?: boolean, error?: string} | null} */ (null));
  const root = useRef(/** @type {HTMLElement|null} */ (null));
  const links = useContext(LinkContext);
  useEffect(() => {
    if (!url || spec?.binary) return;
    fetch(url)
      .then(async (r) => {
        if (!r.ok) throw r.status === 404 ? new Error('not found') : await failure(r);
        const text = decodeText(r.headers.get('content-type') ?? '', await r.arrayBuffer());
        setBody({ url, binary: text === null, text: text ?? '' });
      })
      .catch((e) => setBody({ url, error: e.message }));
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
  if (!doc || !spec || (!file && !issue)) return html`<div class="message">No document ${params.path ?? ''} on issue ${params.id ?? ''}.</div>`;
  const address = issue ? docAddress(issue.short_id, doc, params.frag) : `${doc.path}${params.frag ? `#${params.frag}` : ''}`;
  const back = issue?.parent
    ? { view: /** @type {const} */ ('container'), id: issue.parent, sel: issue.id, tab: /** @type {const} */ ('time') }
    : { view: /** @type {const} */ ('timeline') };
  const Body = body?.binary ? DownloadLink : spec.component;
  const select = (/** @type {string} */ f) => update({ frag: f });
  const meta = 'label' in doc ? [doc.doc_type, doc.format ?? spec.name, doc.origin] : ['repository file', spec.name];
  return html`<div class="docview" ref=${root}>
    <div class="mono muted">${issue ? html`<span class="link" onClick=${() => update({ ...back, path: null, frag: '' })}>${issue.short_id}</span> ${issue.label}` : 'Repository'}</div>
    <div class="h2" style=${{ fontSize: '16px', margin: '4px 0' }}>${('label' in doc && doc.label) || doc.path}</div>
    <div class="tools muted">
      <span class="mono">${meta.filter(Boolean).join(' · ')}</span>
      <${CopyButton} text=${address} label="Copy address" />
      <a class="link" href=${url} download>Raw file</a>
    </div>
    <div class="mono muted addr">${address}</div>
    ${params.frag && loaded && !accepted && html`<div class="notice">This file has no part #${params.frag}; showing it from the top.</div>`}
    ${body?.url === url && body.error === 'not found' ? html`<div class="notice">Not found: <span class="mono">${doc.path}</span></div>`
      : body?.url === url && body.error ? html`<div class="notice">Could not load the file: ${body.error}</div>`
      : loaded ? html`<${LinkContext.Provider} value=${links && { ...links, base: folderOf(doc.path), issueId: issue?.short_id ?? null, select }}>
        <${Body} text=${text} url=${url} fragment=${accepted ? params.frag : ''} select=${select} /><//>`
      : html`<div class="muted">Loading…</div>`}
  </div>`;
}

/** @param {{url: string}} props */
const DownloadLink = ({ url }) => html`<p>This file is not text. <a class="link" href=${url} download>Download it</a>.</p>`;
