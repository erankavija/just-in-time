// App shell: loads the open graph once and each view's scoped reads, keeps
// view state in the URL, routes to one of the views, and offers a manual
// refresh.

import { h, render } from 'preact';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'preact/hooks';
import htm from 'htm';
import { loadAround, loadBase, loadClosed, loadCompletions, loadIssue, loadUnder, toSnapshot } from '../shared/api.js';
import { prepareContainer } from '../shared/container.js';
import { documentIndex } from '../shared/links.js';
import { measureTitles } from '../shared/measure.js';
import { chipLabel, frameKeys, graphArea, levelName, prepareOpenWork } from '../shared/openwork.js';
import { readParams, writeParams } from '../shared/params.js';
import { cardRoute } from '../shared/routes.js';
import { listKey, NO_READS, viewReads } from '../shared/reads.js';
import { prepareTimeline } from '../shared/timeline.js';
import { ContainerView } from './container-view.js';
import { BarMenu } from './bar-menu.js';
import { DocView } from './doc-view.js';
import { FeedView } from './feed-view.js';
import { GraphView } from './graph-view.js';
import { IssueView } from './issue-view.js';
import { ItemView } from './item-view.js';
import { Legend } from './legend-view.js';
import { failed, forgetLoads, loaded, useLoad } from './load.js';
import { LinkContext } from './markdown-view.js';
import { ProjectView } from './project-view.js';
import { TimelineView } from './timeline-view.js';

const html = htm.bind(h);

/** @typedef {import('../shared/api.js').Snapshot} Snapshot */
/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {{level: number, types: string[]}} Level */

function App() {
  const [params, setParams] = useState(() => readParams(location.search, location.hash));
  const [, setGeneration] = useState(0);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const canvas = useRef(/** @type {HTMLElement|null} */ (null));
  const api = params.api;

  const refresh = () => {
    forgetLoads();
    setGeneration((n) => n + 1);
  };
  const base = useLoad(`base ${api}`, () => loadBase(api));
  const loadedAt = loaded(base)?.loadedAt;
  // A view's reads wait for the base: the timeline's default range ends at its load time.
  const reads = loadedAt === undefined ? NO_READS : viewReads(params, loadedAt);
  const record = useLoad(reads.record && `issue ${api} ${reads.record}`, () => loadIssue(api, /** @type {string} */ (reads.record)));
  const around = useLoad(reads.around && `around ${api} ${reads.around}`, () => loadAround(api, /** @type {string} */ (reads.around)));
  const { list: wanted } = reads;
  const list = useLoad(listKey(wanted) && `${api} ${listKey(wanted)}`, () =>
    wanted && 'under' in wanted ? loadUnder(api, wanted.under) : loadClosed(api, /** @type {any} */ (wanted).from, /** @type {any} */ (wanted).to));
  const days = useLoad(reads.days ? `days ${api}` : null, () => loadCompletions(api));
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
  }, [Boolean(base)]);
  useEffect(() => {
    document.body.dataset.renderSeq = String(Number(document.body.dataset.renderSeq ?? 0) + 1);
  });

  /** @param {Partial<Params>} change */
  const update = (change) => {
    const next = { ...params, ...change };
    history.pushState(null, '', writeParams(next));
    setParams(next);
  };

  const asked = /** @type {[unknown, unknown][]} */ ([[base, true], [record, reads.record], [around, reads.around], [list, wanted], [days, reads.days]]);
  const pending = asked.filter(([, wants]) => wants).map(([v]) => v);
  const problem = /** @type {{error: string}|undefined} */ (pending.find(failed));
  const baseData = loaded(base);
  const complete = baseData !== undefined && !pending.includes(undefined) && !problem;
  const snapshot = useMemo(() => {
    const [r, a, l] = [loaded(record), loaded(around), loaded(list)];
    return complete && baseData ? toSnapshot(baseData, { graphs: a ? [a] : [], lists: l ? [l] : [], records: r ? [r] : [] }) : null;
  }, [complete, base, record, around, list]);
  const shell = useMemo(() => (baseData ? toSnapshot(baseData) : null), [base]);
  const documents = useMemo(() => (snapshot ? documentIndex(snapshot) : new Map()), [snapshot]);
  if (problem) return html`<div class="message">Failed to load: ${problem.error}</div>`;
  if (!shell) return html`<div class="message">Loading…</div>`;
  const ready = size.width > 0 && snapshot !== null;
  const graph = params.view === 'graph' && snapshot && ready ? prepareOpenWork(snapshot, params, graphArea(size, params.sel !== null)) : null;
  const timeline = params.view === 'timeline' && snapshot && ready ? prepareTimeline(snapshot, loaded(days)?.days ?? [], params, size) : null;
  const container = params.view === 'container' && snapshot && ready ? prepareContainer(snapshot, params, size) : null;
  const grouping = graph ?? timeline;
  /** @param {'timeline'|'graph'|'feed'|'project'} view @param {string} label */
  const tab = (view, label) => html`<a href=${writeParams({ ...params, view })} class=${params.view === view || (view === 'timeline' && ['container', 'doc', 'file', 'issue'].includes(params.view)) || (view === 'project' && params.view === 'item') ? 'on' : ''}
    onClick=${(/** @type {Event} */ e) => {
      e.preventDefault();
      update({ view, from: null, to: null, path: null, frag: '', sel: null, expanded: new Set(), kind: null, q: '', dkind: null, dtoggle: new Set() });
    }}>${label}</a>`;
  return html`
    <div class="app">
      <div class="bar one">
        <div class="strip">
        <h1>${shell.project}</h1>
        <nav>${tab('timeline', 'Timeline')}${tab('graph', 'Graph')}${tab('feed', 'Feed')}${tab('project', 'Project')}</nav>
        ${graph && html`<span class="muted">${graph.work.issues.length} open · ${graph.scene.mode}</span>`}
        ${grouping && grouping.levels.length > 0 && html`<${LevelSelect} view=${grouping} update=${update} />`}
        ${graph && html`<${Legend} tones=${graph.tones} />`}
        ${graph?.scene.frames.map((f) => html`<button type="button" key=${f.key} class="chip" onClick=${() => update(cardRoute.collapse(frameKeys(graph.scene, f.key), params.expanded))}>${chipLabel(f.key)} ×</button>`)}
        </div>
        <${BarMenu} count=${shell.total} refresh=${refresh} />
      </div>
      <${LinkContext.Provider} value=${{ base: '', issueId: null, documents, api: params.api, go: update, href: (/** @type {Partial<Params>} */ c) => writeParams({ ...params, ...c }) }}>
      <div class="canvas" ref=${canvas}>
        ${!snapshot && html`<div class="message">Loading…</div>`}
        ${graph && html`<div class="view"><${GraphView} view=${graph} params=${params} update=${update} /></div>`}
        ${snapshot && params.view === 'issue' && html`<div class="view"><${IssueView} snapshot=${snapshot} params=${params} update=${update} /></div>`}
        ${timeline && html`<div class="view"><${TimelineView} view=${timeline} update=${update} /></div>`}
        ${container && html`<div class="view"><${ContainerView} view=${container} update=${update} params=${params} snapshot=${snapshot} /></div>`}
        ${snapshot && params.view === 'feed' && html`<div class="view"><${FeedView} params=${params} update=${update} snapshot=${snapshot} /></div>`}
        ${snapshot && params.view === 'project' && html`<div class="view"><${ProjectView} params=${params} update=${update} snapshot=${snapshot} /></div>`}
        ${snapshot && params.view === 'item' && html`<div class="view"><${ItemView} params=${params} update=${update} snapshot=${snapshot} /></div>`}
        ${snapshot && (params.view === 'doc' || params.view === 'file') && html`<div class="view"><${DocView} snapshot=${snapshot} params=${params} update=${update} /></div>`}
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
