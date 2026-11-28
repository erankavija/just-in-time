// Feed: the newest events of the log, filtered, folded, and grouped by day,
// each row linking to its issue. Reads `/api/events` pages backwards to the
// URL's depth (once wider for a sparse filter); each change signal on
// `/api/events/stream` re-reads the head.

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { errorText, loadEvents, ORIGIN } from '../shared/api.js';
import { actorOf, byDay, detail, facets, feedFiltered, feedSummary, foldRows, marker, selectEvents } from '../shared/feed.js';
import { FEED_PAGE } from '../shared/params.js';
import { cardRoute } from '../shared/routes.js';
import { FeedFilters } from './feed-filters.js';
import { Go } from './go.js';
import { loadGeneration } from './load.js';
import { StateLegend } from './state-view.js';

const html = htm.bind(h);

/** @typedef {import('../shared/feed.js').JitEvent} JitEvent */
/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {import('../shared/model.js').GraphNode} GraphNode */
/** @typedef {{events: JitEvent[], next: number|null|undefined, nodes: Map<string, GraphNode>, error?: string}} Log */

/** The log read so far, per API origin: newest first, `next` undefined before the first read, with the nodes its pages named. */
const logs = /** @type {Map<string, Log & {generation: number}>} */ (new Map());
/** The origin's log since the last Refresh. @param {string} api @returns {Log|undefined} */
const cachedLog = (api) => {
  const log = logs.get(api);
  return log?.generation === loadGeneration() ? log : undefined;
};
/** Rows a filter should fill before the feed stops widening, and the one wider read it may make. */
const SCREEN = 40;
const WIDE = 1000;

/** The origin's log, read to at least `depth` events, kept live; Refresh starts it over. @param {string} api @param {number} depth */
function useLog(api, depth) {
  const generation = loadGeneration();
  const [, rerender] = useState(0);
  // Bumped when a head read restarts the log, so the page loop reads it back to the depth.
  const [restarts, restart] = useState(0);
  const log = cachedLog(api) ?? /** @type {Log} */ ({ events: [], next: undefined, nodes: new Map() });
  // A response that arrives after its effect ended, or after a Refresh, is dropped.
  const save = (/** @type {{live: boolean}} */ run, /** @type {Log} */ next) => {
    if (!run.live || generation !== loadGeneration()) return;
    logs.set(api, { ...next, generation });
    rerender((n) => n + 1);
  };
  useEffect(() => {
    const run = { live: true };
    (async () => {
      for (;;) {
        const current = cachedLog(api) ?? log;
        if (!run.live || generation !== loadGeneration() || current.events.length >= depth || current.next === null) return;
        // The server caps a page; the loop reads on until the depth.
        const page = await loadEvents(api, depth - current.events.length, current.next ?? null);
        // Append only to the log the page continues; a head read may have restarted it meanwhile.
        const latest = cachedLog(api) ?? log;
        if (latest.next !== current.next) continue;
        save(run, { ...latest, events: [...latest.events, ...page.events], next: page.next, nodes: withNodes(latest.nodes, page.nodes) });
      }
    })().catch((e) => save(run, { ...(cachedLog(api) ?? log), error: errorText(e) }));
    return () => {
      run.live = false;
    };
  }, [api, generation, depth, restarts]);
  useEffect(() => {
    const run = { live: true };
    // Only the latest head read applies: an earlier one that settles later carries older events.
    let heads = 0;
    // Prepend the events newer than the log's head: on each change signal, and
    // on opening the feed, since the stream does not replay what it missed.
    const readHead = async () => {
      const read = ++heads;
      const page = await loadEvents(api, 100).catch(() => null);
      if (read !== heads || !page) return;
      const current = cachedLog(api);
      // Before the first page lands, the head page starts the log; the page loop then reads on from it.
      if (!current || current.next === undefined)
        return save(run, { events: page.events, next: page.next, nodes: withNodes(new Map(), page.nodes) });
      const seen = page.events.findIndex((e) => e.id === current.events[0]?.id);
      // More new events than one head page: start over from the new end.
      const nodes = withNodes(current.nodes, page.nodes);
      if (seen === -1 && current.events.length) {
        save(run, { events: page.events, next: page.next, nodes });
        restart((n) => n + 1);
      } else save(run, { ...current, nodes, events: [...page.events.slice(0, seen === -1 ? undefined : seen), ...current.events] });
    };
    readHead();
    const source = new EventSource(`${api}/api/events/stream`);
    source.addEventListener('change', readHead);
    return () => {
      run.live = false;
      source.close();
    };
  }, [api, generation]);
  return log;
}

/** `known` with `nodes` added or refreshed. @param {Map<string, GraphNode>} known @param {GraphNode[]} nodes */
const withNodes = (known, nodes) => new Map([...known, ...nodes.map((n) => /** @type {[string, GraphNode]} */ ([n.id, n]))]);

/** @param {{snapshot: import('../shared/api.js').Snapshot, params: Params, update: (p: Partial<Params>) => void}} props */
export function FeedView({ snapshot, params, update }) {
  // An active filter that matches less than a screenful widens the read once, to WIDE events; Load older goes further.
  const filtered = feedFiltered(params);
  const cached = cachedLog(ORIGIN);
  const sparse = filtered && selectEvents(cached?.events ?? [], params, cached?.nodes ?? new Map()).length < SCREEN;
  const log = useLog(ORIGIN, sparse ? Math.max(params.edepth, WIDE) : params.edepth);
  const shown = selectEvents(log.events, params, log.nodes);
  const choices = facets(log.events);
  const known = withNodes(log.nodes, snapshot.graph.nodes);
  const containers = [...known.values()].filter((n) => n.children.length).sort((a, b) => a.label.localeCompare(b.label));
  const status = feedSummary(shown.length, log.events.length, filtered);
  return html`<div class="feed">
    <${FeedFilters} params=${params} update=${update} choices=${choices} containers=${containers} status=${status} />
    <${StateLegend} styles=${foldRows(shown).flatMap((row) => marker(row).style ?? [])} />
    ${log.error && html`<div class="notice">Could not read the event log: ${log.error}</div>`}
    ${byDay(foldRows(shown)).map(
      (d) => html`<section key=${d.day}><h4 class="day">${d.day}</h4>
      ${d.rows.map((row) => html`<${FeedRow} key=${row.events[0].id} row=${row} nodes=${log.nodes} />`)}</section>`,
    )}
    <div class="more muted">${status}${
      log.next === null
        ? html` · start of the log`
        : html` · <button type="button" class="older"
      onClick=${() => update({ edepth: Math.max(params.edepth, log.events.length) + FEED_PAGE })}>Load older</button>`
    }</div>
  </div>`;
}

/** @param {{row: import('../shared/feed.js').Row, nodes: Map<string, GraphNode>}} props */
function FeedRow({ row, nodes }) {
  const e = row.events[0];
  const rec = e.issue_id ? nodes.get(e.issue_id) : undefined;
  const mark = marker(row);
  const time = new Date(e.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  const actor = actorOf(e);
  const body = html`
    <span class="t mono muted">${time}</span><span class=${`mark ${mark.tone}`}>${mark.label}</span>
    <span class="sid mono">${rec?.short_id ?? e.issue_id?.slice(0, 8) ?? ''}</span>
    <span class="title">${rec?.label ?? e.title ?? (e.issue_id ? 'a deleted issue' : detail(row))}</span>
    <span class="fsub muted">${[e.issue_id ? detail(row) : '', actor].filter(Boolean).join(' · ')}</span>`;
  return rec ? html`<${Go} class="frow" to=${cardRoute.now(rec)}>${body}<//>` : html`<div class="frow">${body}</div>`;
}
