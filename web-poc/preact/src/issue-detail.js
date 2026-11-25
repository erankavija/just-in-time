// Issue detail pane, the one every view shows: status line, description,
// documents, dependencies, gates, then declared items, times, and labels collapsed.

import { h } from 'preact';
import { useContext } from 'preact/hooks';
import htm from 'htm';
import { formatTime } from '../shared/time.js';
import { cardRoute } from '../shared/routes.js';
import { DocList } from './artifacts-view.js';
import { CopyButton } from './copy-button.js';
import { Gates } from './gates-view.js';
import { IssueItems } from './item-view.js';
import { LinkContext, Markdown } from './markdown-view.js';

const html = htm.bind(h);

/** @typedef {NonNullable<ReturnType<typeof import('../shared/container.js').issueDetail>>} IssueDetailModel */
/** @typedef {import('../shared/params.js').Params} Params */

/** Dependencies listed in the detail pane before "and N more". */
const SHORT_LIST = 5;

/** @param {{detail: IssueDetailModel, update: (p: Partial<Params>) => void, params: Params}} props */
export function IssueDetail({ detail, update, params }) {
  const r = detail.rec;
  const api = params.api;
  const links = useContext(LinkContext);
  /** @param {{title: string, items: typeof detail.dependsOn}} p */
  const list = ({ title, items }) =>
    items.length > 0 &&
    html`<h4>${title} · ${items.length}</h4>${items.slice(0, SHORT_LIST).map((d) => html`<div key=${d.id} class="dep">
      <a class="mono link" href=${`?view=issue&id=${d.short_id}`} onClick=${(/** @type {Event} */ e) => {
        e.preventDefault();
        update(cardRoute.dependency(d));
      }}>${d.short_id}</a> ${d.title} <span class="muted">${d.state}</span></div>`)}
    ${items.length > SHORT_LIST && html`<div class="muted dep">and ${items.length - SHORT_LIST} more</div>`}`;
  return html`
    <div class="mono muted">${detail.type ?? ''} <${CopyButton} text=${r.short_id} /></div>
    <div class="h2" style=${{ fontSize: '15px', marginTop: '4px' }}>${r.title}</div>
    <div class="status">${[r.state, r.assignee ?? 'unassigned', r.priority].join(' · ')}</div>
    <${LinkContext.Provider} value=${links && { ...links, issueId: r.short_id }}><${Markdown} source=${r.description} /><//>
    ${(r.documents ?? []).length > 0 && html`<h4>Documents · ${r.documents?.length}</h4><${DocList} groups=${[{ rec: r, docs: r.documents ?? [] }]} params=${params} update=${update}
      open=${(/** @type {string} */ _, /** @type {string} */ path) => update({ view: 'doc', id: r.short_id, path, frag: '' })} />`}
    ${list({ title: 'Depends on', items: detail.dependsOn })}
    ${list({ title: 'Unblocks', items: detail.unblocks })}
    <${Gates} key=${r.id} rec=${r} api=${api} />
    <${IssueItems} key=${`items-${r.id}`} shortId=${r.short_id} api=${api} update=${update} />
    <details>
      <summary>Time and labels</summary>
      <div class="ev">${detail.events.map((e) => html`<span class="mono muted">${formatTime(e.at)}</span><span>${e.text}</span>`)}</div>
      <div class="chips mono">${r.labels.map((t) => html`<span key=${t}>${t}</span>`)}</div>
    </details>`;
}
