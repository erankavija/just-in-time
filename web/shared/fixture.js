// Synthetic store for tests. Type names are arbitrary, so the code under test
// cannot depend on any repository's vocabulary.

import { toSnapshot } from './api.js';
import { isOpenState } from './model.js';

/** @typedef {import('./model.js').GraphNode} GraphNode */
/** @typedef {import('./time.js').IssueRecord} IssueRecord */

export const HIERARCHY = {
  types: { outer: 1, inner: 2, leaf: 3, leafish: 3 },
  strategic_types: ['outer'],
  icons: {},
};

/** Fixed clock for the fixture: 2026-03-02T12:00Z, a Monday. */
export const NOW = Date.UTC(2026, 2, 2, 12);
const HOUR = 3_600_000;

/**
 * @typedef {object} Spec
 * @property {string} id
 * @property {string} [type]
 * @property {string} [state]
 * @property {string|null} [parent]
 * @property {string[]} [deps]
 * @property {boolean} [blocked]  What the server reports for unmet dependencies.
 * @property {number|null} [created]  Hours before NOW.
 * @property {number|null} [ready]
 * @property {number|null} [claimed]
 * @property {number|null} [done]
 * @property {number|null} [updated]
 * @property {string[]} [gates]  Required gate keys.
 * @property {Record<string, string>} [gateStatus]  Recorded status per gate key.
 * @property {import('./documents.js').DocumentEntry[]} [docs]
 * @property {string[]} [labels]
 */

/** @param {number|null|undefined} h */
const at = (h) => (h === null || h === undefined ? null : new Date(NOW - h * HOUR).toISOString());

/**
 * A snapshot whose graph and records describe the same issues.
 * @param {Spec[]} specs
 */
export function makeSnapshot(specs) {
  const ids = specs.map((s) => s.id.padEnd(8, '0'));
  const full = (/** @type {string} */ id) => `${id.padEnd(8, '0')}-0000-0000-0000-000000000000`;
  /** @type {GraphNode[]} */
  const nodes = specs.map((s, i) => ({
    id: full(s.id),
    short_id: ids[i],
    label: `Title ${s.id}`,
    state: s.state ?? 'ready',
    priority: 'normal',
    assignee: null,
    labels: s.labels ?? [],
    blocked: s.blocked ?? false,
    type: s.type ?? 'leaf',
    parent: s.parent ? full(s.parent) : null,
    children: specs.filter((c) => c.parent === s.id).map((c) => full(c.id)),
    closed_dependencies: (s.deps ?? []).filter((d) => !isOpenState(specs.find((x) => x.id === d)?.state ?? 'ready')).length,
  }));
  const edges = specs.flatMap((s) => (s.deps ?? []).map((d) => ({ from: full(s.id), to: full(d) })));
  /** @type {IssueRecord[]} */
  const records = specs.map((s, i) => ({
    id: full(s.id),
    short_id: ids[i],
    title: `Title ${s.id}`,
    state: s.state ?? 'ready',
    priority: 'normal',
    assignee: null,
    labels: s.labels ?? [],
    description: '',
    created_at: /** @type {string} */ (at(s.created ?? 1000)),
    first_ready_at: at(s.ready),
    claimed_at: at(s.claimed),
    done_at: at(s.done),
    updated_at: at(s.updated),
    gates_required: s.gates ?? [],
    gates_status: Object.fromEntries(
      Object.entries(s.gateStatus ?? {}).map(([k, status]) => [k, { status, updated_at: at(1), updated_by: null }]),
    ),
    dependencies: (s.deps ?? []).map((d) => ({ id: full(d), short_id: d.padEnd(8, '0') })),
    documents: s.docs ?? [],
  }));
  const graph = { count: nodes.length, nodes, edges, total: nodes.length };
  // As if the server had resolved each spec's id and short id for the reads that named them.
  const named = specs.flatMap((s, i) => [s.id, ids[i]].map((id) => /** @type {[string, string]} */ ([id, full(s.id)])));
  return toSnapshot({ graph, hierarchy: HIERARCHY, project: 'fixture', loadedAt: NOW }, { records, named });
}

/** @param {string} short */
export const fullId = (short) => `${short.padEnd(8, '0')}-0000-0000-0000-000000000000`;

/** Deterministic PRNG for generated cases. @param {number} seed */
export function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (s * 1664525 + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/**
 * First completions per UTC day of `records`, as `/api/completions` counts them.
 * @param {IssueRecord[]} records
 */
export function completionDays(records) {
  const days = new Map();
  for (const r of records) if (r.done_at) days.set(r.done_at.slice(0, 10), (days.get(r.done_at.slice(0, 10)) ?? 0) + 1);
  return [...days].sort(([a], [b]) => a.localeCompare(b)).map(([day, count]) => ({ day, count }));
}
