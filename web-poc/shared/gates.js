// Gate rows for the issue detail: every required gate with its recorded
// status, and the latest run of each from `/api/issues/:id/gate-runs`.

import { formatDuration, ms } from './time.js';

/** @typedef {import('./time.js').IssueRecord} IssueRecord */
/**
 * @typedef {object} GateRun
 * @property {string} key
 * @property {string} run_id
 * @property {string} status
 * @property {string|null} [started_at]
 * @property {string|null} [completed_at]
 * @property {number|null} [duration_ms]
 * @property {number|null} [exit_code]
 * @property {string|null} [by]
 * @property {{summary?: string, verdict?: string}|null} [findings]
 */

/** Display order; a status the viewer does not know sorts with pending. */
const RANK = /** @type {Record<string, number>} */ ({ failed: 0, pending: 1, passed: 2 });

/**
 * Required gates, failed first, then pending, then passed; declared order
 * within a status. A required gate with no recorded status is pending.
 * @param {IssueRecord} rec
 */
export function gateRows(rec) {
  return (rec.gates_required ?? [])
    .map((key) => {
      const g = rec.gates_status?.[key];
      return { key, status: g?.status ?? 'pending', at: ms(g?.updated_at), by: g?.updated_by ?? null };
    })
    .sort((a, b) => (RANK[a.status] ?? 1) - (RANK[b.status] ?? 1));
}

/** @param {GateRun} run */
const runTime = (run) => ms(run.completed_at) ?? ms(run.started_at) ?? 0;

/**
 * The most recent run of gate `key`, summarized for display, or null.
 * @param {GateRun[]} runs
 * @param {string} key
 */
export function latestRun(runs, key) {
  const run = runs
    .filter((r) => r.key === key)
    .reduce((/** @type {GateRun|null} */ best, r) => (best && runTime(best) >= runTime(r) ? best : r), null);
  return (
    run && {
      status: run.status,
      exitCode: run.exit_code ?? null,
      at: runTime(run) || null,
      duration: run.duration_ms === null || run.duration_ms === undefined ? null : formatDuration(run.duration_ms),
      by: run.by ?? null,
      note: run.findings?.summary || run.findings?.verdict || null,
    }
  );
}
