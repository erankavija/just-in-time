// Container view (screen 2): the container's own detail (Overview), its issues
// as bars from claim to close with dependency lines (Time), and the documents
// under it (Artifacts).

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { ORIGIN } from '../shared/api.js';
import { brushRange, zoomIn, zoomOut } from '../shared/brush.js';
import { cuePlace, DETAIL_WIDTH, ROW_HEIGHT } from '../shared/container.js';
import { NARROW } from '../shared/params.js';
import { STATE_LABEL, styleClass } from '../shared/states.js';
import { Artifacts } from './artifacts-view.js';
import { CopyButton } from './copy-button.js';
import { Go } from './go.js';
import { IssueDetail, useIssueDetail } from './issue-detail.js';
import { StateLegend } from './state-view.js';
import { useVisibleSpan } from './visible-span.js';

const html = htm.bind(h);

const TABS = /** @type {const} */ ([
  ['overview', 'Overview'],
  ['time', 'Time'],
  ['artifacts', 'Artifacts'],
]);

/** @typedef {import('../shared/container.js').ContainerView} ContainerView */
/** @typedef {import('../shared/params.js').Params} Params */

/**
 * @param {{view: ContainerView, update: (p: Partial<Params>) => void, params: Params,
 *   snapshot: import('../shared/api.js').Snapshot}} props
 */
export function ContainerView({ view, update, params, snapshot }) {
  const tab = view.tab;
  const [drag, setDrag] = useState(/** @type {{x0: number, x1: number} | null} */ (null));
  const c = view.container;
  const sel = view.sel;
  const detail = useIssueDetail(ORIGIN, sel);
  const x = (/** @type {PointerEvent} */ e) => e.clientX - /** @type {HTMLElement} */ (e.currentTarget).getBoundingClientRect().left;
  const end = (/** @type {PointerEvent} */ e) => {
    const r = drag && brushRange(drag.x0, x(e), view.plotWidth, view.range);
    setDrag(null);
    if (r) update(r);
  };
  const out = zoomOut(view.range, view.full);
  const aside = useRef(/** @type {HTMLElement|null} */ (null));
  const scroller = useRef(/** @type {HTMLElement|null} */ (null));
  // End marks stay within what shows of the plot, clear of a scrollbar drawn over it.
  const seen = useVisibleSpan(scroller, view.plotWidth);
  const cueOf = (/** @type {{left: number, width: number}} */ b) => cuePlace(b.left, b.width, seen);
  // Stacked below the plot on a narrow screen, the details scroll into view on selection.
  useEffect(() => {
    if (sel && innerWidth < NARROW) aside.current?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }, [sel]);
  return html`
    <div class="split" style=${{ '--aside': `${DETAIL_WIDTH}px` }}>
      <div class="main">
        <div class="mono muted"><${Go} to=${{ view: 'timeline', id: null, from: null, to: null, sel: null }}>All containers</${Go}> / ${c.short_id}</div>
        <div class="h2 page-title"><${Go} class="link-plain" to=${{ tab: 'overview' }}>${c.label}</${Go}>
          <${Go} class="sub mono link-plain" to=${{ tab: 'overview' }}>${c.type}</${Go}> <${CopyButton} text=${c.short_id} class="sid" /><span class="sub">${view.bars.length} issues</span></div>
        <nav class="tabs">${TABS.map(([t, label]) => html`<${Go} key=${t} class=${tab === t ? 'on' : ''} to=${{ tab: t }}>${label}</${Go}>`)}</nav>
        ${
          tab === 'overview'
            ? html`<div class="detail">${view.overview && html`<${IssueDetail} detail=${view.overview} update=${update} params=${params} />`}</div>`
            : tab === 'artifacts'
              ? html`<${Artifacts} snapshot=${snapshot} rootId=${c.id} params=${params} update=${update}
          open=${(/** @type {string} */ id, /** @type {string} */ path) => ({ view: 'doc', id, path, frag: '' })} />`
              : html`
        <div class="tools muted"><${StateLegend} styles=${view.styles} />
          <span>Bars run from claim to close, or from first ready while unclaimed; a dotted start has no recorded start; ◇ was never ready. Drag with a mouse to zoom.</span>
          <button type="button" onClick=${() => update(zoomIn(view.range))}>Zoom in</button>
          ${
            view.zoomed &&
            html`<button type="button" onClick=${() => update(out ?? { from: null, to: null })}>Zoom out</button>
            <button type="button" onClick=${() => update({ from: null, to: null })}>Reset</button>`
          }</div>
        <div class="hscroll" ref=${scroller}>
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
            ${view.bars.map(
              (b) => html`<div class="barrow" key=${b.rec.id} style=${{ top: `${b.y}px` }}>
              <div class=${`${b.unready ? 'unready' : 'bar-i'} ${styleClass(b.style)}${b.inferred ? ' inferred' : ''}${cueOf(b).cue === 'after' ? '' : ` cue-${cueOf(b).cue}`}${b.rec.id === sel ? ' sel' : ''}`}
                style=${b.unready ? { left: `${b.left - 5}px` } : { left: `${b.left}px`, width: `${b.width}px`, '--cue-at': `${cueOf(b).cueAt}px`, '--label-end': `${cueOf(b).labelEnd}px` }}
                title=${`${b.rec.title} · ${STATE_LABEL[b.style]}${b.unready ? ', never ready' : ''}`}
                onPointerDown=${(/** @type {Event} */ e) => e.stopPropagation()} onClick=${() => update({ sel: b.rec.id })}>
                ${b.inside && !b.unready && html`<span class="lbl">${b.rec.short_id}  ${b.rec.title}</span>`}
                ${b.rec.id === sel && b.gateXs.map((g) => html`<span class="gate" key=${g.key} title=${g.key} style=${{ left: `${g.x - b.left}px` }} />`)}
              </div>
              ${
                !b.inside &&
                html`<div class=${`blabel${b.labelLeft ? ' after' : cueOf(b).cue === 'before' ? ' before-cue' : ''}`} onPointerDown=${(/** @type {Event} */ e) => e.stopPropagation()}
                onClick=${() => update({ sel: b.rec.id })} style=${
                  b.labelLeft ? { left: `${b.left + b.width}px`, right: '0' } : { left: '0', width: `${b.left}px`, textAlign: 'right' }
                }><span class="c"><span class="mono muted">${b.rec.short_id}</span> ${b.rec.title}</span></div>`
              }
            </div>`,
            )}
            ${view.closedX !== null && html`<div class="closemark" title="container closed" style=${{ left: `${view.closedX - 5}px`, top: `${view.height + 8}px` }} />`}
            ${drag && html`<div class="window" style=${{ left: `${Math.min(drag.x0, drag.x1)}px`, width: `${Math.abs(drag.x1 - drag.x0)}px` }} />`}
          </div>
        </div>
        </div>`
        }
      </div>
      ${tab === 'time' && html`<aside class="detail" ref=${aside}>${detail ? html`<${IssueDetail} detail=${detail} update=${update} params=${params} />` : html`<p class="muted">Select a bar to see its times and dependencies.</p>`}</aside>`}
    </div>`;
}
