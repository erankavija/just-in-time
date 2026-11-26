// Feed: the newest events of the log, filtered, folded, and grouped by day,
// each row linking to its issue. Reads `/api/events` pages backwards to the
// URL's depth (once wider for a sparse filter); each change signal on
// `/api/events/stream` re-reads the head.

import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import htm from 'htm';
import { errorText, loadEvents } from '../shared/api.js';
import { actorOf, byDay, detail, facets, foldRows, marker, selectEvents } from '../shared/feed.js';
import { FEED_HIDDEN, FEED_PAGE } from '../shared/params.js';
import { cardRoute } from '../shared/routes.js';
import { FeedFilters } from './feed-filters.js';

const html = htm.bind(h);

/** @typedef {import('../shared/feed.js').JitEvent} JitEvent */
/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {{events: JitEvent[], next: number|null|undefined, error?: string}} Log */

/** The log read so far, per API origin: newest first, `next` undefined before the first read. */
const logs = new Map();
/** Rows a filter should fill before the feed stops widening, and the one wider read it may make. */
const SCREEN = 40;
const WIDE = 1000;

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
  // An active filter that matches less than a screenful widens the read once, to WIDE events; Load older goes further.
  const filtered = Boolean(params.eissue || params.econt || params.egate || params.eactor) || [...params.ehide].join(',') !== FEED_HIDDEN;
  const sparse = filtered && selectEvents(logs.get(params.api)?.events ?? [], params, snapshot).length < SCREEN;
  const log = useLog(params.api, sparse ? Math.max(params.edepth, WIDE) : params.edepth);
  const shown = selectEvents(log.events, params, snapshot);
  const choices = facets(log.events);
  const containers = snapshot.graph.nodes.filter((n) => n.children.length).sort((a, b) => a.label.localeCompare(b.label));
  const status = filtered ? `${shown.length} matches in the last ${log.events.length} events` : `${log.events.length} events`;
  return html`<div class="feed">
    <${FeedFilters} params=${params} update=${update} choices=${choices} containers=${containers} status=${status} />
    ${log.error && html`<div class="notice">Could not read the event log: ${log.error}</div>`}
    ${byDay(foldRows(shown)).map((d) => html`<section key=${d.day}><h4 class="day">${d.day}</h4>
      ${d.rows.map((row) => html`<${FeedRow} key=${row.events[0].id} row=${row} snapshot=${snapshot} update=${update} />`)}</section>`)}
    <div class="more muted">${status}${log.next === null ? html` · start of the log` : html` · <button type="button" class="older"
      onClick=${() => update({ edepth: Math.max(params.edepth, log.events.length) + FEED_PAGE })}>Load older</button>`}</div>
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
    <span class="fsub muted">${[e.issue_id ? detail(row) : '', actor].filter(Boolean).join(' · ')}</span>
  </a>`;
}
