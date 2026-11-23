// App shell: loads the snapshot once, keeps view state in the URL, and offers
// a manual refresh.

import { h, render } from 'preact';
import { useEffect, useLayoutEffect, useRef, useState } from 'preact/hooks';
import htm from 'htm';
import { loadSnapshot } from '../shared/api.js';
import { measureTitles } from '../shared/measure.js';
import { chipLabel, levelName, prepareOpenWork } from '../shared/openwork.js';
import { readParams, writeParams } from '../shared/params.js';
import { OpenWorkGraph } from './open-work-graph.js';

const html = htm.bind(h);

/** @typedef {import('../shared/api.js').Snapshot} Snapshot */
/** @typedef {import('../shared/params.js').Params} Params */

function App() {
  const [params, setParams] = useState(() => readParams(location.search));
  const [snapshot, setSnapshot] = useState(/** @type {Snapshot|null} */ (null));
  const [error, setError] = useState(/** @type {string|null} */ (null));
  const [size, setSize] = useState({ width: 0, height: 0 });
  const canvas = useRef(/** @type {HTMLElement|null} */ (null));

  const refresh = () =>
    loadSnapshot(params.api).then(
      (s) => {
        setSnapshot(s);
        setError(null);
      },
      (e) => setError(String(e)),
    );
  useEffect(() => void refresh(), []);
  useEffect(() => {
    const onPop = () => setParams(readParams(location.search));
    addEventListener('popstate', onPop);
    return () => removeEventListener('popstate', onPop);
  }, []);
  useLayoutEffect(() => {
    const el = canvas.current;
    if (!el) return;
    const observer = new ResizeObserver(() => setSize({ width: el.clientWidth - 32, height: el.clientHeight - 32 }));
    observer.observe(el);
    return () => observer.disconnect();
  }, [snapshot !== null]);
  useEffect(() => {
    document.body.dataset.renderSeq = String(Number(document.body.dataset.renderSeq ?? 0) + 1);
  });

  /** @param {Partial<Params>} change */
  const update = (change) => {
    const next = { ...params, ...change };
    history.pushState(null, '', writeParams(next) || location.pathname);
    setParams(next);
  };
  /** @param {string} key */
  const toggle = (key) => {
    const expanded = new Set(params.expanded);
    expanded.has(key) ? expanded.delete(key) : expanded.add(key);
    update({ expanded });
  };

  if (error) return html`<div class="message">Failed to load: ${error}</div>`;
  if (!snapshot) return html`<div class="message">Loading…</div>`;
  const view = prepareOpenWork(snapshot, params, size);
  const cover = new Map(view.coverage.map((c) => [c.level, c]));
  return html`
    <div class="app">
      <div class="bar">
        <h1>${snapshot.project}</h1>
        <span class="muted">Open work · ${view.work.issues.length} open · ${view.scene.mode}</span>
        ${view.levels.length > 0 && html`
          <label class="muted">Group by
            <select value=${String(view.level)} onChange=${(/** @type {Event} */ e) =>
              update({ level: Number(/** @type {HTMLSelectElement} */ (e.target).value), expanded: new Set() })}>
              ${view.levels.map((l) => {
                const c = cover.get(l.level);
                const pct = c?.total ? Math.round((100 * c.covered) / c.total) : 0;
                return html`<option key=${l.level} value=${String(l.level)}>
                  ${levelName(l)} (${pct}%)${l.level === view.defaultLevel ? ' · default' : ''}</option>`;
              })}
            </select>
          </label>`}
        ${[...params.expanded].map((key) => html`<span key=${key} class="chip" onClick=${() => toggle(key)}>
          ${chipLabel(key)} ×</span>`)}
        <span class="spacer"></span>
        <button type="button" onClick=${refresh}>Refresh</button>
      </div>
      <div class="canvas" ref=${canvas}>
        ${size.width > 0 && html`<${OpenWorkGraph} view=${view} font=${params.font} onToggle=${toggle} />`}
      </div>
    </div>`;
}

Object.assign(window, { __poc: { measure: (/** @type {number} */ px) => measureTitles(document, px) } });
render(html`<${App} />`, /** @type {HTMLElement} */ (document.getElementById('app')));
