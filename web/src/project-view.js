// Project screen: one tab per declared item kind, project kinds first, plus
// the hierarchy and the label namespaces as reference panels. A project
// kind's tab lists its items; an issue kind's tab searches them.

import htm from 'htm';
import { h } from 'preact';
import { loadItems, loadProject, ORIGIN } from '../shared/api.js';
import { hierarchyLevels } from '../shared/model.js';
import { capItems, defaultKind, listsAll, orderKinds } from '../shared/project.js';
import { CopyButton } from './copy-button.js';
import { Go } from './go.js';
import { failed, useLoad } from './load.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {Awaited<ReturnType<typeof loadProject>>} Project */
/** @typedef {import('../shared/project.js').Item} Item */

/**
 * The configuration reads, fetched once until the next refresh.
 * @param {string} api @returns {Project|'error'|null}
 */
export function useProject(api) {
  const project = useLoad(`project:${api}`, () => loadProject(api));
  return project === undefined ? null : failed(project) ? 'error' : project;
}

/** An item row: its address with a copy control, and its text. @param {{item: Item}} props */
export function ItemRow({ item }) {
  return html`<div class="itemrow">
    <${Go} class="mono link" to=${{ view: 'item', id: item.qualified_id }}>${item.qualified_id}<//> <${CopyButton} text=${item.qualified_id} label="copy" />
    <div class="itemtext">${item.text}</div>
  </div>`;
}

/** @param {{params: Params, update: (p: Partial<Params>) => void, snapshot: import('../shared/api.js').Snapshot}} props */
export function ProjectView({ params, update, snapshot }) {
  const project = useProject(ORIGIN);
  const kinds = project && project !== 'error' ? orderKinds(project.kinds) : [];
  const tab = params.kind ?? defaultKind(kinds) ?? 'hierarchy';
  const kind = kinds.find((k) => k.name === tab);
  const fetches = kind && (listsAll(kind) || params.q);
  const read = useLoad(kind && fetches ? `items:${kind.name}:${params.q}` : null, () => loadItems(ORIGIN, kind?.name ?? '', params.q));
  const items = kind && fetches ? (read ?? 'loading') : null;
  if (project === null) return html`<div class="message loading">Loading…</div>`;
  if (project === 'error') return html`<div class="message">Could not load the project configuration.</div>`;
  const tabs = [
    ...kinds.map((k) => /** @type {[string, string]} */ ([k.name, k.name.charAt(0).toUpperCase() + k.name.slice(1)])),
    ['hierarchy', 'Hierarchy'],
    ['namespaces', 'Namespaces'],
  ];
  const search = (/** @type {Event} */ e) => {
    e.preventDefault();
    update({ q: String(new FormData(/** @type {HTMLFormElement} */ (e.currentTarget)).get('q') ?? '').trim() });
  };
  const list = items && typeof items === 'object' && 'items' in items ? capItems(items.items) : null;
  return html`<div class="project detail">
    <nav class="tabs wrap">${tabs.map(
      ([t, label]) => html`<${Go} key=${t} class=${tab === t ? 'on' : ''} to=${{ kind: t, q: '' }}>${label}</${Go}>`,
    )}</nav>
    ${
      kind &&
      html`<div class="tools muted">
      <span>${kind.scope} items${kind.source ? html` from <span class="mono">${kind.source}</span>` : ''} · linked through ${kind.link_namespaces.join(', ') || 'no namespace'}</span>
      <form class="search" onSubmit=${search}><input name="q" type="search" value=${params.q} placeholder=${`Search ${kind.name}`} />
        <button type="submit">Search</button></form></div>
      ${!fetches && html`<p class="muted">Issue-scoped items are many; search for one, or open it from its issue.</p>`}
      ${items === 'loading' && html`<p class="muted loading">Loading…</p>`}
      ${items && typeof items === 'object' && 'error' in items && html`<p class="muted">Could not load the items: ${items.error}</p>`}
      ${
        list &&
        html`<p class="muted">${list.total} item${list.total === 1 ? '' : 's'}${list.total > list.shown.length ? `, first ${list.shown.length} shown` : ''}</p>
        ${list.shown.map((i) => html`<${ItemRow} key=${i.qualified_id} item=${i} />`)}`
      }`
    }
    ${
      tab === 'hierarchy' &&
      html`<table class="ref"><thead><tr><th>Level</th><th>Types</th></tr></thead><tbody>
      ${hierarchyLevels(snapshot.hierarchy).map(
        (l) => html`<tr key=${l.level}><td>${l.level}</td>
        <td class="mono">${l.types.map((t) => (l.strategic.includes(t) ? `${t} (strategic)` : t)).join(', ')}</td></tr>`,
      )}</tbody></table>`
    }
    ${
      tab === 'namespaces' &&
      html`<table class="ref"><thead><tr><th>Namespace</th><th>Description</th><th>Links</th></tr></thead><tbody>
      ${Object.entries(project.namespaces)
        .sort(([a], [b]) => a.localeCompare(b))
        .map(
          ([name, ns]) => html`<tr key=${name}>
        <td class="mono">${name}${ns.unique ? ' (unique)' : ''}</td><td>${ns.description}</td>
        <td class="mono">${kinds
          .filter((k) => k.link_namespaces.includes(name))
          .map((k) => k.name)
          .join(', ')}</td></tr>`,
        )}</tbody></table>`
    }
  </div>`;
}
