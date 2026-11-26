// The Feed: a selected, folded tail of the event log, in days of rows. Pure:
// events (newest first) and the snapshot in, rows out. Event types are the
// engine's closed vocabulary; issue names and hierarchy come from the snapshot.

/**
 * @typedef {{id: string, timestamp: string, type: string, issue_id?: string, [field: string]: any}} JitEvent
 * @typedef {{events: JitEvent[], fields: string[]}} Row  One event, or a run of one issue's updates folded together.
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
 * Rows of `events`: consecutive updates of one issue fold into one row.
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
    } else rows.push({ events: [e], fields: e.fields ?? [] });
  }
  return rows;
}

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
  const e = row.events[0];
  const tone = {
    gate_passed: 'ok',
    gate_failed: 'bad',
    issue_completed: 'ok',
    issue_created: 'new',
    issue_claimed: 'claim',
    transition_blocked: 'bad',
  }[e.type];
  const label = e.type === 'issue_state_changed' ? `→ ${e.to}` : e.type.replace(/^issue_/, '').replaceAll('_', ' ');
  return {
    label: row.events.length > 1 ? `${row.events.length} updates` : label,
    tone: e.type === 'issue_state_changed' ? `st s-${e.to}` : (tone ?? 'plain'),
  };
}

/** What a row changed, in words. @param {Row} row */
export function detail(row) {
  const e = row.events[0];
  if (e.type === 'issue_state_changed') return `${e.from} → ${e.to}`;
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
