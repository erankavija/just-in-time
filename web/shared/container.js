// Container-in-time view model (screen 2): one container's descendants as
// bars on a zoomable clock, with dependency lines and the selected issue's times.

import { artifactsUnder } from './documents.js';
import { NARROW } from './params.js';
import { containerRows, formatDuration, ms, timeTicks } from './time.js';

/** @typedef {import('./api.js').Snapshot} Snapshot */
/** @typedef {import('./params.js').Params} Params */
/** @typedef {import('./time.js').IssueRecord} IssueRecord */

export const ROW_HEIGHT = 30;
export const DETAIL_WIDTH = 380;
/** Narrowest bar area; a narrow view scrolls sideways instead. */
const MIN_PLOT = 600;
export const MIN_BAR = 6;
/** Bars at least this wide carry their label inside. */
const LABEL_INSIDE = 280;
/** Width, in px, an end mark takes beside or inside a bar. */
const CUE_ROOM = 16;

/** Px kept clear of the visible span's edges. */
const CUE_INSET = 2;

/**
 * Where a bar's end mark goes so it is seen: after the bar when there is room;
 * inside its visible end when the bar reaches the edge of what shows and
 * enough of it shows; before its visible start when only a sliver shows;
 * nowhere when no part of it shows. `seen` is the plot's span the viewer can
 * see, in plot px: its scroll position to its client width, a scrollbar
 * excluded. `cueAt` is the anchor, in px from the bar's left edge; with the
 * mark inside, `labelEnd` is where the bar's label must stop to leave it clear.
 * @param {number} left @param {number} width @param {{from: number, to: number}} seen
 * @returns {{cue: 'after'|'inside'|'before'|'none', cueAt: number, labelEnd: number}}
 */
export function cuePlace(left, width, seen) {
  const right = seen.to - CUE_INSET;
  const start = Math.max(left, seen.from);
  const end = Math.min(left + width, right);
  if (end <= start) return { cue: 'none', cueAt: 0, labelEnd: width };
  if (left + width + CUE_ROOM <= right) return { cue: 'after', cueAt: width, labelEnd: width };
  if (end - start >= CUE_ROOM) return { cue: 'inside', cueAt: end - left, labelEnd: end - left - CUE_ROOM - CUE_INSET };
  return { cue: 'before', cueAt: start - left, labelEnd: width };
}

/**
 * The node `id` names: a full id, or an id a read named, by the full id the
 * server resolved it to.
 * @param {Snapshot} snapshot
 * @param {string|null} id
 */
export function findIssue(snapshot, id) {
  if (!id) return null;
  return snapshot.byId.get(snapshot.named.get(id) ?? id) ?? null;
}

/**
 * @param {Snapshot} snapshot
 * @param {Params} params
 * @param {{width: number, height: number}} available  The view's area.
 */
export function prepareContainer(snapshot, params, available) {
  const narrow = available.width < NARROW;
  const plot = { width: Math.max((narrow ? available.width : available.width - DETAIL_WIDTH) - 40, MIN_PLOT) };
  const container = findIssue(snapshot, params.id);
  if (!container) return null;
  const now = snapshot.loadedAt;
  const { rows, edges } = containerRows(container.id, snapshot.issues, snapshot.byId, now);
  const closedAt = ms(snapshot.records.get(container.id)?.done_at);
  const starts = rows.map((r) => r.start);
  const ends = [...rows.map((r) => r.end), ...(closedAt ? [closedAt] : [])];
  const lo = starts.length ? Math.min(...starts) : now - 1;
  const hi = ends.length ? Math.max(...ends) : now;
  const pad = Math.max((hi - lo) * 0.02, 60_000);
  const full = { start: lo - pad, end: hi + pad };
  const range = { start: params.from ?? full.start, end: params.to ?? full.end };
  const x = (/** @type {number} */ t) => ((t - range.start) / Math.max(range.end - range.start, 1)) * plot.width;
  const bars = rows.map((r, i) => {
    const left = x(r.start);
    const width = Math.max(MIN_BAR, x(r.end) - left);
    return {
      ...r,
      y: i * ROW_HEIGHT,
      left,
      width,
      inside: width >= LABEL_INSIDE,
      labelLeft: left + width < plot.width * 0.6,
      gateXs: r.gates.map((g) => ({ key: g.key, x: x(g.at) })),
    };
  });
  const at = new Map(bars.map((b) => [b.rec.id, b]));
  const sel = findIssue(snapshot, params.sel);
  return {
    container,
    tab: params.tab ?? defaultTab(snapshot, container.id),
    overview: issueDetail(snapshot, container.id),
    record: snapshot.records.get(container.id) ?? null,
    range,
    full,
    plotWidth: plot.width,
    zoomed: params.from !== null || params.to !== null,
    ticks: timeTicks(range, plot.width).map((t) => ({ ...t, x: x(t.at) })),
    bars,
    /** The styles of the bars and markers inside the plotted range, for the legend. */
    styles: bars.filter((b) => b.left + b.width >= 0 && b.left <= plot.width).map((b) => b.style),
    height: bars.length * ROW_HEIGHT,
    closedX: closedAt ? x(closedAt) : null,
    edges: edges.map((e) => {
      const a = /** @type {typeof bars[number]} */ (at.get(e.from));
      const b = /** @type {typeof bars[number]} */ (at.get(e.to));
      return {
        ...e,
        selected: sel !== null && (e.from === sel.id || e.to === sel.id),
        path: curve(a.left + a.width, a.y + ROW_HEIGHT / 2, b.left, b.y + ROW_HEIGHT / 2),
      };
    }),
    sel: sel?.id ?? null,
  };
}

/** @typedef {NonNullable<ReturnType<typeof prepareContainer>>} ContainerView */

/**
 * A container opens on its artifacts when it or an issue under it has
 * documents, and on its own overview otherwise.
 * @param {Snapshot} snapshot
 * @param {string} containerId
 * @returns {'artifacts'|'overview'}
 */
export const defaultTab = (snapshot, containerId) => (artifactsUnder(snapshot, containerId).length > 0 ? 'artifacts' : 'overview');

/** @param {number} x1 @param {number} y1 @param {number} x2 @param {number} y2 */
function curve(x1, y1, x2, y2) {
  const c = Math.max(14, (x2 - x1) / 2);
  return `M${x1},${y1} C${x1 + c},${y1} ${x2 - c},${y2} ${x2},${y2}`;
}

/**
 * The selected issue's record, life events, dependencies, and dependents.
 * @param {Snapshot} snapshot  Holding the issue's record and its `around` graph.
 * @param {string} id
 */
export function issueDetail(snapshot, id) {
  const rec = snapshot.records.get(id);
  if (!rec) return null;
  const ready = ms(rec.first_ready_at);
  const claimed = ms(rec.claimed_at);
  const done = ms(rec.done_at);
  const events = [
    { at: ms(rec.created_at), text: 'created' },
    { at: ready, text: 'ready' },
    { at: claimed, text: claimed && ready ? `claimed, after ${formatDuration(claimed - ready)} waiting` : 'claimed' },
    ...Object.entries(rec.gates_status ?? {}).map(([key, g]) => ({ at: ms(g.updated_at), text: `gate ${key} ${g.status}` })),
    { at: done, text: done && claimed ? `done, ${formatDuration(done - claimed)} after claim` : 'done' },
  ]
    .filter((e) => e.at !== null)
    .sort((a, b) => /** @type {number} */ (a.at) - /** @type {number} */ (b.at));
  const summary = (/** @type {string} */ depId) => {
    const r = snapshot.records.get(depId);
    const n = snapshot.byId.get(depId);
    return {
      id: depId,
      short_id: n?.short_id ?? r?.short_id ?? depId,
      title: r?.title ?? n?.label ?? '',
      state: r?.state ?? n?.state ?? '',
    };
  };
  return {
    rec,
    type: snapshot.byId.get(id)?.type ?? null,
    events: /** @type {{at: number, text: string}[]} */ (events),
    dependsOn: rec.dependencies.map((d) => summary(d.id)),
    unblocks: snapshot.graph.edges.filter((e) => e.to === id).map((e) => summary(e.from)),
  };
}
