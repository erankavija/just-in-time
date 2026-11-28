// Label chips. A label whose namespace is a link namespace of a declared item
// kind (from /api/config/item-kinds) links its address value to the item page.

import { h } from 'preact';
import { useContext } from 'preact/hooks';
import htm from 'htm';
import { labelLink } from '../shared/links.js';
import { AddressLink, LinkContext } from './markdown-view.js';
import { useProject } from './project-view.js';

const html = htm.bind(h);

/** @param {{labels: string[]}} props */
export function LabelChips({ labels }) {
  const env = useContext(LinkContext);
  const project = useProject(env?.api ?? '');
  const namespaces = new Set(project && project !== 'error' ? project.kinds.flatMap((k) => k.link_namespaces) : []);
  return html`<div class="chips mono">${labels.map((label) => {
    const link = labelLink(label, namespaces);
    return html`<span key=${label}>${link ? html`${link.namespace}:<${AddressLink} route=${link.route}>${link.value}<//>` : label}</span>`;
  })}</div>`;
}
