// Each view renders what its view model holds; the models own the semantics.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { h } from 'preact';
import { renderToString } from 'preact-render-to-string';
import { prepareContainer } from '../shared/container.js';
import { fullId, makeSnapshot } from '../shared/fixture.js';
import { prepareOpenWork } from '../shared/openwork.js';
import { readParams } from '../shared/params.js';
import { prepareTimeline } from '../shared/timeline.js';
import { ContainerView } from '../src/container-view.js';
import { OpenWorkGraph } from '../src/open-work-graph.js';
import { TimelineView } from '../src/timeline-view.js';

const AREA = { width: 1400, height: 800 };
const store = makeSnapshot([
  { id: 'box', type: 'inner', state: 'backlog' },
  { id: 'a', parent: 'box', claimed: 30, done: 20 },
  { id: 'b', parent: 'box', ready: 15, state: 'ready', deps: ['a'] },
  { id: 'loose', state: 'ready' },
]);
const count = (/** @type {string} */ html, /** @type {RegExp} */ re) => (html.match(re) ?? []).length;
const noop = () => {};

test('test_OpenWorkGraph_renders_one_title_per_scene_node', () => {
  for (const threshold of [0, 100]) {
    const view = prepareOpenWork(store, { ...readParams(''), threshold }, AREA);
    const html = renderToString(h(OpenWorkGraph, { view, font: 12, onToggle: noop }));
    assert.equal(count(html, /data-title/g), view.scene.nodes.length);
    assert.equal(html.includes('Ungrouped'), view.scene.mode === 'groups');
  }
});

test('test_TimelineView_renders_one_lane_per_lane_and_the_ungrouped_lane', () => {
  const view = prepareTimeline(store, readParams(''), AREA);
  const html = renderToString(h(TimelineView, { view, update: noop }));
  assert.equal(count(html, /class="lane(?: ungrouped)?"/g), view.lanes.length + (view.ungrouped ? 1 : 0));
});

test('test_ContainerView_detail_puts_the_description_first_and_collapses_time_and_labels', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'a', parent: 'box', claimed: 30, done: 20 },
  ]);
  const rec = s.records.get(fullId('a'));
  assert.ok(rec);
  rec.description = '## Goal\n\nShip **it**.';
  rec.labels = ['area:x'];
  const view = prepareContainer(s, { ...readParams(''), id: 'box', sel: 'a' }, AREA);
  assert.ok(view);
  const html = renderToString(h(ContainerView, { view, update: noop, api: '' }));
  const at = (/** @type {string} */ needle) => html.indexOf(needle);
  assert.ok(at('<strong>it</strong>') > 0 && at('<h5>Goal</h5>') > 0);
  assert.ok(at('<details>') > at('<strong>it</strong>'));
  assert.ok(at('area:x') > at('<details>'));
});

test('test_ContainerView_detail_shows_gates_after_dependencies_only_when_gates_are_required', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'g', parent: 'box', claimed: 30, done: 20, gates: ['lint', 'review'], gateStatus: { lint: 'passed' } },
    { id: 'n', parent: 'box', claimed: 30, done: 20 },
  ]);
  const render = (/** @type {string} */ sel) => {
    const view = prepareContainer(s, { ...readParams(''), id: 'box', sel }, AREA);
    assert.ok(view);
    return renderToString(h(ContainerView, { view, update: noop, api: '' }));
  };
  const html = render('g');
  assert.ok(html.indexOf('Gates · 2') > 0 && html.indexOf('Gates · 2') < html.indexOf('Time and labels'));
  const gates = html.slice(html.indexOf('Gates · 2'));
  assert.ok(gates.indexOf('>review<') < gates.indexOf('>lint<'));
  assert.ok(!render('n').includes('Gates ·'));
});

test('test_ContainerView_renders_one_bar_per_row_and_hatches_inferred_bars', () => {
  const view = prepareContainer(store, { ...readParams(''), id: 'box' }, AREA);
  assert.ok(view);
  const html = renderToString(h(ContainerView, { view, update: noop, api: '' }));
  assert.equal(count(html, /class="bar-i/g), view.bars.length);
  assert.equal(count(html, /class="bar-i[^"]*inferred/g), view.bars.filter((b) => b.inferred).length);
});
