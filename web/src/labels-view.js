// Label chips. The server says which labels link an item: those whose
// namespace is a link namespace of a declared kind and whose value is an
// address of that kind. Their values link to the item page.

import { h } from 'preact';
import { useContext } from 'preact/hooks';
import htm from 'htm';
import { loadResolution } from '../shared/api.js';
import { loaded, useLoad } from './load.js';
import { DestinationLink, LinkContext } from './markdown-view.js';

const html = htm.bind(h);

/** @param {{labels: string[]}} props */
export function LabelChips({ labels }) {
  const env = useContext(LinkContext);
  const asked = env && labels.length ? [...labels].sort() : null;
  const resolved = loaded(useLoad(asked && `labels ${env?.api} ${asked.join('\n')}`, () => loadResolution(env?.api ?? '', { labels: asked ?? [] })));
  return html`<div class="chips mono">${labels.map((label) => {
    const to = resolved?.labels[label];
    const at = label.indexOf(':');
    return html`<span key=${label}>${to ? html`${label.slice(0, at + 1)}<${DestinationLink} to=${to}>${label.slice(at + 1)}<//>` : label}</span>`;
  })}</div>`;
}
