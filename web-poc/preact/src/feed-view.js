// Feed: the newest events of the log, filtered, folded, and grouped by day,
// each row linking to its issue. Reads `/api/events` pages backwards to the
// URL's depth; each change signal on `/api/events/stream` re-reads the head.

import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import htm from 'htm';
import { errorText, loadEvents } from '../shared/api.js';
import { actorOf, byDay, detail, facets, foldRows, marker, selectEvents } from '../shared/feed.js';
import { FEED_PAGE } from '../shared/params.js';
import { cardRoute } from '../shared/routes.js';

const html = htm.bind(h);

/** @typedef {import('../shared/feed.js').JitEvent} JitEvent */
/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {{events: JitEvent[], next: number|null|undefined, error?: string}} Log */

/** The log read so far, per API origin: newest first, `next` undefined before the first read. */
const logs = new Map();

/** The origin's log, read to at least `depth` events, kept live. @param {string} api @param {number} depth */
function useLog(api, depth) {
  const [log, setLog] = useState(/** @type {Log} */ (logs.get(api) ?? { events: [], next: undefined }));
  const save = (/** @type {Log} */ next) => setLog(logs.set(api, next).get(api));
  useEffect(() => {
    let live = true;
    (async () => {
      let current = logs.get(api) ?? log;
      while (live && current.events.length < depth && current.next !== null) {
        const page = await loadEvents(api, Math.min(500, depth - current.events.length), current.next ?? null);
        current = { events: [...current.events, ...page.events], next: page.next };
        save(current);
      }
    })().catch((e) => live && save({ ...(logs.get(api) ?? log), error: errorText(e) }));
    return () => {
      live = false;
    };
  }, [api, depth]);
  useEffect(() => {
    const source = new EventSource(`${api}/api/events/stream`);
    source.addEventListener('change', async () => {
      const page = await loadEvents(api, 100).catch(() => null);
      const current = logs.get(api);
      if (!page || !current) return;
      const seen = page.events.findIndex((e) => e.id === current.events[0]?.id);
      // More new events than one head page: start over from the new end.
      save(seen === -1 && current.events.length ? { events: page.events, next: page.next } : { ...current, events: [...page.events.slice(0, seen === -1 ? undefined : seen), ...current.events] });
    });
    return () => source.close();
  }, [api]);
  return log;
}

/** @param {{snapshot: import('../shared/api.js').Snapshot, params: Params, update: (p: Partial<Params>) => void}} props */
export function FeedView({ snapshot, params, update }) {
  const log = useLog(params.api, params.edepth);
  const shown = selectEvents(log.events, params, snapshot);
  const choices = facets(log.events);
  const containers = snapshot.graph.nodes.filter((n) => n.children.length).sort((a, b) => a.label.localeCompare(b.label));
  /** @param {keyof Params} key @param {string[]} values @param {string} all */
  const pick = (key, values, all) => html`<select aria-label=${all} onChange=${(/** @type {Event} */ e) => update({ [key]: /** @type {HTMLSelectElement} */ (e.target).value || null })}>
      <option value="" selected=${!params[key]}>${all}</option>
      ${values.map((v) => html`<option key=${v} value=${v} selected=${params[key] === v}>${v}</option>`)}</select>`;
  const toggle = (/** @type {string} */ type) => {
    const hide = new Set(params.ehide);
    hide.has(type) ? hide.delete(type) : hide.add(type);
    update({ ehide: hide });
  };
  return html`<div class="feed">
    <div class="tools filters">
      <details class="types"><summary>Types · ${choices.types.filter((t) => !params.ehide.has(t)).length}/${choices.types.length}</summary>
        ${choices.types.map((t) => html`<label key=${t}><input type="checkbox" checked=${!params.ehide.has(t)} onChange=${() => toggle(t)} /> ${t}</label>`)}</details>
      <input class="search" type="search" placeholder="Issue id" value=${params.eissue ?? ''} aria-label="Issue id"
        onChange=${(/** @type {Event} */ e) => update({ eissue: /** @type {HTMLInputElement} */ (e.target).value.trim() || null })} />
      <select aria-label="All containers" onChange=${(/** @type {Event} */ e) => update({ econt: /** @type {HTMLSelectElement} */ (e.target).value || null })}>
        <option value="" selected=${!params.econt}>All containers</option>
        ${containers.map((c) => html`<option key=${c.id} value=${c.short_id} selected=${params.econt === c.short_id}>${c.short_id} ${c.type ?? ''} · ${c.label}</option>`)}</select>
      ${pick('egate', choices.gates, 'All gates')}${pick('eactor', choices.actors, 'All actors')}
      <span class="muted">${shown.length} of ${log.events.length} events</span>
    </div>
    ${log.error && html`<div class="notice">Could not read the event log: ${log.error}</div>`}
    ${byDay(foldRows(shown)).map((d) => html`<section key=${d.day}><h4 class="day">${d.day}</h4>
      ${d.rows.map((row) => html`<${FeedRow} key=${row.events[0].id} row=${row} snapshot=${snapshot} update=${update} />`)}</section>`)}
    ${log.next === null ? html`<div class="muted end">Start of the log.</div>`
      : html`<button type="button" class="older" onClick=${() => update({ edepth: params.edepth + FEED_PAGE })}>Load older</button>`}
  </div>`;
}

/** @param {{row: import('../shared/feed.js').Row, snapshot: import('../shared/api.js').Snapshot, update: (p: Partial<Params>) => void}} props */
function FeedRow({ row, snapshot, update }) {
  const e = row.events[0];
  const rec = e.issue_id ? snapshot.records.get(e.issue_id) : undefined;
  const mark = marker(row);
  const time = new Date(e.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  const actor = actorOf(e);
  const open = rec ? (/** @type {Event} */ ev) => {
    ev.preventDefault();
    update(cardRoute.now(rec));
  } : undefined;
  return html`<a class="frow" href=${rec ? `?view=issue&id=${rec.short_id}` : undefined} onClick=${open}>
    <span class="t mono muted">${time}</span><span class=${`mark ${mark.tone}`}>${mark.label}</span>
    <span class="sid mono">${rec?.short_id ?? e.issue_id?.slice(0, 8) ?? ''}</span>
    <span class="title">${rec?.title ?? e.title ?? (e.issue_id ? 'not in the loaded snapshot: Refresh' : detail(row))}</span>
    <span class="sub muted">${[e.issue_id ? detail(row) : '', actor].filter(Boolean).join(' · ')}</span>
  </a>`;
}
