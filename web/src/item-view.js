// Item page: a declared item's text and source, a gate item's definition, and
// the issues that link to it through its kind's link namespaces. Also the
// collapsed list of an issue's own items in the issue detail.

import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import htm from 'htm';
import { ApiError, errorText, loadItems, loadWhole, showItem, toSnapshot } from '../shared/api.js';
import { capItems, gateFor, linkingIssues, requiredBy } from '../shared/project.js';
import { cardRoute } from '../shared/routes.js';
import { CopyButton } from './copy-button.js';
import { Markdown } from './markdown-view.js';
import { LabelChips } from './labels-view.js';
import { failed, useLoad } from './load.js';
import { ItemRow, useProject } from './project-view.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {import('../shared/project.js').Item} Item */
/** @typedef {(p: Partial<Params>) => void} Update */

/** @param {{issue: {id: string, short_id: string}, update: Update, children?: any}} props */
const IssueLink = ({ issue, update, children }) => html`<a class="mono link" href=${`?view=issue&id=${issue.short_id}`}
  onClick=${(/** @type {Event} */ e) => {
    e.preventDefault();
    update(cardRoute.dependency(issue));
  }}>${children ?? issue.short_id}</a>`;

/** @param {{params: Params, update: Update, snapshot: import('../shared/api.js').Snapshot}} props */
export function ItemView({ params, update, snapshot }) {
  const project = useProject(params.api);
  const whole = useLoad(`whole ${params.api}`, () => loadWhole(params.api));
  const [shown, setShown] = useState(/** @type {Awaited<ReturnType<typeof showItem>>|{error: string, status: number}|null} */ (null));
  useEffect(() => {
    setShown(null);
    if (params.id) showItem(params.api, params.id).then(setShown, (e) => setShown({ error: errorText(e), status: e instanceof ApiError ? e.status : 0 }));
  }, [params.id, params.api]);
  if (!params.id) return html`<div class="message">No item.</div>`;
  if (shown && 'error' in shown) return html`<div class="message">${shown.status === 400 ? 'Not an item address' : 'No item'}: <span class="mono">${params.id}</span>
    <div class="muted">${shown.error}</div></div>`;
  if (!shown || !project || !whole) return html`<div class="message loading">Loading…</div>`;
  if (failed(whole)) return html`<div class="message">Failed to load: ${whole.error}</div>`;
  const all = toSnapshot({ ...snapshot, graph: whole.graph }, { lists: [whole.list] });
  const { item } = shown;
  const kinds = project === 'error' ? [] : project.kinds;
  const kind = kinds.find((k) => k.name === item.kind);
  const gate = project === 'error' ? null : gateFor(project.gates, kinds, item);
  const links = linkingIssues(all, kinds, item);
  const linked = capItems(links);
  const owner = item.scope === '@' ? null : [...all.byId.values()].find((n) => n.short_id.startsWith(item.scope));
  return html`<div class="issue-page detail">
    <div class="tools muted"><a class="link" href=${`?view=project&kind=${item.kind}`} onClick=${(/** @type {Event} */ e) => {
      e.preventDefault();
      update({ view: 'project', kind: item.kind, q: '', id: null });
    }}>${item.kind}</a> / ${item.self_id}</div>
    <div class="mono muted"><${CopyButton} text=${item.qualified_id} /></div>
    <div class="h2" style=${{ fontSize: '15px', marginTop: '4px' }}>${item.self_id}</div>
    <${Markdown} source=${item.text} />
    <h4>Source</h4>
    <div class="dep">${owner ? html`Issue <${IssueLink} issue=${owner} update=${update} /> ${shown.issue_title}`
      : html`<span class="mono">${kind?.source ?? 'project'}</span>`}
      <span class="muted"> · ${kind?.source_of_truth ?? ''}</span></div>
    ${(item.links ?? []).length > 0 && html`<${LabelChips} labels=${item.links ?? []} />`}
    ${gate && html`<h4>Gate</h4><div class="dep"><b>${gate.title}</b></div>
      <div class="dep muted">stage ${gate.stage} · mode ${gate.mode}${gate.checker ? ` · ${gate.checker.type} checker` : ' · no checker'}</div>
      ${gate.checker?.command && html`<pre class="gate-out">${gate.checker.command}</pre>`}
      ${gate.checker?.timeout_seconds && html`<div class="dep muted">timeout ${gate.checker.timeout_seconds} s</div>`}
      ${gate.description && gate.description !== item.text && html`<${Markdown} source=${gate.description} />`}
      <div class="dep muted">required by ${requiredBy(all, gate.key).length} issues</div>`}
    <h4>Linked from · ${links.length}</h4>
    ${links.length === 0 && html`<div class="dep muted">No issue links to this item through ${kind?.link_namespaces.join(', ') || 'a namespace'}.</div>`}
    ${linked.shown.map(({ node, via }) => html`<div key=${node.id} class="dep">
      <${IssueLink} issue=${node} update=${update} /> ${node.label} <span class="muted">${node.state} · ${via.join(', ')}</span></div>`)}
    ${linked.total > linked.shown.length && html`<div class="dep muted">and ${linked.total - linked.shown.length} more</div>`}
  </div>`;
}

/** The items an issue declares, read when the section is first opened. @param {{shortId: string, api: string, update: Update}} props */
export function IssueItems({ shortId, api, update }) {
  const [items, setItems] = useState(/** @type {Item[]|'loading'|{error: string}|null} */ (null));
  const load = () => {
    if (items !== null) return;
    setItems('loading');
    loadItems(api, '', shortId).then((r) => setItems(r.items.filter((i) => i.scope === shortId)), (e) => setItems({ error: errorText(e) }));
  };
  return html`<details class="items" onToggle=${(/** @type {Event} */ e) => /** @type {HTMLDetailsElement} */ (e.currentTarget).open && load()}>
    <summary>Declared items${Array.isArray(items) ? ` · ${items.length}` : ''}</summary>
    ${items === 'loading' && html`<div class="muted">Loading…</div>`}
    ${items && typeof items === 'object' && 'error' in items && html`<div class="muted">Could not load the items: ${items.error}</div>`}
    ${Array.isArray(items) && items.length === 0 && html`<div class="muted">This issue declares no items.</div>`}
    ${Array.isArray(items) && items.map((i) => html`<${ItemRow} key=${i.qualified_id} item=${i} update=${update} />`)}
  </details>`;
}
