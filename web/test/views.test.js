// Each view renders what its view model holds; the models own the semantics.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { h } from 'preact';
import { renderToString } from 'preact-render-to-string';
import { issueDetail, prepareContainer } from '../shared/container.js';
import { feedReset } from '../shared/feed.js';
import { completionDays, fullId, makeSnapshot } from '../shared/fixture.js';
import { prepareOpenWork } from '../shared/openwork.js';
import { readParams, writeParams } from '../shared/params.js';
import { NOT_STARTED_OPEN, prepareTimeline } from '../shared/timeline.js';
import { ContainerView } from '../src/container-view.js';
import { FeedFilters } from '../src/feed-filters.js';
import { IssueDetail } from '../src/issue-detail.js';
import { OpenWorkGraph } from '../src/open-work-graph.js';
import { RENDERERS } from '../src/renderers.js';
import { TimelineView } from '../src/timeline-view.js';

const AREA = { width: 1400, height: 800 };
/** Too small for the cards, so the graph shows groups. */
const TIGHT = { width: 1000, height: 40 };
const store = makeSnapshot([
  { id: 'box', type: 'inner', state: 'backlog' },
  { id: 'a', parent: 'box', claimed: 30, done: 20 },
  { id: 'b', parent: 'box', ready: 15, state: 'ready', deps: ['a'] },
  { id: 'loose', state: 'ready' },
]);
const count = (/** @type {string} */ html, /** @type {RegExp} */ re) => (html.match(re) ?? []).length;
const noop = () => {};

test('test_OpenWorkGraph_renders_one_title_per_scene_node', () => {
  for (const area of [TIGHT, AREA]) {
    const view = prepareOpenWork(store, readParams(''), area, 12);
    const html = renderToString(h(OpenWorkGraph, { view, onToggle: noop }));
    assert.equal(count(html, /data-title/g), view.scene.nodes.length);
    assert.equal(html.includes('Ungrouped'), view.scene.mode === 'groups');
  }
});

test('test_OpenWorkGraph_names_container_types_first_and_frames_expanded_groups_with_a_collapse_control', () => {
  const params = { ...readParams(''), level: 2 };
  const grouped = renderToString(h(OpenWorkGraph, { view: prepareOpenWork(store, params, TIGHT, 12), onToggle: noop }));
  // A group node names its container's type in a chip before the open count, in its level's tone.
  assert.match(
    grouped,
    /class="node group lv-1"(?:(?!<\/div>).)*?<span class="type">inner<\/span><span class="count">3 open {2}2 ready {2}1 backlog<\/span>/s,
  );
  const view = prepareOpenWork(store, { ...params, expanded: new Set([`group:${fullId('box')}`]) }, TIGHT, 12);
  const html = renderToString(h(OpenWorkGraph, { view, onToggle: noop, onCollapse: noop }));
  assert.equal(view.scene.frames.length, 1);
  assert.equal(count(html, /<div class="frame[ "]/g), 1);
  assert.equal(count(html, /class="x" aria-label="Collapse Title box"/g), 1);
  // A card names its type before its state, so the state is never cut for it.
  assert.match(html, /<span class="type">leaf<\/span><span class="stchip st-\w+ state">/);
  assert.match(html, /class="frame lv-1"/);
  assert.match(html, /class="node card lv-leaf /);
});

test('test_cards_are_keyboard_reachable_buttons_with_an_id_copy_control', () => {
  for (const area of [TIGHT, AREA]) {
    const view = prepareOpenWork(store, readParams(''), area, 12);
    const html = renderToString(h(OpenWorkGraph, { view, onToggle: noop, onSelect: noop, selected: null }));
    assert.equal(count(html, /<button type="button" class="stretch"/g), view.scene.nodes.length);
    const containers = view.scene.nodes.filter((n) => n.kind === 'card' || n.group?.container).length;
    assert.equal(count(html, /<button type="button" class="copy sid"/g), containers);
  }
  const timeline = prepareTimeline(store, completionDays(store.issues), readParams(''), { width: 1400, height: 2000 });
  const html = renderToString(h(TimelineView, { view: timeline, update: noop }));
  const cards = timeline.now.reduce((n, s) => n + s.cards.length, 0);
  assert.ok(cards > 0);
  assert.equal(count(html, /class="nowcard"><button type="button" class="stretch"/g), cards);
});

test('test_TimelineView_renders_one_lane_per_lane_and_the_ungrouped_lane', () => {
  const view = prepareTimeline(store, completionDays(store.issues), readParams(''), AREA);
  const html = renderToString(h(TimelineView, { view, update: noop }));
  assert.equal(count(html, /class="lane(?: ungrouped)?"/g), view.lanes.length + (view.ungrouped ? 1 : 0));
});

test('test_TimelineView_lists_not_started_containers_as_rows_collapsed_past_the_cutoff', () => {
  for (const n of [1, NOT_STARTED_OPEN, NOT_STARTED_OPEN + 1]) {
    const names = Array.from({ length: n }, (_, i) => `n${String.fromCharCode(97 + i)}`);
    const s = makeSnapshot(
      names.flatMap((id) => [
        { id, type: 'inner' },
        { id: `${id}x`, parent: id, state: 'ready' },
      ]),
    );
    const view = prepareTimeline(s, completionDays(s.issues), readParams(''), AREA);
    const html = renderToString(h(TimelineView, { view, update: noop }));
    assert.equal(view.notStarted.length, n);
    assert.equal(count(html, /class="lane idle /g), n);
    assert.equal(count(html, /<span class="sid">/g), n);
    assert.equal(/<details class="notstarted" open/.test(html), n <= NOT_STARTED_OPEN);
    const open = view.notStarted.reduce((sum, l) => sum + l.open, 0);
    assert.ok(html.includes(`· ${n} container${n === 1 ? '' : 's'}, ${open} open issues`));
    assert.ok(!/class="link"[^>]*>[^<]*,/.test(html), 'no comma inside a link');
  }
});

test('test_IssueDetail_puts_the_description_first_and_collapses_time_and_labels', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'a', parent: 'box', claimed: 30, done: 20 },
  ]);
  const rec = s.records.get(fullId('a'));
  assert.ok(rec);
  rec.description = '## Goal\n\nShip **it**.';
  rec.labels = ['area:x'];
  const html = renderToString(h(IssueDetail, { detail: issueDetail(s, fullId('a')), update: noop, params: readParams('') }));
  const at = (/** @type {string} */ needle) => html.indexOf(needle);
  assert.ok(at('<strong>it</strong>') > 0 && at('<h5 id="goal">Goal</h5>') > 0);
  assert.ok(at('<details>') > at('<strong>it</strong>'));
  assert.ok(at('area:x') > at('<details>'));
});

test('test_IssueDetail_shows_gates_after_dependencies_only_when_gates_are_required', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'g', parent: 'box', claimed: 30, done: 20, gates: ['lint', 'review'], gateStatus: { lint: 'passed' } },
    { id: 'n', parent: 'box', claimed: 30, done: 20 },
  ]);
  const render = (/** @type {string} */ id) =>
    renderToString(h(IssueDetail, { detail: issueDetail(s, fullId(id)), update: noop, params: readParams('') }));
  const html = render('g');
  assert.ok(html.indexOf('Gates · 2') > 0 && html.indexOf('Gates · 2') < html.indexOf('Time and labels'));
  const gates = html.slice(html.indexOf('Gates · 2'));
  assert.ok(gates.indexOf('>review<') < gates.indexOf('>lint<'));
  assert.ok(!render('n').includes('Gates ·'));
});

test('test_ContainerView_renders_one_bar_per_row_and_hatches_inferred_bars', () => {
  const view = prepareContainer(store, { ...readParams(''), tab: 'time', id: 'box' }, AREA);
  assert.ok(view);
  const html = renderToString(h(ContainerView, { view, update: noop, params: readParams(''), snapshot: store }));
  assert.equal(count(html, /class="bar-i/g), view.bars.length);
  assert.equal(count(html, /class="bar-i[^"]*inferred/g), view.bars.filter((b) => b.inferred).length);
});

const renderer = (/** @type {string} */ name) => {
  const r = RENDERERS.find((x) => x.name === name);
  assert.ok(r);
  return r;
};

test('test_ContainerView_overview_tab_shows_the_containers_own_detail_instead_of_the_plot', () => {
  const s = makeSnapshot([
    { id: 'box', type: 'inner' },
    { id: 'a', parent: 'box', claimed: 3, done: 1 },
  ]);
  const view = prepareContainer(s, { ...readParams(''), id: 'box' }, AREA);
  assert.ok(view);
  assert.equal(view.tab, 'overview');
  const html = renderToString(h(ContainerView, { view, update: noop, params: readParams(''), snapshot: s }));
  assert.ok(html.includes('Title box') && html.includes('Time and labels'));
  assert.equal(count(html, /class="bar-i/g), 0);
});

test('test_RENDERERS_accept_only_fragments_that_name_a_part_of_the_document', () => {
  const md = '# Intro\n\n## Success criteria\n';
  assert.equal(renderer('markdown').accepts('success-criteria', md), true);
  assert.equal(renderer('markdown').accepts('gone', md), false);
  const csv = '# comment\nh\n1\n2\n';
  assert.deepEqual(
    ['row-2', 'row-3'].map((f) => renderer('csv').accepts(f, csv)),
    [true, false],
  );
  assert.deepEqual(
    ['L2-L3', 'L3-L5', 'row-1'].map((f) => renderer('text').accepts(f, 'a\nb\nc')),
    [true, false, false],
  );
  assert.equal(renderer('html').accepts('slide/3', ''), true);
  assert.equal(renderer('image').accepts('anything', ''), false);
});

test('test_csv_renderer_draws_data_rows_without_comment_lines_and_marks_the_fragment_row', () => {
  const html = renderToString(
    h(renderer('csv').component, { text: '# note\na,b\n# skip\n1,2\n3,4\n', url: '', fragment: 'row-2', select: noop }),
  );
  assert.equal(count(html, /<tr id="row-/g), 2);
  assert.ok(!html.includes('note') && !html.includes('skip'));
  assert.ok(/<tr id="row-2" class="hit">/.test(html));
});

test('test_ItemRow_links_the_item_page_and_copies_the_canonical_address', async () => {
  const { ItemRow } = await import('../src/project-view.js');
  const { LinkContext } = await import('../src/go.js');
  const item = { kind: 'k', scope: '@', self_id: 'X-1', qualified_id: '@/k/X-1', text: 'Text' };
  const env = { issue: null, document: null, api: '', go: noop, href: (/** @type {any} */ c) => writeParams({ ...readParams(''), ...c }) };
  const html = renderToString(h(LinkContext.Provider, { value: env }, h(ItemRow, { item })));
  assert.match(html, /href="\?view=item&amp;id=%40%2Fk%2FX-1"/);
  assert.match(html, /<button type="button" class="copy " title="Copy @\/k\/X-1"/);
});

/** @param {string} name @param {string} text @param {string} [fragment] */
const drawTree = (name, text, fragment = '') => renderToString(h(renderer(name).component, { text, url: '', fragment, select: noop }));

test('test_tree_renderer_opens_the_root_and_the_fragment_path_only', () => {
  const html = drawTree('json', JSON.stringify({ results: [{ score: 1 }, { score: 2 }], meta: { a: 1 } }), 'results/1/score');
  assert.equal(count(html, /<details[^>]* open/g), 3);
  assert.ok(html.includes('id="tree:results/1/score"') && /class="tk hit"[^>]*>score/.test(html));
  assert.ok(!html.includes('id="tree:meta/a"') && !html.includes('id="tree:results/0/score"'));
  assert.equal(renderer('json').target('results/1/score'), 'tree:results/1/score');
  assert.deepEqual(
    ['results/1/score', 'results/2'].map((f) => renderer('json').accepts(f, '{"results":[1,{"score":2}]}')),
    [true, false],
  );
});

test('test_tree_renderer_folds_one_entry_per_json_line_and_reads_toml', () => {
  const lines = drawTree('jsonl', '{"a":1}\n{"a":2}\n{"a":3}\n');
  assert.equal(count(lines, /<details/g), 4);
  assert.equal(count(lines, /<details[^>]* open/g), 1);
  assert.ok(drawTree('toml', '[server]\nport = 80\n', 'server/port').includes('id="tree:server/port"'));
});

test('test_tree_renderer_falls_back_to_text_when_the_file_does_not_parse', () => {
  const html = drawTree('json', '{"a":\nbroken', 'L2');
  assert.ok(html.includes('does not parse') && html.includes('id="L2" class="hit"'));
  assert.equal(renderer('json').accepts('L2', '{"a":\nbroken'), true);
  assert.equal(renderer('json').target('L2'), 'L2');
});

test('test_tree_renderer_caps_the_children_a_branch_draws', async () => {
  const { MAX_NODES } = await import('../shared/structured.js');
  const html = drawTree('json', JSON.stringify(Array.from({ length: MAX_NODES + 10 }, (_, i) => i)));
  assert.equal(count(html, /class="tl"/g), MAX_NODES);
  assert.ok(html.includes(`First ${MAX_NODES} of ${MAX_NODES + 10} entries.`));
});

test('test_DocList_starts_groups_closed_filters_by_kind_and_shows_one_group_without_a_group_row', async () => {
  const { DocList } = await import('../src/artifacts-view.js');
  const docs = (/** @type {string} */ id, /** @type {string[]} */ names) => names.map((n) => ({ path: `d/${id}-x/${n}`, origin: 'owned' }));
  const s = makeSnapshot([
    { id: 'aa', docs: docs('aa000000', ['talk.html', 'notes.md']) },
    { id: 'bb', docs: docs('bb000000', ['a.py', 'b.py', 'c.py', 'd.py', 'e.md']) },
  ]);
  const groups = ['aa', 'bb'].map((id) => {
    const rec = /** @type {import('../shared/time.js').IssueRecord} */ (s.records.get(fullId(id)));
    return { rec, docs: rec.documents ?? [] };
  });
  const render = (/** @type {Partial<import('../shared/params.js').Params>} */ p, g = groups) =>
    renderToString(h(DocList, { groups: g, params: { ...readParams(''), ...p }, update: noop, open: noop }));
  const all = render({});
  assert.ok(all.includes('>All 7<') && all.includes('>Pages 1<') && all.includes('>Code 4<'));
  assert.equal(count(all, /class="docgroup"/g), 2);
  assert.ok(!all.includes('talk.html') && !all.includes('a.py'), 'every group starts closed');
  const opened = render({ dtoggle: new Set(['bb000000']) });
  assert.ok(opened.includes('a.py') && !opened.includes('talk.html'), 'dtoggle lists the open groups');
  const md = render({ dkind: 'markdown', dtoggle: new Set(['aa000000', 'bb000000']) });
  assert.ok(md.includes('notes.md') && md.includes('e.md') && !md.includes('talk.html') && !md.includes('a.py'));
  const one = render({}, [groups[1]]);
  assert.equal(count(one, /class="docgroup"/g), 0);
  assert.ok(one.includes('a.py') && !one.includes('Issue created'));
});

test('test_Markdown_shows_the_tex_source_until_katex_has_loaded', async () => {
  const { Markdown } = await import('../src/markdown-view.js');
  const html = renderToString(h(Markdown, { source: 'Energy $E = mc^2$ costs $5 and $10.\n\n$$\\sum_i x_i$$' }));
  assert.equal(count(html, /class="tex"/g), 1);
  assert.equal(count(html, /class="tex display"/g), 1);
  assert.ok(html.includes('costs $5 and $10.') && !html.includes('katex'));
});

test('test_MarkdownBody_links_each_reference_where_the_resolution_says_and_marks_the_unresolvable', async () => {
  const { MarkdownBody } = await import('../src/markdown-view.js');
  const { LinkContext } = await import('../src/go.js');
  const { parseMarkdown } = await import('../shared/markdown.js');
  const env = {
    issue: null,
    document: null,
    api: '',
    go: noop,
    href: (/** @type {any} */ c) => `?view=${c.view}&id=${c.id}&path=${c.path}`,
  };
  const blocks = parseMarkdown(
    '[`plan.md`](plan.md) [code](src/a.rs) [up](../x) [web](https://example.org) as @/charter/D-11; `@/issue/ab12cd34` too, not @/charter/D-99.',
  );
  /** @type {import('../shared/api.js').Resolution} */
  const resolved = {
    links: {
      'plan.md': { kind: 'document', issue: 'aa000000', path: 'd/plan.md', fragment: '' },
      'src/a.rs': { kind: 'file', path: 'src/a.rs', fragment: '' },
      '../x': null,
      'https://example.org': { kind: 'external', href: 'https://example.org' },
    },
    addresses: {
      '@/charter/D-11;': { address: '@/charter/D-11', destination: { kind: 'item', address: '@/charter/D-11' } },
      '@/issue/ab12cd34': { address: '@/issue/ab12cd34', destination: { kind: 'issue', id: 'ab12cd34' } },
      '@/charter/D-99.': { address: '@/charter/D-99', destination: { kind: 'dangling', address: '@/charter/D-99' } },
    },
    labels: {},
  };
  const html = renderToString(h(LinkContext.Provider, { value: env }, h(MarkdownBody, { blocks, resolved })));
  assert.ok(html.includes('href="?view=doc&amp;id=aa000000&amp;path=d/plan.md"><code>plan.md</code></a>'), html);
  assert.ok(html.includes('href="?view=file&amp;id=null&amp;path=src/a.rs"'));
  assert.ok(html.includes('class="mdlink unresolved"'));
  assert.equal(count(html, /target="_blank"/g), 1);
  assert.ok(html.includes('href="?view=item&amp;id=@/charter/D-11&amp;path=null">@/charter/D-11</a>;'), 'the trailing ; stays outside');
  assert.ok(html.includes('href="?view=issue&amp;id=ab12cd34&amp;path=null"><code>@/issue/ab12cd34</code></a>'));
  assert.ok(
    html.includes('<span class="mdlink dangling" title="No item at @/charter/D-99">@/charter/D-99</span>.'),
    'a dangling address is muted, not a link',
  );
  const pending = renderToString(h(LinkContext.Provider, { value: env }, h(MarkdownBody, { blocks })));
  assert.ok(!pending.includes('<a '), 'nothing links before the server answers');
});

test('test_FeedFilters_offers_reset_exactly_when_a_filter_or_the_depth_differs_and_reset_clears_them', () => {
  const choices = { types: ['gate_passed', 'issue_updated'], gates: [], actors: [] };
  const queries = [
    'view=feed',
    'view=feed&ehide=issue_updated',
    'view=feed&eissue=ab',
    'view=feed&econt=cd',
    'view=feed&egate=g',
    'view=feed&eactor=x',
    'view=feed&ehide=',
    'view=feed&edepth=400',
  ];
  for (const [i, query] of queries.entries()) {
    const params = readParams(query);
    const html = renderToString(h(FeedFilters, { params, update: noop, choices, containers: [], status: '' }));
    assert.equal(count(html, /class="reset"/g) > 0, i > 1, query);
    assert.equal(writeParams({ ...params, ...feedReset() }), '?view=feed', query);
  }
});

test('test_Markdown_shows_a_mermaid_diagrams_source_until_mermaid_has_drawn_it', async () => {
  const { Markdown } = await import('../src/markdown-view.js');
  const html = renderToString(h(Markdown, { source: '```mermaid\ngraph TD; A-->B\n```' }));
  assert.ok(html.includes('<div class="mermaid-source"><pre><code>graph TD; A-->B</code></pre></div>'), html);
});

test('test_failureNotice_names_an_undetected_diagram_type_apart_from_a_parse_error', async () => {
  const { failureNotice } = await import('../src/mermaid-view.js');
  const unknown = Object.assign(new Error('No diagram type detected'), { name: 'UnknownDiagramError' });
  assert.match(failureNotice(unknown), /type is not included/);
  assert.match(failureNotice(new Error('Parse error on line 2')), /did not render: Parse error on line 2/);
});

/** A loader with a cache of the test's own. */
const ownLoader = async () => (await import('../src/load.js')).createLoader();

/**
 * Renders `loader`'s `useLoad` result for `key` as text.
 * @param {ReturnType<typeof import('../src/load.js').createLoader>} loader @param {string} key @param {() => Promise<unknown>} load
 */
function loadedText({ useLoad }, key, load) {
  const Probe = () => {
    const v = useLoad(key, load);
    return h('i', null, v === undefined ? 'loading' : typeof v === 'string' ? v : `error: ${/** @type {any} */ (v).error}`);
  };
  return renderToString(h(Probe, null));
}

test('test_useLoad_keeps_each_keys_result_apart_whatever_order_they_settle_in', async () => {
  /** @type {(v: string) => void} */
  let finishOld = () => {};
  const old = new Promise((resolve) => (finishOld = resolve));
  const loader = await ownLoader();
  loadedText(loader, 'probe:old', () => old);
  loadedText(loader, 'probe:new', async () => 'new');
  await new Promise((r) => setTimeout(r));
  finishOld('old');
  await old;
  assert.equal(
    loadedText(loader, 'probe:new', async () => 'unused'),
    '<i>new</i>',
  );
});

test('test_forgetLoads_makes_the_next_read_load_afresh_after_a_failure', async () => {
  const loader = await ownLoader();
  loadedText(loader, 'probe:flaky', async () => Promise.reject(new Error('down')));
  await new Promise((r) => setTimeout(r));
  assert.match(
    loadedText(loader, 'probe:flaky', async () => 'unused'),
    /down/,
  );
  loader.forgetLoads();
  loadedText(loader, 'probe:flaky', async () => 'up');
  await new Promise((r) => setTimeout(r));
  assert.equal(
    loadedText(loader, 'probe:flaky', async () => 'unused'),
    '<i>up</i>',
  );
});

test('test_StateLegend_lists_the_states_on_screen_and_only_those', async () => {
  const { StateLegend } = await import('../src/state-view.js');
  const html = renderToString(h(StateLegend, { styles: ['done', 'blocked', 'done'] }));
  assert.deepEqual(
    [...html.matchAll(/class="stchip st-([\w_]+)"/g)].map((m) => m[1]),
    ['blocked', 'done'],
  );
  assert.equal(renderToString(h(StateLegend, { styles: [] })), '');
});
