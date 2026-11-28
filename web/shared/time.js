// Time model for the timeline and container-in-time views: pure functions over
// issue records, joined by id to graph nodes for hierarchy.

import { containerAt } from './model.js';

/**
 * @typedef {object} IssueRecord
 * @property {string} id
 * @property {string} short_id
 * @property {string} title
 * @property {string} state
 * @property {string} priority
 * @property {string|null} [assignee]
 * @property {string[]} labels
 * @property {string} description
 * @property {string} created_at
 * @property {string|null} [first_ready_at]
 * @property {string|null} [claimed_at]
 * @property {string|null} [done_at]
 * @property {string[]} [gates_required]
 * @property {Record<string, {status: string, updated_at?: string|null, updated_by?: string|null}>} [gates_status]
 * @property {{id: string, short_id: string}[]} dependencies
 * @property {import('./documents.js').DocumentEntry[]} [documents]
 */
/** @typedef {import('./model.js').GraphNode} GraphNode */
/** @typedef {import('./model.js').Hierarchy} Hierarchy */
/** @typedef {{start: number, end: number}} Range */

export const HOUR = 3_600_000;
export const DAY = 24 * HOUR;
export const WEEK = 7 * DAY;

/** @param {string|null|undefined} s */
export const ms = (s) => (s ? Date.parse(s) : null);

/** Local midnight at or before `t`. @param {number} t */
export const dayStart = (t) => {
  const d = new Date(t);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
};

/** Local Monday midnight at or before `t`. @param {number} t */
export const weekStart = (t) => {
  const d = new Date(dayStart(t));
  return d.getTime() - ((d.getDay() + 6) % 7) * DAY;
};

/**
 * A bar from claim to close. Without `claimed_at` it starts at
 * `first_ready_at`, then `created_at`, and the whole bar is `inferred`. An
 * open issue runs to `now`.
 * @param {IssueRecord} rec
 * @param {number} now
 */
export function barSpan(rec, now) {
  const claimed = ms(rec.claimed_at);
  const start = claimed ?? ms(rec.first_ready_at) ?? /** @type {number} */ (ms(rec.created_at));
  const end = ms(rec.done_at) ?? now;
  return { start, end: Math.max(start, end), inferred: claimed === null };
}

/**
 * Issues completed per week over the whole history, from completions per UTC day.
 * @param {{day: string, count: number}[]} days  Oldest first.
 * @param {number} now
 * @returns {{start: number, count: number}[]}
 */
export function weeklyCompletions(days, now) {
  if (!days.length) return [];
  const at = days.map((d) => ({ t: Date.parse(d.day), count: d.count }));
  const first = weekStart(at[0].t);
  const weeks = Math.floor((weekStart(now) - first) / WEEK) + 1;
  const counts = at.reduce((acc, d) => {
    const i = Math.floor((weekStart(d.t) - first) / WEEK);
    acc[i] = (acc[i] ?? 0) + d.count;
    return acc;
  }, /** @type {number[]} */ (Array(weeks).fill(0)));
  return counts.map((count, i) => ({ start: first + i * WEEK, count }));
}

/**
 * @typedef {object} Lane
 * @property {string} key  Container id, or `ungrouped`.
 * @property {GraphNode|null} container
 * @property {number} closed  Members closed in the range.
 * @property {number} open
 * @property {{day: number, count: number}[]} days  Closures per day within the range.
 * @property {number} first  First claim or close of work closed in the range.
 * @property {number} last  Last close in the range.
 */

/**
 * One lane per container at `level` with work closed in `range`, by first
 * activity; containers with open work and nothing closed in the range are
 * `notStarted`. Issues without a container form the last lane.
 * @param {IssueRecord[]} closed  Records; those first completed in `range` count.
 * @param {GraphNode[]} open  Open issues.
 * @param {Map<string, GraphNode>} byId  Every node that places them.
 * @param {Hierarchy} hierarchy
 * @param {number} level
 * @param {Range} range
 */
export function buildLanes(closed, open, byId, hierarchy, level, range) {
  const keyOf = (/** @type {string} */ id) => {
    const node = byId.get(id);
    return node ? (containerAt(node, level, byId, hierarchy.types)?.id ?? 'ungrouped') : null;
  };
  /** @type {Map<string, {closed: IssueRecord[], open: number}>} */
  const lanesOf = new Map();
  const lane = (/** @type {string} */ key) => {
    if (!lanesOf.has(key)) lanesOf.set(key, { closed: [], open: 0 });
    return /** @type {{closed: IssueRecord[], open: number}} */ (lanesOf.get(key));
  };
  const inRange = (/** @type {number|null} */ t) => t !== null && t >= range.start && t <= range.end;
  for (const rec of closed.filter((r) => inRange(ms(r.done_at)))) {
    const key = keyOf(rec.id);
    if (key) lane(key).closed.push(rec);
  }
  for (const node of open) {
    const key = keyOf(node.id);
    if (key) lane(key).open += 1;
  }
  const lanes = [...lanesOf].map(([key, { closed: recs, open: openCount }]) => {
    const perDay = recs.reduce((acc, r) => {
      const d = dayStart(/** @type {number} */ (ms(r.done_at)));
      acc.set(d, (acc.get(d) ?? 0) + 1);
      return acc;
    }, /** @type {Map<number, number>} */ (new Map()));
    const starts = recs.map((r) => ms(r.claimed_at) ?? /** @type {number} */ (ms(r.done_at)));
    return /** @type {Lane} */ ({
      key,
      container: byId.get(key) ?? null,
      closed: recs.length,
      open: openCount,
      days: [...perDay].map(([day, count]) => ({ day, count })).sort((a, b) => a.day - b.day),
      first: Math.max(range.start, Math.min(...starts)),
      last: Math.max(...recs.map((r) => /** @type {number} */ (ms(r.done_at)))),
    });
  });
  const grouped = lanes.filter((l) => l.container);
  return {
    lanes: grouped.filter((l) => l.days.length).sort((a, b) => a.first - b.first),
    notStarted: grouped.filter((l) => !l.days.length && l.open).sort((a, b) => b.open - a.open),
    ungrouped: lanes.find((l) => !l.container) ?? null,
  };
}

/** @param {string} state */
export const isOpenState = (state) => ['backlog', 'ready', 'in_progress', 'gated'].includes(state);

/**
 * @typedef {object} Row
 * @property {IssueRecord} rec
 * @property {number} start
 * @property {number} end
 * @property {boolean} inferred
 * @property {boolean} open
 * @property {{key: string, at: number}[]} gates  Passed gates, by time.
 */

/**
 * The descendants of `containerId` that were worked or are open, as bars by
 * start time, with the dependency edges between them.
 * @param {string} containerId
 * @param {IssueRecord[]} records
 * @param {Map<string, GraphNode>} byId
 * @param {number} now
 */
export function containerRows(containerId, records, byId, now) {
  const descends = (/** @type {string} */ id) => {
    /** @type {Set<string>} */
    const seen = new Set();
    let parent = byId.get(id)?.parent ?? null;
    while (parent && !seen.has(parent)) {
      if (parent === containerId) return true;
      seen.add(parent);
      parent = byId.get(parent)?.parent ?? null;
    }
    return false;
  };
  /** @type {Row[]} */
  const rows = records
    .filter((r) => (r.state === 'done' || isOpenState(r.state)) && descends(r.id))
    .map((rec) => ({
      rec,
      ...barSpan(rec, now),
      open: isOpenState(rec.state),
      gates: Object.entries(rec.gates_status ?? {})
        .filter(([, g]) => g.status === 'passed' && g.updated_at)
        .map(([key, g]) => ({ key, at: /** @type {number} */ (ms(g.updated_at)) }))
        .sort((a, b) => a.at - b.at),
    }))
    .sort((a, b) => a.start - b.start || a.end - b.end);
  const ids = new Set(rows.map((r) => r.rec.id));
  const edges = rows.flatMap((r) =>
    r.rec.dependencies.filter((d) => ids.has(d.id)).map((d) => ({ from: d.id, to: r.rec.id })),
  );
  return { rows, edges };
}

/** Tick steps, finest first. */
const STEPS = [HOUR, 3 * HOUR, 6 * HOUR, 12 * HOUR, DAY, 2 * DAY, WEEK, 2 * WEEK, 30 * DAY, 91 * DAY];

/**
 * Axis ticks at a step that leaves at least `minGap` px between labels.
 * @param {Range} range
 * @param {number} width
 * @param {number} [minGap]
 * @returns {{at: number, label: string}[]}
 */
export function timeTicks(range, width, minGap = 80) {
  const span = Math.max(range.end - range.start, 1);
  const step = STEPS.find((s) => (s / span) * width >= minGap) ?? STEPS[STEPS.length - 1];
  const align = (/** @type {number} */ t) =>
    step >= 30 * DAY
      ? new Date(new Date(t).getFullYear(), new Date(t).getMonth() + 1, 1).getTime()
      : step >= WEEK
        ? weekStart(t) + WEEK
        : step >= DAY
          ? dayStart(t) + DAY
          : Math.ceil(t / step) * step;
  const first = align(range.start - 1);
  /** @type {number[]} */
  const ats = [];
  for (let t = first; t <= range.end; t = step >= 30 * DAY ? addMonths(t, Math.round(step / (30 * DAY))) : t + step)
    ats.push(t);
  return ats.map((at) => ({ at, label: tickLabel(at, step) }));
}

/** @param {number} t @param {number} months */
const addMonths = (t, months) => {
  const d = new Date(t);
  return new Date(d.getFullYear(), d.getMonth() + months, 1).getTime();
};

/** @param {number} t @param {number} step */
function tickLabel(t, step) {
  const d = new Date(t);
  if (step >= 30 * DAY) return d.toLocaleString('en', { month: 'short', year: '2-digit' });
  if (step >= DAY || (d.getHours() === 0 && d.getMinutes() === 0))
    return d.toLocaleString('en', { month: 'short', day: 'numeric' });
  return d.toLocaleString('en', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });
}

/** Short absolute time. @param {number} t */
export const formatTime = (t) =>
  new Date(t).toLocaleString('en', { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });

/** Short duration. @param {number} d */
export function formatDuration(d) {
  if (d < 60_000) return `${Math.round(d / 1000)} s`;
  const minutes = Math.round(d / 60_000);
  if (minutes < 60) return `${minutes} min`;
  const hours = Math.floor(minutes / 60);
  if (hours < 48) return `${hours} h ${minutes % 60} min`;
  return `${Math.floor(hours / 24)} d ${hours % 24} h`;
}
