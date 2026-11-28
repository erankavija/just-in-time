// Time model for the timeline and container-in-time views: pure functions over
// issue records, joined by id to graph nodes for hierarchy.

import { ancestry, containerAt, isOpenState } from './model.js';
import { styleOf } from './states.js';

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
 * @property {string|null} [updated_at]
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
const WEEK = 7 * DAY;

/** @param {string|null|undefined} s */
export const ms = (s) => (s ? Date.parse(s) : null);

/** Local midnight at or before `t`. @param {number} t */
export const dayStart = (t) => {
  const d = new Date(t);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
};

/** Local midnight `n` calendar days after the day of `t`; a daylight-saving day is 23 or 25 hours. @param {number} t @param {number} n */
const addDays = (t, n) => {
  const d = new Date(t);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n).getTime();
};

/** `n` local clock hours after `t`; across a daylight-saving change the clock skips or repeats an hour. @param {number} t @param {number} n */
const addHours = (t, n) => {
  const d = new Date(t);
  const at = new Date(d.getFullYear(), d.getMonth(), d.getDate(), d.getHours() + n).getTime();
  return at > t ? at : t + n * HOUR;
};

/** The first local hour after `t` that is a multiple of `n`. @param {number} t @param {number} n */
const nextLocalHour = (t, n) => {
  const d = new Date(t);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate(), (Math.floor(d.getHours() / n) + 1) * n).getTime();
};

/** Local Monday midnight at or before `t`. @param {number} t */
const weekStart = (t) => addDays(t, -((new Date(t).getDay() + 6) % 7));

/** Whole weeks from Monday `from` to Monday `to`; rounding absorbs a daylight-saving hour. @param {number} from @param {number} to */
const weeksBetween = (from, to) => Math.round((to - from) / WEEK);

/**
 * A bar from claim to close; an open issue runs to `now`, and one closed
 * without completing (rejected, archived) ends at its last update. An unclaimed open
 * issue's bar starts when it first became ready, and one never ready has no
 * bar (`unready`, placed at its creation). A closed issue with no claim time
 * starts at `first_ready_at`, then `created_at`, and its start is `inferred`.
 * @param {IssueRecord} rec
 * @param {number} now
 */
export function barSpan(rec, now) {
  const claimed = ms(rec.claimed_at);
  const ready = ms(rec.first_ready_at);
  const created = /** @type {number} */ (ms(rec.created_at));
  const open = isOpenState(rec.state);
  const unready = open && claimed === null && ready === null;
  const start = claimed ?? ready ?? created;
  const end = unready ? start : (ms(rec.done_at) ?? (open ? now : (ms(rec.updated_at) ?? start)));
  return { start, end: Math.max(start, end), inferred: claimed === null && !open, unready };
}

/**
 * Issues completed per week over the whole history, from completions per UTC day.
 * @param {{day: string, count: number}[]} days  Oldest first.
 * @param {number} now
 * @returns {{start: number, count: number}[]}
 */
export function weeklyCompletions(days, now) {
  if (!days.length) return [];
  // A day is a calendar date: its local midnight, so it falls in the local week its label names.
  const at = days.map((d) => {
    const [y, m, dd] = d.day.split('-').map(Number);
    return { t: new Date(y, m - 1, dd).getTime(), count: d.count };
  });
  const first = weekStart(at[0].t);
  const weeks = weeksBetween(first, weekStart(now)) + 1;
  const counts = at.reduce(
    (acc, d) => {
      const i = weeksBetween(first, weekStart(d.t));
      acc[i] = (acc[i] ?? 0) + d.count;
      return acc;
    },
    /** @type {number[]} */ (Array(weeks).fill(0)),
  );
  return counts.map((count, i) => ({ start: addDays(first, 7 * i), count }));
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
    const perDay = recs.reduce(
      (acc, r) => {
        const d = dayStart(/** @type {number} */ (ms(r.done_at)));
        acc.set(d, (acc.get(d) ?? 0) + 1);
        return acc;
      },
      /** @type {Map<number, number>} */ (new Map()),
    );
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

/**
 * @typedef {object} Row
 * @property {IssueRecord} rec
 * @property {number} start
 * @property {number} end
 * @property {boolean} inferred  Whether the start is inferred rather than recorded.
 * @property {boolean} unready  An open issue never ready: a marker at `start`, no bar.
 * @property {import('./states.js').StateStyle} style
 * @property {{key: string, at: number}[]} gates  Passed gates, by time.
 */

/**
 * The descendants of `containerId`, every state, as bars by start time, with
 * the dependency edges between them.
 * @param {string} containerId
 * @param {IssueRecord[]} records
 * @param {Map<string, GraphNode>} byId
 * @param {number} now
 */
export function containerRows(containerId, records, byId, now) {
  const descends = (/** @type {string} */ id) => [...ancestry(byId.get(id), byId)].slice(1).some((n) => n.id === containerId);
  /** @type {Row[]} */
  const rows = records
    .filter((r) => descends(r.id))
    .map((rec) => ({
      rec,
      ...barSpan(rec, now),
      style: styleOf(rec.state, byId.get(rec.id)?.blocked),
      gates: Object.entries(rec.gates_status ?? {})
        .filter(([, g]) => g.status === 'passed' && g.updated_at)
        .map(([key, g]) => ({ key, at: /** @type {number} */ (ms(g.updated_at)) }))
        .sort((a, b) => a.at - b.at),
    }))
    .sort((a, b) => a.start - b.start || a.end - b.end);
  const ids = new Set(rows.map((r) => r.rec.id));
  const edges = rows.flatMap((r) => r.rec.dependencies.filter((d) => ids.has(d.id)).map((d) => ({ from: d.id, to: r.rec.id })));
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
        ? addDays(weekStart(t), 7)
        : step >= DAY
          ? addDays(t, 1)
          : nextLocalHour(t, step / HOUR);
  const first = align(range.start - 1);
  /** @type {number[]} */
  const ats = [];
  const next = (/** @type {number} */ t) =>
    step >= 30 * DAY ? addMonths(t, Math.round(step / (30 * DAY))) : step >= DAY ? addDays(t, step / DAY) : addHours(t, step / HOUR);
  for (let t = first; t <= range.end; t = next(t)) ats.push(t);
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
  if (step >= DAY || (d.getHours() === 0 && d.getMinutes() === 0)) return d.toLocaleString('en', { month: 'short', day: 'numeric' });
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
