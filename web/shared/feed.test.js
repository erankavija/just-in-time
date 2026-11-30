import assert from 'node:assert/strict';
import { test } from 'node:test';
import { byDay, detail, facets, feedSummary, foldRows, marker, selectEvents, typeLabel } from './feed.js';
import { fullId, makeSnapshot } from './fixture.js';
import { readParams } from './params.js';

const store = makeSnapshot([{ id: 'box', type: 'inner' }, { id: 'a', parent: 'box' }, { id: 'loose' }]);
let n = 0;
/** @param {string} type @param {string} issue @param {object} [extra] */
const ev = (type, issue, extra = {}) => ({ id: `e${n++}`, timestamp: '2026-03-02T10:00:00Z', type, issue_id: fullId(issue), ...extra });
const events = [
  ev('gate_passed', 'a', { gate_key: 'tests', updated_by: 'agent:x' }),
  ev('issue_updated', 'a', { fields: ['title'], updated_by: 'agent:x' }),
  ev('issue_updated', 'a', { fields: ['labels'], updated_by: 'agent:x' }),
  ev('issue_state_changed', 'loose', { from: 'ready', to: 'in_progress' }),
  ev('issue_claimed', 'box', { assignee: 'agent:y' }),
];
const select = (/** @type {string} */ query) => selectEvents(events, readParams(query), store.byId).map((e) => e.id);

test('test_selectEvents_hides_updates_by_default_and_applies_each_filter', () => {
  assert.deepEqual(select(''), ['e0', 'e3', 'e4']);
  assert.deepEqual(select('ehide='), ['e0', 'e1', 'e2', 'e3', 'e4']);
  assert.deepEqual(select('econt=nosuch'), []);
  assert.deepEqual(select('econt=box00000'), ['e0', 'e4']);
  assert.deepEqual(select('eissue=loose'), ['e3']);
  assert.deepEqual(select('egate=tests'), ['e0']);
  assert.deepEqual(select('eactor=agent:y'), ['e4']);
});

test('test_foldRows_folds_only_consecutive_updates_of_one_issue', () => {
  const rows = foldRows([...events, ev('issue_updated', 'loose', { fields: ['title'] })]);
  assert.deepEqual(
    rows.map((r) => r.events.length),
    [1, 2, 1, 1, 1],
  );
  assert.deepEqual(rows[1].fields, ['title', 'labels']);
  assert.equal(marker(rows[1]).label, '2 updates');
  assert.equal(marker(rows[2]).style, 'in_progress');
  assert.equal(byDay(rows).length, 1);
});

test('test_facets_lists_types_gates_and_actors_seen', () => {
  assert.deepEqual(facets(events), {
    types: ['gate_passed', 'issue_claimed', 'issue_state_changed', 'issue_updated'],
    gates: ['tests'],
    actors: ['agent:x', 'agent:y'],
  });
});

test('test_foldRows_folds_a_completion_or_claim_with_the_state_change_written_with_it', () => {
  const at = (/** @type {string} */ t) => ({ timestamp: t });
  const done = ev('issue_state_changed', 'a', { from: 'in_progress', to: 'done', ...at('2026-03-02T10:00:00.9Z') });
  const completed = ev('issue_completed', 'a', at('2026-03-02T10:00:00.1Z'));
  const claimed = ev('issue_claimed', 'loose', { assignee: 'agent:x', ...at('2026-03-02T09:00:00Z') });
  const started = ev('issue_state_changed', 'loose', { from: 'ready', to: 'in_progress', ...at('2026-03-02T11:00:00.5+02:00') });
  const later = ev('issue_state_changed', 'a', { from: 'in_progress', to: 'done', ...at('2026-03-02T10:00:05Z') });
  const unblocked = ev('issue_state_changed', 'box', { from: 'backlog', to: 'ready', ...at('2026-03-02T10:00:00.5Z') });
  const rows = foldRows([done, unblocked, completed, started, claimed, later, completed]);
  assert.deepEqual(
    rows.map((r) => r.events.length),
    [2, 1, 2, 1, 1],
  );
  assert.deepEqual([marker(rows[0]).label, detail(rows[0])], ['→ done', 'in_progress → done']);
  assert.equal(marker(rows[0]).style, marker({ events: [done], fields: [] }).style);
  assert.deepEqual([marker(rows[2]).label, detail(rows[2])], ['claimed', 'ready → in_progress']);
  assert.equal(typeLabel('issue_state_changed'), 'state changed');
});

test('test_typeLabel_fits_every_event_type_in_the_marker_column', () => {
  const types = [
    'dependency_reduced',
    'files_published',
    'gate_added',
    'gate_failed',
    'gate_passed',
    'gate_removed',
    'issue_claimed',
    'issue_completed',
    'issue_created',
    'issue_deleted',
    'issue_state_changed',
    'issue_updated',
    'transition_blocked',
  ];
  const longest = Math.max(...types.map((t) => typeLabel(t).length));
  assert.ok(longest <= 'state changed'.length, `a ${longest}-character label overflows`);
});

test('test_feedSummary_counts_in_the_right_number', () => {
  assert.equal(feedSummary(1, 1000, true), '1 match in the last 1000 events');
  assert.equal(feedSummary(0, 1, true), '0 matches in the last 1 event');
  assert.equal(feedSummary(5, 200, false), '200 events');
});
