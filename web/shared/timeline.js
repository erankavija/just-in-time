// Timeline view model (screen 1): weekly completions over the whole history,
// one lane per container in the selected range, and the "Now" column.

import { chooseLevel, containerAt, containerLevels, coverage, defaultLevel, isOpenState } from './model.js';
import { levelTones } from './openwork.js';
import { NARROW } from './params.js';
import { counted } from './plural.js';
import { styleOf } from './states.js';
import { buildLanes, DAY, dayStart, timeTicks, weeklyCompletions } from './time.js';

/** @typedef {import('./api.js').Snapshot} Snapshot */
/** @typedef {import('./params.js').Params} Params */
/** @typedef {import('./model.js').GraphNode} GraphNode */

/** Not-started containers listed open under their heading; a longer list starts collapsed. */
export const NOT_STARTED_OPEN = 10;
/** Default range: the last 25 weeks. */
const DEFAULT_SPAN = 175 * DAY;
/** Width of the "Now" column; height of one of its cards and section headers, px. */
export const NOW_WIDTH = 320;
/** Lane label column and narrowest lane track, px; a narrow view scrolls the lanes sideways. The track fills the rest; its estimated width spaces the ticks. */
const LABEL_WIDTH = 260;
export const MIN_TRACK = 560;
const LABEL_WIDTH_NARROW = 150;
export const NOW_CARD = 60;
const NOW_HEADER = 30;

const SECTIONS = [
  { key: 'in_progress', label: 'In progress', has: (/** @type {GraphNode} */ n) => n.state === 'in_progress' },
  { key: 'gated', label: 'Gated', has: (/** @type {GraphNode} */ n) => n.state === 'gated' },
  { key: 'ready', label: 'Ready', has: (/** @type {GraphNode} */ n) => n.state === 'ready' && !n.blocked },
  {
    key: 'waiting',
    label: 'Waiting on dependencies',
    has: (/** @type {GraphNode} */ n) => n.state === 'backlog' || (n.state === 'ready' && n.blocked),
  },
];

/** The range `params` selects, the last `DEFAULT_SPAN` by default. @param {Params} params @param {number} now */
export const timelineRange = (params, now) => ({ start: params.from ?? dayStart(now - DEFAULT_SPAN), end: params.to ?? now });

/**
 * @param {Snapshot} snapshot  The open graph with the records closed in the range.
 * @param {{day: string, count: number}[]} days  Completions per UTC day.
 * @param {Params} params
 * @param {{width: number, height: number}} available  The view's area.
 */
export function prepareTimeline(snapshot, days, params, available) {
  const now = snapshot.loadedAt;
  const { byId, hierarchy } = snapshot;
  const weeks = weeklyCompletions(days, now);
  const range = timelineRange(params, now);
  const history = { start: weeks[0]?.start ?? range.start, end: now };
  const levels = containerLevels(hierarchy);
  const open = snapshot.graph.nodes.filter((n) => isOpenState(n.state));
  const covered = coverage(open, byId, hierarchy);
  const fallback = defaultLevel(covered);
  const level = chooseLevel(levels, params.level, fallback);
  const lanes =
    level === null ? { lanes: [], notStarted: [], ungrouped: null } : buildLanes(snapshot.issues, open, byId, hierarchy, level, range);
  const sections = SECTIONS.map((s) => ({ ...s, issues: open.filter(s.has) })).filter((s) => s.issues.length);
  const fits = sections.length * NOW_HEADER + open.length * NOW_CARD <= available.height - 60;
  const narrow = available.width < NARROW;
  const main = (narrow ? available.width : available.width - NOW_WIDTH) - 40;
  const label = narrow ? LABEL_WIDTH_NARROW : LABEL_WIDTH;
  const track = Math.max(main - label, MIN_TRACK);
  /** @param {{start: number, end: number}} r @param {number} width */
  const ticks = (r, width) => timeTicks(r, width, 70).map((t) => ({ ...t, pct: pct(t.at, r) }));
  return {
    narrow,
    labelWidth: label,
    trackWidth: track,
    historyTicks: ticks(history, main),
    rangeTicks: ticks(range, track),
    weeks,
    range,
    history,
    levels,
    level,
    defaultLevel: fallback,
    coverage: covered,
    ...lanes,
    notStartedSummary: `${counted(lanes.notStarted.length, 'container')}, ${counted(
      lanes.notStarted.reduce((n, l) => n + l.open, 0),
      'open issue',
    )}`,
    tones: levelTones(hierarchy),
    openCount: open.length,
    total: snapshot.total,
    /** The state style of each open issue the Now column shows, for its legend. */
    nowStyles: open.map((n) => styleOf(n.state, n.blocked)),
    now: sections.map((s) => ({
      key: s.key,
      label: s.label,
      count: s.issues.length,
      // Without a container level there is nothing to group by, so the cards stay.
      cards: fits || level === null ? s.issues : [],
      groups: fits || level === null ? [] : countByContainer(s.issues, level, snapshot),
    })),
  };
}

/** @typedef {ReturnType<typeof prepareTimeline>} TimelineView */

/**
 * Open issues counted per container at `level`, largest first, Ungrouped last.
 * @param {GraphNode[]} issues
 * @param {number} level
 * @param {Snapshot} snapshot
 */
function countByContainer(issues, level, snapshot) {
  const counts = issues.reduce(
    (acc, n) => {
      const c = containerAt(n, level, snapshot.byId, snapshot.hierarchy.types);
      const key = c?.id ?? null;
      acc.set(key, { container: c, count: (acc.get(key)?.count ?? 0) + 1 });
      return acc;
    },
    /** @type {Map<string|null, {container: GraphNode|null, count: number}>} */ (new Map()),
  );
  return [...counts.values()].sort((a, b) => Number(a.container === null) - Number(b.container === null) || b.count - a.count);
}

/**
 * Horizontal position of `t` within `range`, as a percentage.
 * @param {number} t
 * @param {{start: number, end: number}} range
 */
export const pct = (t, range) => ((t - range.start) / Math.max(range.end - range.start, 1)) * 100;

/** Height in px of a day mark for `count` closures. @param {number} count */
export const markHeight = (count) => Math.round(3 + Math.min(14, Math.sqrt(count) * 2));
