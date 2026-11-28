import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brushRange, zoomOut } from './brush.js';
import { defaultTab, MIN_BAR, prepareContainer } from './container.js';
import { completionDays, fullId, makeSnapshot } from './fixture.js';
import { readParams } from './params.js';
import { NOW_CARD, prepareTimeline } from './timeline.js';

const many = makeSnapshot([
  { id: 'box', type: 'inner' },
  ...Array.from({ length: 30 }, (_, i) => ({ id: `t${i}`, parent: 'box', state: 'ready' })),
]);

test('test_prepareTimeline_lists_now_cards_when_they_fit_and_counts_per_group_otherwise', () => {
  const params = readParams('');
  const roomy = prepareTimeline(many, completionDays(many.issues), params, { width: 1400, height: 100 * NOW_CARD });
  assert.ok(roomy.now.every((s) => s.cards.length === s.count && s.groups.length === 0));
  const tight = prepareTimeline(many, completionDays(many.issues), params, { width: 1400, height: 5 * NOW_CARD });
  assert.ok(tight.now.every((s) => s.cards.length === 0));
  assert.equal(
    tight.now.reduce((n, s) => n + s.groups.reduce((m, g) => m + g.count, 0), 0),
    tight.openCount,
  );
});

test('test_prepareTimeline_keeps_now_cards_that_overflow_when_no_container_level_is_declared', () => {
  const flat = { ...many, hierarchy: { types: { leaf: 1 }, strategic_types: [], icons: {} } };
  const tight = prepareTimeline(flat, completionDays(flat.issues), readParams(''), { width: 1200, height: 5 * NOW_CARD });
  assert.equal(
    tight.now.reduce((n, s) => n + s.cards.length, 0),
    tight.openCount,
  );
});

test('test_prepareContainer_draws_short_bars_at_the_minimum_width', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'long', parent: 'box', claimed: 2000, done: 1 },
    { id: 'blip', parent: 'box', claimed: 1.001, done: 1 },
  ]);
  const view = prepareContainer(s, { ...readParams(''), id: 'box' }, { width: 1400, height: 800 });
  assert.ok(view);
  assert.ok(view.bars.every((b) => b.width >= MIN_BAR));
});

test('test_prepareContainer_legend_lists_only_the_states_of_bars_inside_the_plotted_range', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'old', parent: 'box', state: 'done', claimed: 2000, done: 1900 },
    { id: 'new', parent: 'box', state: 'in_progress', claimed: 10 },
  ]);
  const at = (/** @type {number} */ h) => s.loadedAt - h * 3_600_000;
  const all = prepareContainer(s, { ...readParams(''), id: 'box' }, { width: 1400, height: 800 });
  const zoomed = prepareContainer(s, { ...readParams(''), id: 'box', from: at(20), to: at(0) }, { width: 1400, height: 800 });
  assert.deepEqual(new Set(all?.styles), new Set(['done', 'in_progress']));
  assert.deepEqual(new Set(zoomed?.styles), new Set(['in_progress']));
});

test('test_prepareContainer_puts_the_end_mark_inside_a_bar_that_runs_past_the_plotted_range', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'wip', parent: 'box', state: 'in_progress', claimed: 100 },
    { id: 'old', parent: 'box', state: 'done', claimed: 100, done: 90 },
  ]);
  const at = (/** @type {number} */ h) => s.loadedAt - h * 3_600_000;
  const view = prepareContainer(s, { ...readParams(''), id: 'box', from: at(100), to: at(50) }, { width: 1400, height: 800 });
  const bar = (/** @type {string} */ id) => view?.bars.find((b) => b.rec.short_id.startsWith(id));
  assert.equal(bar('wip')?.cueInside, true);
  assert.ok((bar('wip')?.visibleEnd ?? Infinity) <= (view?.plotWidth ?? 0) - (bar('wip')?.left ?? 0));
  assert.equal(bar('old')?.cueInside, false);
});

test('test_prepareTimeline_puts_each_open_issue_in_the_now_section_of_its_state_style', () => {
  const s = makeSnapshot([
    { id: 'dep', state: 'ready' },
    { id: 'blk', state: 'ready', deps: ['dep'], blocked: true },
    { id: 'bkl', state: 'backlog' },
    { id: 'wip', state: 'in_progress', claimed: 5 },
  ]);
  const view = prepareTimeline(s, [], readParams(''), { width: 1400, height: 2000 });
  const sections = Object.fromEntries(view.now.map((sec) => [sec.key, sec.cards.map((n) => n.short_id.slice(0, 3))]));
  assert.deepEqual(sections, { in_progress: ['wip'], ready: ['dep'], blocked: ['blk'], backlog: ['bkl'] });
});

test('test_brushRange_treats_a_click_as_no_range_and_maps_a_drag_onto_the_domain', () => {
  const domain = { start: 0, end: 1000 };
  assert.equal(brushRange(10, 12, 100, domain), null);
  assert.deepEqual(brushRange(60, 20, 100, domain), { from: 200, to: 600 });
  assert.equal(zoomOut({ start: 0, end: 1000 }, domain), null);
  assert.deepEqual(zoomOut({ start: 400, end: 600 }, domain), { from: 300, to: 700 });
});

test('test_defaultTab_opens_on_artifacts_when_the_container_or_an_issue_under_it_has_documents', () => {
  const doc = [{ path: 'a.md', origin: 'owned' }];
  const s = makeSnapshot([
    { id: 'own', type: 'inner', docs: doc },
    { id: 'tree', type: 'inner' },
    { id: 'mid', type: 'leafish', parent: 'tree' },
    { id: 'leaf', parent: 'mid', docs: doc },
    { id: 'bare', type: 'inner' },
    { id: 'kid', parent: 'bare' },
  ]);
  assert.deepEqual(
    ['own', 'tree', 'bare'].map((id) => defaultTab(s, fullId(id))),
    ['artifacts', 'artifacts', 'overview'],
  );
  const tabOf = (/** @type {string} */ search) => prepareContainer(s, readParams(search), { width: 1400, height: 800 })?.tab;
  assert.equal(tabOf('?id=bare'), 'overview');
  assert.equal(tabOf('?id=bare&tab=time'), 'time');
  assert.equal(tabOf('?id=own&tab=overview'), 'overview');
});
