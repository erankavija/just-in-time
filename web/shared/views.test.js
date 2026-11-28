import assert from 'node:assert/strict';
import { test } from 'node:test';
import { brushRange, zoomOut } from './brush.js';
import { defaultTab, MIN_BAR, prepareContainer } from './container.js';
import { completionDays, fullId, makeSnapshot, NOW } from './fixture.js';
import { readParams, writeParams } from './params.js';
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

test('test_params_round_trip_through_the_url', () => {
  const p = {
    ...readParams(''),
    view: /** @type {const} */ ('container'),
    id: fullId('box'),
    sel: 'x',
    level: 2,
    dkind: 'page',
    dsort: /** @type {const} */ ('created'),
    dtoggle: new Set(['ab', 'cd']),
    from: NOW - 3_600_000 * 24,
    to: NOW,
  };
  const back = readParams(writeParams(p));
  assert.deepEqual(
    { ...back, from: back.from && Math.floor(back.from / 60000), to: back.to && Math.floor(back.to / 60000) },
    { ...p, from: Math.floor(p.from / 60000), to: Math.floor(p.to / 60000) },
  );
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
