// The Feed: a selected, folded tail of the event log, in days of rows. Pure:
// events (newest first) and the graph nodes their pages carry in, rows out.
// Event types are the engine's closed vocabulary.

import { ancestry } from './model.js';
import { FEED_HIDDEN, FEED_PAGE } from './params.js';
import { STATE_LABEL, styleClass, styleOf } from './states.js';
import { ms } from './time.js';

/**
 * @typedef {{id: string, timestamp: string, type: string, issue_id?: string, [field: string]: any}} JitEvent
 * @typedef {{events: JitEvent[], fields: string[]}} Row  One event, a run of one issue's updates, or an event with the state change written with it.
 * @typedef {{day: string, rows: Row[]}} Day
 */

/** Who an event names as its actor, if anyone. @param {JitEvent} e @returns {string|null} */
export const actorOf = (e) => e.updated_by ?? e.assignee ?? null;

/**
 * Events `params` selects: shown types, and the issue, container, gate, and
 * actor filters. A container matches itself and every issue under it.
 * @param {JitEvent[]} events
 * @param {import('./params.js').Params} params
 * @param {Map<string, import('./model.js').GraphNode>} byId  The events' issues and their ancestors.
 */
export function selectEvents(events, params, byId) {
  const container = params.econt ? ([...byId.values()].find((n) => n.short_id === params.econt)?.id ?? '') : null;
  const under = (/** @type {string|undefined} */ id) => [...ancestry(id ? byId.get(id) : undefined, byId)].some((n) => n.id === container);
  return events.filter(
    (e) =>
      !params.ehide.has(e.type) &&
      (!params.eissue || (e.issue_id ?? '').startsWith(params.eissue)) &&
      (container === null || under(e.issue_id)) &&
      (!params.egate || e.gate_key === params.egate) &&
      (!params.eactor || actorOf(e) === params.eactor),
  );
}

/**
 * The state change the log writes with each of these events, for the same
 * issue in the same second: a completion moves to done, a claim to in progress.
 */
const COMPANION = { issue_completed: 'done', issue_claimed: 'in_progress' };

/** The whole UTC second of an RFC 3339 timestamp. @param {string} t */
const second = (t) => Math.floor(/** @type {number} */ (ms(t)) / 1000);

/** Whether `a` and `b` are one such pair, in either order. @param {JitEvent} a @param {JitEvent} b */
function companions(a, b) {
  const [lead, change] = a.type === 'issue_state_changed' ? [b, a] : [a, b];
  return (
    change.type === 'issue_state_changed' &&
    COMPANION[/** @type {keyof typeof COMPANION} */ (lead.type)] === change.to &&
    lead.issue_id === change.issue_id &&
    second(lead.timestamp) === second(change.timestamp)
  );
}

/**
 * The unfolded row among the trailing rows of `e`'s second that pairs with
 * `e`. The same write can log other issues' state changes between the pair.
 * @param {Row[]} rows @param {JitEvent} e
 */
function mateOf(rows, e) {
  for (let i = rows.length - 1; i >= 0 && second(rows[i].events[0].timestamp) === second(e.timestamp); i--)
    if (rows[i].events.length === 1 && companions(rows[i].events[0], e)) return rows[i];
  return undefined;
}

/**
 * Rows of `events`: consecutive updates of one issue fold into one row, and
 * a completion or claim folds with the state change written with it.
 * @param {JitEvent[]} events
 * @returns {Row[]}
 */
export function foldRows(events) {
  /** @type {Row[]} */
  const rows = [];
  for (const e of events) {
    const last = rows.at(-1);
    const mate = mateOf(rows, e);
    if (e.type === 'issue_updated' && last?.events[0].type === 'issue_updated' && last.events[0].issue_id === e.issue_id) {
      last.events.push(e);
      last.fields = [...new Set([...last.fields, ...(e.fields ?? [])])];
    } else if (mate) mate.events.push(e);
    else rows.push({ events: [e], fields: e.fields ?? [] });
  }
  return rows;
}

/** The event a row is named for: the completion or claim of a folded pair, else its first. @param {Row} row */
const lead = (row) => row.events.find((e) => e.type !== 'issue_state_changed') ?? row.events[0];

/** Words for the types whose derived label overflows the Feed's marker column. */
const SHORT_LABEL = { dependency_reduced: 'deps reduced', files_published: 'published', transition_blocked: 'move blocked' };

/** An event type in words: `issue_state_changed` reads "state changed". @param {string} type */
export const typeLabel = (type) =>
  SHORT_LABEL[/** @type {keyof typeof SHORT_LABEL} */ (type)] ?? type.replace(/^issue_/, '').replaceAll('_', ' ');

/** The tone class of an event type's marker. @param {string} type */
export const typeTone = (type) =>
  ({
    gate_passed: 'ok',
    gate_failed: 'bad',
    issue_completed: 'ok',
    issue_created: 'new',
    issue_claimed: 'claim',
    transition_blocked: 'bad',
  })[type] ?? 'plain';

/** Rows grouped by local day, newest first. @param {Row[]} rows @returns {Day[]} */
export function byDay(rows) {
  /** @type {Day[]} */
  const days = [];
  for (const row of rows) {
    const day = new Date(row.events[0].timestamp).toDateString();
    if (days.at(-1)?.day === day) days.at(-1)?.rows.push(row);
    else days.push({ day, rows: [row] });
  }
  return days;
}

/** A row's marker: its label and tone class. A completion reads as the done state it writes. @param {Row} row */
export function marker(row) {
  const e = lead(row);
  if (e.type === 'issue_updated' && row.events.length > 1) return { label: `${row.events.length} updates`, tone: 'plain' };
  const to = e.type === 'issue_state_changed' ? e.to : e.type === 'issue_completed' ? COMPANION.issue_completed : null;
  if (to) return { label: `→ ${STATE_LABEL[styleOf(to)].toLowerCase()}`, tone: `stchip ${styleClass(styleOf(to))}`, style: styleOf(to) };
  return { label: typeLabel(e.type), tone: typeTone(e.type) };
}

/** What a row changed, in words. @param {Row} row */
export function detail(row) {
  const change = row.events.find((x) => x.type === 'issue_state_changed');
  if (change) return `${change.from} → ${change.to}`;
  const e = row.events[0];
  if (e.type === 'issue_updated') return row.fields.join(', ');
  if (e.type === 'dependency_reduced') return `dependencies ${e.old_count} → ${e.new_count}`;
  if (e.type === 'transition_blocked') return `${e.target} blocked by ${e.rule}`;
  if (e.type === 'files_published') return (e.paths ?? []).join(', ');
  return e.gate_key ?? e.priority ?? '';
}

/** Filter choices among `events`: their types, gate keys, and actors, sorted. @param {JitEvent[]} events */
export function facets(events) {
  const sorted = (/** @type {(e: JitEvent) => string|null|undefined} */ f) =>
    [...new Set(events.map(f).filter((v) => typeof v === 'string'))].sort();
  return { types: sorted((e) => e.type), gates: sorted((e) => e.gate_key), actors: sorted(actorOf) };
}

/** The Feed's filters and depth as they start; a Reset applies this. */
export const feedReset = () => ({ ehide: new Set([FEED_HIDDEN]), eissue: null, econt: null, egate: null, eactor: null, edepth: FEED_PAGE });

/** Filters that narrow the events: any but the default types, issue, container, gate, actor. @param {import('./params.js').Params} p */
export const feedFiltered = (p) => Boolean(p.eissue || p.econt || p.egate || p.eactor) || [...p.ehide].join(',') !== FEED_HIDDEN;

/** Whether any filter or the depth differs from where the Feed starts. @param {import('./params.js').Params} p */
export const feedChanged = (p) => feedFiltered(p) || p.edepth !== FEED_PAGE;

/** "N matches in the last M events", or "M events" unfiltered, in the right number. @param {number} matches @param {number} events @param {boolean} filtered */
export const feedSummary = (matches, events, filtered) => {
  const of = `${events} event${events === 1 ? '' : 's'}`;
  return filtered ? `${matches} match${matches === 1 ? '' : 'es'} in the last ${of}` : of;
};
