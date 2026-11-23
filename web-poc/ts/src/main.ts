// App shell: loads the snapshot once, keeps view state in the URL, and offers
// a manual refresh. Re-renders the bar and canvas from state on every change.

import { loadSnapshot, type Snapshot } from '../shared/api.js';
import { measureTitles } from '../shared/measure.js';
import { chipLabel, levelName, type OpenWorkView, prepareOpenWork } from '../shared/openwork.js';
import { type Params, readParams, writeParams } from '../shared/params.js';
import { html } from './html.ts';
import { openWorkGraph } from './open-work-graph.ts';

const root = document.getElementById('app') as HTMLElement;
root.innerHTML = '<div class="app"><div class="bar"></div><div class="canvas"></div></div>';
const bar = root.querySelector('.bar') as HTMLElement;
const canvas = root.querySelector('.canvas') as HTMLElement;

let params: Params = readParams(location.search);
let snapshot: Snapshot | null = null;
let error: string | null = null;

function render(): void {
  const size = { width: canvas.clientWidth - 32, height: canvas.clientHeight - 32 };
  if (error || !snapshot) {
    bar.innerHTML = '';
    canvas.innerHTML = html`<div class="message">${error ? `Failed to load: ${error}` : 'Loading…'}</div>`.text;
  } else {
    const view = prepareOpenWork(snapshot, params, size);
    bar.innerHTML = barHtml(snapshot, view).text;
    canvas.innerHTML = openWorkGraph(view, params.font).text;
  }
  document.body.dataset.renderSeq = String(Number(document.body.dataset.renderSeq ?? 0) + 1);
}

function barHtml(s: Snapshot, view: OpenWorkView) {
  const cover = new Map(view.coverage.map((c) => [c.level, c]));
  return html`
    <h1>${s.project}</h1>
    <span class="muted">Open work · ${view.work.issues.length} open · ${view.scene.mode}</span>
    ${view.levels.length > 0 && html`
      <label class="muted">Group by
        <select data-level>
          ${view.levels.map((l) => {
            const c = cover.get(l.level);
            const pct = c?.total ? Math.round((100 * c.covered) / c.total) : 0;
            return html`<option value="${l.level}" ${l.level === view.level ? html`selected` : null}>
              ${levelName(l)} (${pct}%)${l.level === view.defaultLevel ? ' · default' : ''}</option>`;
          })}
        </select>
      </label>`}
    ${[...params.expanded].map((key) => html`<span class="chip" data-toggle="${key}">${chipLabel(key)} ×</span>`)}
    <span class="spacer"></span>
    <button type="button" data-refresh>Refresh</button>`;
}

function update(change: Partial<Params>): void {
  params = { ...params, ...change };
  history.pushState(null, '', writeParams(params) || location.pathname);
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

root.addEventListener('click', (event) => {
  const target = event.target as HTMLElement;
  const toggle = target.closest<HTMLElement>('[data-toggle]')?.dataset.toggle;
  if (toggle) {
    const expanded = new Set(params.expanded);
    if (expanded.has(toggle)) expanded.delete(toggle);
    else expanded.add(toggle);
    update({ expanded });
  } else if (target.closest('[data-refresh]')) {
    void refresh();
  }
});
root.addEventListener('change', (event) => {
  const select = (event.target as HTMLElement).closest<HTMLSelectElement>('select[data-level]');
  if (select) update({ level: Number(select.value), expanded: new Set() });
});
addEventListener('popstate', () => {
  params = readParams(location.search);
  render();
});
new ResizeObserver(render).observe(canvas);
Object.assign(window, { __poc: { measure: (px: number) => measureTitles(document, px) } });
void refresh();
