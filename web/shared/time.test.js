import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { test } from 'node:test';
import { completionDays, fullId, makeSnapshot, NOW } from './fixture.js';
import { isOpenState } from './model.js';
import { barSpan, buildLanes, containerRows, DAY, timeTicks, weeklyCompletions } from './time.js';

const HOUR = 3_600_000;

test('test_barSpan_of_a_closed_issue_without_a_claim_starts_at_first_ready_then_created_and_is_inferred', () => {
  const [claimed, ready, created] = makeSnapshot([
    { id: 'c', state: 'done', created: 50, ready: 40, claimed: 30, done: 10 },
    { id: 'r', state: 'done', created: 50, ready: 40, done: 10 },
    { id: 'n', state: 'rejected', created: 50, done: 10 },
  ]).issues.map((r) => barSpan(r, NOW));
  assert.deepEqual([claimed.start, claimed.inferred], [NOW - 30 * HOUR, false]);
  assert.deepEqual([ready.start, ready.inferred], [NOW - 40 * HOUR, true]);
  assert.deepEqual([created.start, created.inferred], [NOW - 50 * HOUR, true]);
});

test('test_barSpan_of_an_unclaimed_open_issue_starts_at_first_ready_and_one_never_ready_has_no_bar', () => {
  const [waiting, unready] = makeSnapshot([
    { id: 'w', state: 'ready', created: 50, ready: 40 },
    { id: 'u', state: 'backlog', created: 50 },
  ]).issues.map((r) => barSpan(r, NOW));
  assert.deepEqual([waiting.start, waiting.end, waiting.inferred, waiting.unready], [NOW - 40 * HOUR, NOW, false, false]);
  assert.deepEqual([unready.start, unready.unready], [NOW - 50 * HOUR, true]);
});

test('test_barSpan_of_an_issue_closed_without_completing_ends_at_its_last_update', () => {
  const [rejected] = makeSnapshot([{ id: 'x', state: 'rejected', created: 50, updated: 30 }]).issues.map((r) => barSpan(r, NOW));
  assert.deepEqual([rejected.start, rejected.end], [NOW - 50 * HOUR, NOW - 30 * HOUR]);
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

/**
 * The JSON `expression` prints, evaluated over time.js in a child process in
 * time zone `zone`, so this process's time zone stays as it is.
 * @param {string} zone @param {string} expression
 */
function inZone(zone, expression) {
  const script = `
    const { weeklyCompletions, timeTicks } = await import(${JSON.stringify(new URL('./time.js', import.meta.url).href)});
    console.log(JSON.stringify(${expression}));`;
  const out = execFileSync(process.execPath, ['--input-type=module', '-e', script], { env: { ...process.env, TZ: zone } });
  return JSON.parse(String(out));
}

/**
 * `weeklyCompletions(days, now)` in Los Angeles as [local start date, start hour, count].
 * @param {{day: string, count: number}[]} days @param {[number, number, number]} now  Local year, month index, day.
 */
const weeksInLosAngeles = (days, now) =>
  inZone(
    'America/Los_Angeles',
    `weeklyCompletions(${JSON.stringify(days)}, new Date(...${JSON.stringify(now)}).getTime())
      .map((w) => [new Date(w.start).toDateString(), new Date(w.start).getHours(), w.count])`,
  );

test('test_weeklyCompletions_puts_each_day_in_the_week_its_date_names_west_of_utc', () => {
  assert.deepEqual(
    weeksInLosAngeles(
      [
        { day: '2026-01-05', count: 1 },
        { day: '2026-01-12', count: 2 },
      ],
      [2026, 0, 14],
    ),
    [
      ['Mon Jan 05 2026', 0, 1],
      ['Mon Jan 12 2026', 0, 2],
    ],
  );
});

test('test_weeklyCompletions_keeps_weeks_apart_at_local_midnight_across_a_daylight_saving_change', () => {
  // Clocks move forward on Sunday 8 March 2026 in Los Angeles.
  assert.deepEqual(
    weeksInLosAngeles(
      [
        { day: '2026-03-02', count: 1 },
        { day: '2026-03-09', count: 2 },
        { day: '2026-03-16', count: 3 },
      ],
      [2026, 2, 18],
    ),
    [
      ['Mon Mar 02 2026', 0, 1],
      ['Mon Mar 09 2026', 0, 2],
      ['Mon Mar 16 2026', 0, 3],
    ],
  );
});

test('test_timeTicks_mark_whole_local_hours_across_a_daylight_saving_change_and_a_half_hour_zone', () => {
  // Two days at 800 px pick six-hour ticks; Los Angeles springs forward on 8 March 2026, Kolkata is UTC+5:30.
  for (const zone of ['America/Los_Angeles', 'Asia/Kolkata']) {
    const hours = inZone(
      zone,
      `timeTicks({ start: new Date(2026, 2, 7, 1).getTime(), end: new Date(2026, 2, 9, 1).getTime() }, 800)
        .map((tick) => [new Date(tick.at).getHours(), new Date(tick.at).getMinutes()])`,
    );
    assert.ok(hours.length > 4, zone);
    assert.deepEqual(
      hours.filter(([h, m]) => h % 6 !== 0 || m !== 0),
      [],
      zone,
    );
  }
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
  assert.deepEqual(new Set(rows.map((r) => r.rec.id)), new Set(['mid', 'deep', 'after', 'gone'].map(fullId)));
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
