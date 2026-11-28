import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { test } from 'node:test';
import { completionDays, fullId, makeSnapshot, NOW } from './fixture.js';
import { isOpenState } from './model.js';
import { barSpan, buildLanes, containerRows, DAY, timeTicks, weeklyCompletions } from './time.js';

const HOUR = 3_600_000;

test('test_barSpan_without_a_claim_starts_at_first_ready_then_created_and_is_inferred', () => {
  const [claimed, ready, created] = makeSnapshot([
    { id: 'c', created: 50, ready: 40, claimed: 30, done: 10 },
    { id: 'r', created: 50, ready: 40, done: 10 },
    { id: 'n', created: 50, done: 10 },
  ]).issues.map((r) => barSpan(r, NOW));
  assert.deepEqual([claimed.start, claimed.inferred], [NOW - 30 * HOUR, false]);
  assert.deepEqual([ready.start, ready.inferred], [NOW - 40 * HOUR, true]);
  assert.deepEqual([created.start, created.inferred], [NOW - 50 * HOUR, true]);
});

test('test_barSpan_of_an_open_issue_runs_to_now', () => {
  const [open] = makeSnapshot([{ id: 'o', claimed: 5 }]).issues.map((r) => barSpan(r, NOW));
  assert.equal(open.end, NOW);
});

test('test_weeklyCompletions_counts_every_done_issue_once_in_contiguous_weeks', () => {
  const s = makeSnapshot([{ id: 'a', done: 10 }, { id: 'b', done: 400 }, { id: 'c', done: 401 }, { id: 'd' }]);
  const weeks = weeklyCompletions(completionDays(s.issues), NOW);
  assert.equal(
    weeks.reduce((n, w) => n + w.count, 0),
    3,
  );
  weeks.slice(1).forEach((w, i) => assert.equal(w.start - weeks[i].start, 7 * DAY));
});

test('test_weeklyCompletions_puts_each_day_in_the_week_its_date_names_west_of_utc', () => {
  // A child process carries the time zone, so this process's environment stays as it is.
  const script = `
    const { weeklyCompletions } = await import(${JSON.stringify(new URL('./time.js', import.meta.url).href)});
    const weeks = weeklyCompletions([{ day: '2026-01-05', count: 1 }, { day: '2026-01-12', count: 2 }], new Date(2026, 0, 14).getTime());
    console.log(JSON.stringify(weeks.map((w) => [new Date(w.start).toDateString(), w.count])));`;
  const out = execFileSync(process.execPath, ['--input-type=module', '-e', script], { env: { ...process.env, TZ: 'America/Los_Angeles' } });
  assert.deepEqual(JSON.parse(String(out)), [
    ['Mon Jan 05 2026', 1],
    ['Mon Jan 12 2026', 2],
  ]);
});

test('test_buildLanes_orders_by_first_activity_with_not_started_and_ungrouped_apart', () => {
  const s = makeSnapshot([
    { id: 'early', type: 'inner' },
    { id: 'late', type: 'inner' },
    { id: 'idle', type: 'inner' },
    { id: 'e1', parent: 'early', claimed: 300, done: 290 },
    { id: 'l1', parent: 'late', claimed: 20, done: 10 },
    { id: 'i1', parent: 'idle', state: 'ready' },
    { id: 'u1', claimed: 30, done: 25 },
  ]);
  const range = { start: NOW - 1000 * HOUR, end: NOW };
  const open = s.graph.nodes.filter((n) => isOpenState(n.state));
  const { lanes, notStarted, ungrouped } = buildLanes(s.issues, open, s.byId, s.hierarchy, 2, range);
  assert.deepEqual(
    lanes.map((l) => l.key),
    [fullId('early'), fullId('late')],
  );
  assert.deepEqual(
    notStarted.map((l) => l.key),
    [fullId('idle')],
  );
  assert.equal(ungrouped?.closed, 1);
});

test('test_containerRows_includes_every_descendant_and_the_edges_between_them', () => {
  const s = makeSnapshot([
    { id: 'top', type: 'inner' },
    { id: 'mid', type: 'leafish', parent: 'top', claimed: 50, done: 5 },
    { id: 'deep', parent: 'mid', claimed: 40, done: 30 },
    { id: 'after', parent: 'top', claimed: 20, done: 10, deps: ['deep'] },
    { id: 'gone', parent: 'top', state: 'rejected' },
    { id: 'other', claimed: 20, done: 10 },
  ]);
  const { rows, edges } = containerRows(fullId('top'), s.issues, s.byId, NOW);
  assert.deepEqual(new Set(rows.map((r) => r.rec.id)), new Set(['mid', 'deep', 'after'].map(fullId)));
  assert.deepEqual(edges, [{ from: fullId('deep'), to: fullId('after') }]);
  rows.slice(1).forEach((r, i) => assert.ok(rows[i].start <= r.start));
});

test('test_timeTicks_are_ascending_inside_the_range_and_at_least_the_minimum_gap_apart', () => {
  [HOUR * 5, DAY * 3, DAY * 60, DAY * 400].forEach((span) => {
    const range = { start: NOW - span, end: NOW };
    const ticks = timeTicks(range, 1000, 80);
    assert.ok(ticks.length > 0);
    ticks.forEach((t) => assert.ok(t.at >= range.start && t.at <= range.end && t.label.length > 0));
    ticks.slice(1).forEach((t, i) => assert.ok(((t.at - ticks[i].at) / span) * 1000 >= 80 * 0.9));
  });
});
