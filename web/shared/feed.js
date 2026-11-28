// The Feed: a selected, folded tail of the event log, in days of rows. Pure:
// events (newest first) and the snapshot in, rows out. Event types are the
// engine's closed vocabulary; issue names and hierarchy come from the snapshot.

import { FEED_HIDDEN, FEED_PAGE } from './params.js';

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
 * @param {import('./api.js').Snapshot} snapshot
 */
export function selectEvents(events, params, snapshot) {
  const byId = new Map(snapshot.graph.nodes.map((n) => [n.id, n]));
  const container = params.econt ? snapshot.graph.nodes.find((n) => n.short_id === params.econt)?.id ?? '' : null;
  /** @param {string|undefined} id */
  const under = (id) => {
    const seen = new Set();
    for (let n = id ? byId.get(id) : undefined; n && !seen.has(n.id); n = n.parent ? byId.get(n.parent) : undefined) {
      if (n.id === container) return true;
      seen.add(n.id);
    }
    return false;
  };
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

/** Whether `a` and `b` are one such pair, in either order. @param {JitEvent} a @param {JitEvent} b */
function companions(a, b) {
  const [lead, change] = a.type === 'issue_state_changed' ? [b, a] : [a, b];
  return change.type === 'issue_state_changed' && COMPANION[/** @type {keyof typeof COMPANION} */ (lead.type)] === change.to &&
    lead.issue_id === change.issue_id && lead.timestamp.slice(0, 19) === change.timestamp.slice(0, 19);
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
    if (e.type === 'issue_updated' && last?.events[0].type === 'issue_updated' && last.events[0].issue_id === e.issue_id) {
      last.events.push(e);
      last.fields = [...new Set([...last.fields, ...(e.fields ?? [])])];
    } else if (last?.events.length === 1 && companions(last.events[0], e)) {
      last.events.push(e);
    } else rows.push({ events: [e], fields: e.fields ?? [] });
  }
  return rows;
}

/** The event a row is named for: the completion or claim of a folded pair, else its first. @param {Row} row */
const lead = (row) => row.events.find((e) => e.type !== 'issue_state_changed') ?? row.events[0];

/** An event type in words: `issue_state_changed` reads "state changed". @param {string} type */
export const typeLabel = (type) => type.replace(/^issue_/, '').replaceAll('_', ' ');

/** The tone class of an event type's marker. @param {string} type */
export const typeTone = (type) =>
  ({ gate_passed: 'ok', gate_failed: 'bad', issue_completed: 'ok', issue_created: 'new', issue_claimed: 'claim', transition_blocked: 'bad' })[type] ?? 'plain';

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

/** A row's marker: its label and tone class. @param {Row} row */
export function marker(row) {
  const e = lead(row);
  if (e.type === 'issue_updated' && row.events.length > 1) return { label: `${row.events.length} updates`, tone: 'plain' };
  if (e.type === 'issue_state_changed') return { label: `→ ${e.to}`, tone: `st s-${e.to}` };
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
