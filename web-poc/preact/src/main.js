// App shell: loads the snapshot once, keeps view state in the URL, routes to
// one of the views, and offers a manual refresh.

import { h, render } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import htm from 'htm';
import { loadSnapshot } from '../shared/api.js';
import { prepareContainer } from '../shared/container.js';
import { documentIndex } from '../shared/links.js';
import { measureTitles } from '../shared/measure.js';
import { chipLabel, frameKeys, graphArea, levelName, prepareOpenWork } from '../shared/openwork.js';
import { readParams, writeParams } from '../shared/params.js';
import { cardRoute } from '../shared/routes.js';
import { prepareTimeline } from '../shared/timeline.js';
import { ContainerView } from './container-view.js';
import { DocView } from './doc-view.js';
import { FeedView } from './feed-view.js';
import { GraphView } from './graph-view.js';
import { IssueView } from './issue-view.js';
import { ItemView } from './item-view.js';
import { Legend } from './legend-view.js';
import { LinkContext } from './markdown-view.js';
import { ProjectView } from './project-view.js';
import { ThemeToggle } from './theme-view.js';
import { TimelineView } from './timeline-view.js';

const html = htm.bind(h);

/** @typedef {import('../shared/api.js').Snapshot} Snapshot */
/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {{level: number, types: string[]}} Level */

function App() {
  const [params, setParams] = useState(() => readParams(location.search, location.hash));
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
    const onPop = () => setParams(readParams(location.search, location.hash));
    addEventListener('popstate', onPop);
    return () => removeEventListener('popstate', onPop);
  }, []);
  useLayoutEffect(() => {
    const el = canvas.current;
    if (!el) return;
    const observer = new ResizeObserver(() => setSize({ width: el.clientWidth, height: el.clientHeight }));
    observer.observe(el);
    return () => observer.disconnect();
  }, [snapshot !== null]);
  useEffect(() => {
    document.body.dataset.renderSeq = String(Number(document.body.dataset.renderSeq ?? 0) + 1);
  });

  /** @param {Partial<Params>} change */
  const update = (change) => {
    const next = { ...params, ...change };
    history.pushState(null, '', writeParams(next));
    setParams(next);
  };

  const documents = useMemo(() => (snapshot ? documentIndex(snapshot) : new Map()), [snapshot]);
  if (error) return html`<div class="message">Failed to load: ${error}</div>`;
  if (!snapshot) return html`<div class="message">Loading…</div>`;
  const ready = size.width > 0;
  const graph = params.view === 'graph' && ready ? prepareOpenWork(snapshot, params, graphArea(size, params.sel !== null)) : null;
  const timeline = params.view === 'timeline' && ready ? prepareTimeline(snapshot, params, size) : null;
  const container = params.view === 'container' && ready ? prepareContainer(snapshot, params, size) : null;
  const grouping = graph ?? timeline;
  /** @param {'timeline'|'graph'|'feed'|'project'} view @param {string} label */
  const tab = (view, label) => html`<a href=${writeParams({ ...params, view })} class=${params.view === view || (view === 'timeline' && ['container', 'doc', 'file', 'issue'].includes(params.view)) || (view === 'project' && params.view === 'item') ? 'on' : ''}
    onClick=${(/** @type {Event} */ e) => {
      e.preventDefault();
      update({ view, from: null, to: null, path: null, frag: '', sel: null, expanded: new Set(), kind: null, q: '', dkind: null, dtoggle: new Set() });
    }}>${label}</a>`;
  return html`
    <div class="app">
      <div class="bar">
        <h1>${snapshot.project}</h1>
        <nav>${tab('timeline', 'Timeline')}${tab('graph', 'Graph')}${tab('feed', 'Feed')}${tab('project', 'Project')}</nav>
        ${graph && html`<span class="muted">${graph.work.issues.length} open · ${graph.scene.mode}</span>`}
        ${grouping && grouping.levels.length > 0 && html`<${LevelSelect} view=${grouping} update=${update} />`}
        ${graph && html`<${Legend} tones=${graph.tones} />`}
        ${graph?.scene.frames.map((f) => html`<button type="button" key=${f.key} class="chip" onClick=${() => update(cardRoute.collapse(frameKeys(graph.scene, f.key), params.expanded))}>${chipLabel(f.key)} ×</button>`)}
        <span class="spacer"></span>
        <span class="muted">${snapshot.issues.length} issues</span>
        <${ThemeToggle} />
        <button type="button" onClick=${refresh}>Refresh</button>
      </div>
      <${LinkContext.Provider} value=${{ base: '', issueId: null, documents, api: params.api, go: update, href: (/** @type {Partial<Params>} */ c) => writeParams({ ...params, ...c }) }}>
      <div class="canvas" ref=${canvas}>
        ${graph && html`<div class="view"><${GraphView} view=${graph} snapshot=${snapshot} params=${params} update=${update} /></div>`}
        ${params.view === 'issue' && html`<div class="view"><${IssueView} snapshot=${snapshot} params=${params} update=${update} /></div>`}
        ${timeline && html`<div class="view"><${TimelineView} view=${timeline} update=${update} /></div>`}
        ${container && html`<div class="view"><${ContainerView} view=${container} update=${update} params=${params} snapshot=${snapshot} /></div>`}
        ${params.view === 'feed' && html`<div class="view"><${FeedView} params=${params} update=${update} snapshot=${snapshot} /></div>`}
        ${params.view === 'project' && html`<div class="view"><${ProjectView} params=${params} update=${update} snapshot=${snapshot} /></div>`}
        ${params.view === 'item' && html`<div class="view"><${ItemView} params=${params} update=${update} snapshot=${snapshot} /></div>`}
        ${(params.view === 'doc' || params.view === 'file') && html`<div class="view"><${DocView} snapshot=${snapshot} params=${params} update=${update} /></div>`}
        ${params.view === 'container' && ready && !container && html`<div class="message">No issue ${params.id ?? ''}.</div>`}
      </div>
      <//>
    </div>`;
}

/** @param {{view: {levels: Level[], level: number|null, defaultLevel: number|null, coverage: {level: number, covered: number, total: number}[]}, update: (p: Partial<Params>) => void}} props */
function LevelSelect({ view, update }) {
  const cover = new Map(view.coverage.map((c) => [c.level, c]));
  return html`<label class="muted">Group by
    <select value=${String(view.level)} onChange=${(/** @type {Event} */ e) =>
      update({ level: Number(/** @type {HTMLSelectElement} */ (e.target).value), expanded: new Set() })}>
      ${view.levels.map((l) => {
        const c = cover.get(l.level);
        const pct = c?.total ? Math.round((100 * c.covered) / c.total) : 0;
        return html`<option key=${l.level} value=${String(l.level)}>
          ${levelName(l)} (${pct}%)${l.level === view.defaultLevel ? ' · default' : ''}</option>`;
      })}
    </select>
  </label>`;
}

Object.assign(window, { __poc: { measure: (/** @type {number} */ px) => measureTitles(document, px) } });
render(html`<${App} />`, /** @type {HTMLElement} */ (document.getElementById('app')));
