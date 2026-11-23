// App shell: loads the snapshot once, keeps view state in the URL, routes to
// one of the three views, and offers a manual refresh. Views are HTML strings;
// one delegated listener per event type reads their `data-*` attributes.

import { loadSnapshot, type Snapshot } from '../shared/api.js';
import { brushRange, zoomOut } from '../shared/brush.js';
import { type ContainerView, prepareContainer } from '../shared/container.js';
import { measureTitles } from '../shared/measure.js';
import { chipLabel, levelName, type OpenWorkView, prepareOpenWork } from '../shared/openwork.js';
import { type Params, readParams, type View, writeParams } from '../shared/params.js';
import { prepareTimeline, type TimelineView } from '../shared/timeline.js';
import { containerView } from './container-view.ts';
import { html } from './html.ts';
import { openWorkGraph } from './open-work-graph.ts';
import { timelineView } from './timeline-view.ts';

const root = document.getElementById('app') as HTMLElement;
root.innerHTML = '<div class="app"><div class="bar"></div><div class="canvas"></div></div>';
const bar = root.querySelector('.bar') as HTMLElement;
const canvas = root.querySelector('.canvas') as HTMLElement;

let params: Params = readParams(location.search);
let snapshot: Snapshot | null = null;
let error: string | null = null;
let current: { graph?: OpenWorkView; timeline?: TimelineView; container?: ContainerView | null } = {};

function render(): void {
  const size = { width: canvas.clientWidth, height: canvas.clientHeight };
  if (error || !snapshot) {
    bar.innerHTML = '';
    canvas.innerHTML = html`<div class="message">${error ? `Failed to load: ${error}` : 'Loading…'}</div>`.text;
  } else {
    current =
      params.view === 'graph'
        ? { graph: prepareOpenWork(snapshot, params, { width: size.width - 32, height: size.height - 32 }) }
        : params.view === 'timeline'
          ? { timeline: prepareTimeline(snapshot, params, size) }
          : { container: prepareContainer(snapshot, params, size) };
    bar.innerHTML = barHtml(snapshot).text;
    canvas.innerHTML = (
      current.graph
        ? openWorkGraph(current.graph, params.font)
        : current.timeline
          ? html`<div class="view">${timelineView(current.timeline)}</div>`
          : current.container
            ? html`<div class="view">${containerView(current.container)}</div>`
            : html`<div class="message">No issue ${params.id ?? ''}.</div>`
    ).text;
  }
  document.body.dataset.renderSeq = String(Number(document.body.dataset.renderSeq ?? 0) + 1);
}

function barHtml(s: Snapshot) {
  const grouping = current.graph ?? current.timeline;
  const tab = (view: View, label: string) =>
    html`<a href="${writeParams({ ...params, view })}" data-view="${view}"
      class="${params.view === view || (view === 'timeline' && params.view === 'container') ? 'on' : ''}">${label}</a>`;
  const cover = new Map(grouping?.coverage.map((c) => [c.level, c]));
  return html`
    <h1>${s.project}</h1>
    <nav>${tab('timeline', 'Timeline')}${tab('graph', 'Graph')}</nav>
    ${current.graph && html`<span class="muted">${current.graph.work.issues.length} open · ${current.graph.scene.mode}</span>`}
    ${grouping && grouping.levels.length > 0 && html`
      <label class="muted">Group by
        <select data-level>
          ${grouping.levels.map((l) => {
            const c = cover.get(l.level);
            const pct = c?.total ? Math.round((100 * c.covered) / c.total) : 0;
            return html`<option value="${l.level}" ${l.level === grouping.level ? html`selected` : null}>
              ${levelName(l)} (${pct}%)${l.level === grouping.defaultLevel ? ' · default' : ''}</option>`;
          })}
        </select>
      </label>`}
    ${current.graph && [...params.expanded].map((key) => html`<span class="chip" data-toggle="${key}">${chipLabel(key)} ×</span>`)}
    <span class="spacer"></span>
    <span class="muted">${s.issues.length} issues</span>
    <button type="button" data-refresh>Refresh</button>`;
}

function update(change: Partial<Params>): void {
  params = { ...params, ...change };
  history.pushState(null, '', writeParams(params));
  render();
}

async function refresh(): Promise<void> {
  try {
    snapshot = await loadSnapshot(params.api);
    error = null;
  } catch (e) {
    error = String(e);
  }
  render();
}

const data = (event: Event, key: string) =>
  (event.target as HTMLElement).closest<HTMLElement>(`[data-${key}]`)?.dataset[key];

root.addEventListener('click', (event) => {
  const toggle = data(event, 'toggle');
  const view = data(event, 'view') as View | undefined;
  const container = data(event, 'container');
  const sel = data(event, 'sel');
  const zoom = data(event, 'zoom');
  const range = data(event, 'range');
  if (toggle) {
    const expanded = new Set(params.expanded);
    if (expanded.has(toggle)) expanded.delete(toggle);
    else expanded.add(toggle);
    update({ expanded });
  } else if (view) {
    event.preventDefault();
    update({ view, from: null, to: null, id: null, sel: null, expanded: new Set() });
  } else if (container) {
    update({ view: 'container', id: container, from: null, to: null, sel: null });
  } else if (sel) {
    update({ sel });
  } else if (zoom && current.container) {
    update(zoom === 'out' ? (zoomOut(current.container.range, current.container.full) ?? { from: null, to: null }) : { from: null, to: null });
  } else if (range) {
    const [from, to] = range.split('-').map(Number);
    update({ from, to });
  } else if (data(event, 'refresh') !== undefined) {
    void refresh();
  }
});
root.addEventListener('change', (event) => {
  const select = (event.target as HTMLElement).closest<HTMLSelectElement>('select[data-level]');
  if (select) update({ level: Number(select.value), expanded: new Set() });
});

let drag: { el: HTMLElement; x0: number; window: HTMLElement } | null = null;
const xIn = (el: HTMLElement, e: PointerEvent) => e.clientX - el.getBoundingClientRect().left;
root.addEventListener('pointerdown', (e) => {
  const target = e.target as HTMLElement;
  const el = target.closest<HTMLElement>('[data-brush]');
  if (!el || target.closest('[data-sel]')) return;
  const window = el.querySelector<HTMLElement>('.window') ?? el.appendChild(document.createElement('div'));
  window.className = 'window';
  drag = { el, x0: xIn(el, e), window };
});
root.addEventListener('pointermove', (e) => {
  if (!drag) return;
  const x1 = xIn(drag.el, e);
  drag.window.style.left = `${Math.min(drag.x0, x1)}px`;
  drag.window.style.width = `${Math.abs(x1 - drag.x0)}px`;
});
root.addEventListener('pointerup', (e) => {
  if (!drag) return;
  const { el, x0 } = drag;
  drag = null;
  const domain = el.dataset.brush === 'history' ? current.timeline?.history : current.container?.range;
  const width = el.dataset.brush === 'history' ? el.clientWidth : (current.container?.plotWidth ?? 0);
  const range = domain && brushRange(x0, xIn(el, e), width, domain);
  if (range) update(range);
  else render();
});
addEventListener('popstate', () => {
  params = readParams(location.search);
  render();
});
new ResizeObserver(render).observe(canvas);
Object.assign(window, { __poc: { measure: (px: number) => measureTitles(document, px) } });
void refresh();
