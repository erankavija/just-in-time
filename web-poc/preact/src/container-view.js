// Container-in-time view (screen 2): the container's issues as bars from claim
// to close, dependency lines between them, and the selected issue's details.

import { h } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import htm from 'htm';
import { brushRange, zoomIn, zoomOut } from '../shared/brush.js';
import { DETAIL_WIDTH, ROW_HEIGHT } from '../shared/container.js';
import { NARROW } from '../shared/params.js';
import { formatTime } from '../shared/time.js';
import { Artifacts, DocRow } from './artifacts-view.js';
import { Gates } from './gates-view.js';
import { Markdown } from './markdown-view.js';

const html = htm.bind(h);

/** @typedef {import('../shared/container.js').ContainerView} ContainerView */
/** @typedef {import('../shared/params.js').Params} Params */

/**
 * @param {{view: ContainerView, update: (p: Partial<Params>) => void, api: string,
 *   snapshot: import('../shared/api.js').Snapshot, tab: Params['tab']}} props
 */
export function ContainerView({ view, update, api, snapshot, tab }) {
  const [drag, setDrag] = useState(/** @type {{x0: number, x1: number} | null} */ (null));
  const c = view.container;
  const sel = view.detail?.rec.id ?? null;
  const x = (/** @type {PointerEvent} */ e) =>
    e.clientX - /** @type {HTMLElement} */ (e.currentTarget).getBoundingClientRect().left;
  const end = (/** @type {PointerEvent} */ e) => {
    const r = drag && brushRange(drag.x0, x(e), view.plotWidth, view.range);
    setDrag(null);
    if (r) update(r);
  };
  const out = zoomOut(view.range, view.full);
  const aside = useRef(/** @type {HTMLElement|null} */ (null));
  // Stacked below the plot on a narrow screen, the details scroll into view on selection.
  useEffect(() => {
    if (sel && innerWidth < NARROW) aside.current?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }, [sel]);
  return html`
    <div class="split" style=${{ '--aside': `${DETAIL_WIDTH}px` }}>
      <div class="main">
        <div class="mono muted"><span class="link" onClick=${() => update({ view: 'timeline', id: null, from: null, to: null, sel: null })}>All containers</span> / ${c.short_id}</div>
        <div class="h2" style=${{ fontSize: '16px', margin: '4px 0' }}>${c.label}
          <span class="sub mono">${c.type} ${c.short_id} · ${view.bars.length} issues</span></div>
        <nav class="tabs">${(/** @type {const} */ (['time', 'artifacts'])).map((t) => html`<a key=${t} class=${tab === t ? 'on' : ''}
          onClick=${() => update({ tab: t })}>${t === 'time' ? 'Time' : 'Artifacts'}</a>`)}</nav>
        ${tab === 'artifacts' ? html`<${Artifacts} snapshot=${snapshot} rootId=${c.id}
          open=${(/** @type {string} */ id, /** @type {string} */ path) => update({ view: 'doc', id, path, frag: '' })} />` : html`
        <div class="tools muted">Bars run from claim to close; hatched bars have no claim time. Drag with a mouse to zoom.
          <button type="button" onClick=${() => update(zoomIn(view.range))}>Zoom in</button>
          ${view.zoomed && html`<button type="button" onClick=${() => update(out ?? { from: null, to: null })}>Zoom out</button>
            <button type="button" onClick=${() => update({ from: null, to: null })}>Reset</button>`}</div>
        <div class="hscroll">
        <div class="axis" style=${{ width: `${view.plotWidth}px` }}>${view.ticks.map(
          (t) => html`<span class="tick" key=${t.at} style=${{ left: `${t.x}px` }}>${t.label}</span>`,
        )}</div>
        <div class="plot" style=${{ width: `${view.plotWidth}px` }}
          onPointerDown=${(/** @type {PointerEvent} */ e) => e.pointerType === 'mouse' && setDrag({ x0: x(e), x1: x(e) })}
          onPointerMove=${(/** @type {PointerEvent} */ e) => drag && setDrag({ ...drag, x1: x(e) })} onPointerUp=${end}>
          <div style=${{ position: 'relative', height: `${view.height + ROW_HEIGHT}px` }}>
            ${view.ticks.map((t) => html`<div class="grid" key=${t.at} style=${{ left: `${t.x}px` }} />`)}
            <svg width=${view.plotWidth} height=${view.height}>
              ${view.edges.map((e) => html`<path key=${`${e.from}>${e.to}`} class=${e.selected ? 'sel' : ''} d=${e.path} />`)}
            </svg>
            ${view.bars.map((b) => html`<div class="barrow" key=${b.rec.id} style=${{ top: `${b.y}px` }}>
              <div class=${`bar-i${b.inferred ? ' inferred' : ''}${b.open ? ' open' : ''}${b.rec.id === sel ? ' sel' : ''}`}
                style=${{ left: `${b.left}px`, width: `${b.width}px` }} title=${b.rec.title}
                onPointerDown=${(/** @type {Event} */ e) => e.stopPropagation()} onClick=${() => update({ sel: b.rec.id })}>
                ${b.inside && html`<span class="lbl">${b.rec.short_id}  ${b.rec.title}</span>`}
                ${b.rec.id === sel && b.gateXs.map((g) => html`<span class="gate" key=${g.key} title=${g.key} style=${{ left: `${g.x - b.left}px` }} />`)}
              </div>
              ${!b.inside && html`<div class="blabel" onPointerDown=${(/** @type {Event} */ e) => e.stopPropagation()}
                onClick=${() => update({ sel: b.rec.id })} style=${b.labelLeft
                  ? { left: `${b.left + b.width}px`, right: '0' }
                  : { left: '0', width: `${b.left}px`, textAlign: 'right' }}><span class="c"><span class="mono muted">${b.rec.short_id}</span> ${b.rec.title}</span></div>`}
            </div>`)}
            ${view.closedX !== null && html`<div class="closemark" title="container closed" style=${{ left: `${view.closedX - 5}px`, top: `${view.height + 8}px` }} />`}
            ${drag && html`<div class="window" style=${{ left: `${Math.min(drag.x0, drag.x1)}px`, width: `${Math.abs(drag.x1 - drag.x0)}px` }} />`}
          </div>
        </div>
        </div>`}
      </div>
      ${tab === 'time' && html`<aside class="detail" ref=${aside}>${view.detail ? html`<${Detail} detail=${view.detail} update=${update} api=${api} />` : html`<p class="muted">Select a bar to see its times and dependencies.</p>`}</aside>`}
    </div>`;
}

/** Dependencies listed in the detail pane before "and N more". */
const SHORT_LIST = 5;

/** @param {{detail: NonNullable<ContainerView['detail']>, update: (p: Partial<Params>) => void, api: string}} props */
function Detail({ detail, update, api }) {
  const r = detail.rec;
  /** @param {{title: string, items: typeof detail.dependsOn}} p */
  const list = ({ title, items }) =>
    items.length > 0 &&
    html`<h4>${title} · ${items.length}</h4>${items.slice(0, SHORT_LIST).map((d) => html`<div key=${d.id} class="dep">
      <span class="mono link" onClick=${() => update({ sel: d.id })}>${d.short_id}</span> ${d.title} <span class="muted">${d.state}</span></div>`)}
    ${items.length > SHORT_LIST && html`<div class="muted dep">and ${items.length - SHORT_LIST} more</div>`}`;
  return html`
    <div class="mono muted">${detail.type ?? ''} ${r.short_id}</div>
    <div class="h2" style=${{ fontSize: '15px', marginTop: '4px' }}>${r.title}</div>
    <div class="status">${[r.state, r.assignee ?? 'unassigned', r.priority].join(' · ')}</div>
    <${Markdown} source=${r.description} />
    ${(r.documents ?? []).length > 0 && html`<h4>Documents · ${r.documents?.length}</h4>${r.documents?.map((d) => html`<${DocRow} key=${d.path}
      doc=${d} shortId=${r.short_id} onOpen=${() => update({ view: 'doc', id: r.short_id, path: d.path, frag: '' })} />`)}`}
    ${list({ title: 'Depends on', items: detail.dependsOn })}
    ${list({ title: 'Unblocks', items: detail.unblocks })}
    <${Gates} key=${r.id} rec=${r} api=${api} />
    <details>
      <summary>Time and labels</summary>
      <div class="ev">${detail.events.map((e) => html`<span class="mono muted">${formatTime(e.at)}</span><span>${e.text}</span>`)}</div>
      <div class="chips mono">${r.labels.map((t) => html`<span key=${t}>${t}</span>`)}</div>
    </details>`;
}
