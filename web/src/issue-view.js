// Issue view: one issue's detail as its own page, the URL form of an issue
// address. A container links to its container view.

import htm from 'htm';
import { h } from 'preact';
import { findIssue, issueDetail } from '../shared/container.js';
import { cardRoute } from '../shared/routes.js';
import { Go } from './go.js';
import { IssueDetail } from './issue-detail.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */

/** @param {{snapshot: import('../shared/api.js').Snapshot, params: Params, update: (p: Partial<Params>) => void}} props */
export function IssueView({ snapshot, params, update }) {
  const node = findIssue(snapshot, params.id);
  const detail = node && issueDetail(snapshot, node.id);
  if (!node || !detail) return html`<div class="message">No issue ${params.id ?? ''}.</div>`;
  const parent = node.parent ? snapshot.byId.get(node.parent) : undefined;
  return html`<div class="issue-page detail">
    <div class="tools muted">
      ${parent && html`<span>Under <${Go} to=${cardRoute.dependency(parent)}>${parent.short_id}<//> ${parent.label}</span>`}
      ${
        node.children.length > 0 &&
        html`<button type="button"
        onClick=${() => update({ view: 'container', id: node.id, tab: null, sel: null })}>Container view</button>`
      }
    </div>
    <${IssueDetail} detail=${detail} update=${update} params=${params} />
  </div>`;
}
