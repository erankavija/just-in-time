import assert from 'node:assert/strict';
import { test } from 'node:test';
import { makeSnapshot } from './fixture.js';
import { gateRows, gateWhen, latestRun, stderrTail, TAIL_LINES } from './gates.js';

/** @param {Parameters<typeof makeSnapshot>[0][number]} spec */
const record = (spec) => makeSnapshot([spec]).issues[0];

test('test_gateRows_orders_failed_then_pending_then_passed_keeping_declared_order_within_a_status', () => {
  const rec = record({
    id: 'g',
    gates: ['p1', 'f1', 'n1', 'p2', 'f2', 'n2'],
    gateStatus: { p1: 'passed', f1: 'failed', n1: 'pending', p2: 'passed', f2: 'failed', n2: 'pending' },
  });
  assert.deepEqual(
    gateRows(rec).map((g) => g.key),
    ['f1', 'f2', 'n1', 'n2', 'p1', 'p2'],
  );
});

test('test_gateRows_shows_a_required_gate_without_a_recorded_status_as_pending', () => {
  const rows = gateRows(record({ id: 'g', gates: ['ok', 'never'], gateStatus: { ok: 'passed' } }));
  const never = rows.find((g) => g.key === 'never');
  assert.deepEqual([never?.status, never?.at], ['pending', null]);
  assert.deepEqual(
    rows.map((g) => g.key),
    ['never', 'ok'],
  );
});

test('test_gateRows_lists_only_required_gates', () => {
  assert.deepEqual(gateRows(record({ id: 'g', gateStatus: { stray: 'passed' } })), []);
});

test('test_latestRun_picks_the_newest_run_of_the_key_and_prefers_the_findings_summary', () => {
  const runs = [
    { key: 'a', run_id: '1', status: 'failed', completed_at: '2026-01-01T00:00:00Z', findings: { verdict: 'fail' } },
    {
      key: 'a',
      run_id: '2',
      status: 'passed',
      completed_at: '2026-01-02T00:00:00Z',
      duration_ms: 90_000,
      findings: { summary: 'fine', verdict: 'pass' },
    },
    { key: 'b', run_id: '3', status: 'failed', completed_at: '2026-01-03T00:00:00Z' },
  ];
  const a = latestRun(runs, 'a');
  assert.deepEqual([a?.status, a?.note, a?.duration], ['passed', 'fine', '2 min']);
  assert.equal(latestRun(runs, 'b')?.note, null);
  assert.equal(latestRun(runs, 'none'), null);
});

test('test_stderrTail_shows_for_failed_errored_or_unexplained_runs_with_stderr_only', () => {
  const err = Array.from({ length: 30 }, (_, i) => `line ${i + 1}`).join('\n');
  const run = (/** @type {object} */ over) => ({ key: 'k', run_id: 'r', status: 'passed', stderr: err, ...over });
  const tail = stderrTail(run({ status: 'failed', findings: { verdict: 'fail' } }));
  assert.equal(tail?.split('\n').length, TAIL_LINES);
  assert.ok(tail?.endsWith('line 30') && tail.startsWith(`line ${30 - TAIL_LINES + 1}`));
  assert.ok(stderrTail(run({ status: 'errored', findings: { summary: 's' } })));
  assert.ok(stderrTail(run({})), 'a run without findings shows its stderr');
  assert.equal(stderrTail(run({ findings: { summary: 'fine' } })), null);
  assert.equal(stderrTail(run({ status: 'failed', stderr: ' \n' })), null);
  assert.equal(stderrTail(run({ status: 'failed', stderr: null })), null);
});

test('test_gateWhen_reads_a_pending_gates_time_as_since_and_a_verdicts_time_plainly', () => {
  const at = Date.parse('2026-11-15T23:51:00Z');
  assert.equal(gateWhen({ status: 'pending', at: null }), '—');
  assert.equal(gateWhen({ status: 'pending', at }), `since ${gateWhen({ status: 'passed', at })}`);
  assert.ok(!gateWhen({ status: 'passed', at }).startsWith('since'));
});
