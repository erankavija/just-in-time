// Timeline view (screen 1): weekly completions with a draggable range window,
// one lane per container, and the "Now" column.

import htm from 'htm';
import { h } from 'preact';
import { useState } from 'preact/hooks';
import { brushRange } from '../shared/brush.js';
import { cardRoute } from '../shared/routes.js';
import { styleClass, styleOf } from '../shared/states.js';
import { MIN_TRACK, markHeight, NOT_STARTED_OPEN, NOW_WIDTH, pct } from '../shared/timeline.js';
import { CopyButton } from './copy-button.js';
import { Go } from './go.js';
import { TypeChip } from './legend-view.js';
import { StateChip, StateLegend } from './state-view.js';

const html = htm.bind(h);

/** Percent of the axis past which a tick's label hangs left of its line. */
const END_TICK = 90;
/** A mark's width, px, as the stylesheet draws it. */
const MARK = 3;
/** A mark's left edge at `p` percent of the track, the mark's width kept inside it. @param {number} p */
const markLeft = (p) => `calc(${p}% - ${(p * MARK) / 100}px)`;

/** @typedef {import('../shared/timeline.js').TimelineView} TimelineView */
/** @typedef {import('../shared/time.js').Lane} Lane */
/** @typedef {import('../shared/params.js').Params} Params */

/** @param {{view: TimelineView, update: (p: Partial<Params>) => void}} props */
export function TimelineView({ view, update }) {
  const [drag, setDrag] = useState(/** @type {{x0: number, x1: number} | null} */ (null));
  const max = Math.max(1, ...view.weeks.map((w) => w.count));
  const width = 100 / Math.max(view.weeks.length, 1);
  const x = (/** @type {PointerEvent} */ e) => e.clientX - /** @type {HTMLElement} */ (e.currentTarget).getBoundingClientRect().left;
  const end = (/** @type {PointerEvent} */ e) => {
    const r = drag && brushRange(drag.x0, x(e), /** @type {HTMLElement} */ (e.currentTarget).clientWidth, view.history);
    setDrag(null);
    if (r) update(r);
  };
  const win = drag
    ? { left: `${Math.min(drag.x0, drag.x1)}px`, width: `${Math.abs(drag.x1 - drag.x0)}px` }
    : {
        left: `${pct(view.range.start, view.history)}%`,
        width: `${pct(view.range.end, view.history) - pct(view.range.start, view.history)}%`,
      };
  const lane = (/** @type {Lane} */ l, /** @type {string} */ name) => html`
    <div class=${`lane${l.container ? '' : ' ungrouped'}`} key=${l.key}
      onClick=${() => l.container && update({ view: 'container', id: l.container.id, from: null, to: null, sel: null, tab: null })}>
      <div class="name"><span class="t" title=${name}>${name}</span><span class="muted" title="closed in the range">${l.closed}</span></div>
      <div class="track">
        ${
          l.days.length > 0 &&
          html`<div class=${`span${l.open ? ' open' : ''}`}
          style=${{ left: `${pct(l.first, view.range)}%`, width: `${(l.open ? 100 : pct(l.last, view.range)) - pct(l.first, view.range)}%` }} />`
        }
        ${l.days.map(
          (d) => html`<div class="mark" key=${d.day}
          style=${{ left: markLeft(pct(d.day, view.range)), height: `${markHeight(d.count)}px` }} title=${`${d.count} closed`} />`,
        )}
        ${l.open > 0 && html`<div class="openmark" title=${`${l.open} open`} />`}
      </div>
    </div>`;
  return html`
    <div class="split" style=${{ '--aside': `${NOW_WIDTH}px` }}>
      <div class="main">
        <div class="h2">Completed issues per week
          <span class="sub">drag to choose the range below${view.range.start !== view.history.start && html` · <${Go} to=${{ from: view.history.start, to: view.history.end }}>whole history<//>`}</span></div>
        <div class="hist" onPointerDown=${(/** @type {PointerEvent} */ e) => {
          /** @type {HTMLElement} */ (e.currentTarget).setPointerCapture(e.pointerId);
          setDrag({ x0: x(e), x1: x(e) });
        }}
          onPointerMove=${(/** @type {PointerEvent} */ e) => drag && setDrag({ ...drag, x1: x(e) })} onPointerUp=${end}>
          ${view.weeks.map(
            (w, i) => html`<div class="wk" key=${w.start}
            style=${{ left: `calc(${i * width}% + 1px)`, width: `calc(${width}% - 2px)`, height: `${w.count ? Math.max(2, (w.count / max) * 56) : 1}px` }} />`,
          )}
          <div class="window" style=${win} />
        </div>
        <${Axis} ticks=${view.historyTicks} />
        <div class="h2 section-title">Closed work by container
          <span class="sub">${view.lanes.length} with work closed in the range · one mark per day, taller means more closed</span></div>
        <div class="lanes" style=${{ '--label': `${view.labelWidth}px`, '--track': `minmax(${MIN_TRACK}px, 1fr)` }}>
          <div class="lane axisrow"><span class="name" /><${Axis} ticks=${view.rangeTicks} /></div>
          ${view.lanes.map((l) => lane(l, l.container?.label ?? ''))}
          ${view.ungrouped && lane(view.ungrouped, 'Ungrouped')}
          ${
            view.notStarted.length > 0 &&
            html`<details class="notstarted" open=${view.notStarted.length <= NOT_STARTED_OPEN}>
            <summary class="h2">Not started in this range <span class="sub">· ${view.notStartedSummary}</span></summary>
            ${view.notStarted.map(
              (l) => html`<div class=${`lane idle ${view.tones.tone(l.container?.type)}`} key=${l.key}
              onClick=${() => update({ view: 'container', id: l.key, from: null, to: null, sel: null, tab: null })}>
              <div class="name"><span class="sid">${l.container?.short_id}</span><${TypeChip} type=${l.container?.type} tones=${view.tones} />
                <span class="t" title=${l.container?.label}>${l.container?.label}</span><span class="muted">${l.open} open · not started</span></div>
            </div>`,
            )}
          </details>`
          }
        </div>
      </div>
      <aside class="now">
        <div class="h2">Now <span class="sub">${view.openCount} open of ${view.total}</span></div>
        <${StateLegend} styles=${view.nowStyles} />
        ${view.now.map(
          (s) => html`<section key=${s.key}>
          <h3><${StateChip} style=${s.key} /> · ${s.count}</h3>
          ${s.cards.map(
            (n) => html`<div class="nowcard" key=${n.id}>
            <button type="button" class="stretch" aria-label=${`Open ${n.short_id}: ${n.label}`} onClick=${() => update(cardRoute.now(n))} />
            <div class="nm"><${StateChip} style=${styleOf(n.state, n.blocked)} /><span class="t">${n.type ?? ''}</span><${CopyButton} text=${n.short_id} class="sid" />${n.assignee && html`<span class="t">· ${n.assignee}</span>`}</div>
            <div class="nt" title=${n.label}>${n.label}</div></div>`,
          )}
          ${s.groups.map(
            (g) => html`<div class=${`nowcount ${styleClass(s.key)}`} key=${g.container?.id ?? 'ungrouped'}>
            <span class="nt">${g.container?.label ?? 'Ungrouped'}</span><span class="muted">${g.count}</span></div>`,
          )}
        </section>`,
        )}
        <p><${Go} to=${{ view: 'graph' }}>Open the dependency graph</${Go}></p>
      </aside>
    </div>`;
}

/** @param {{ticks: TimelineView['rangeTicks']}} props */
function Axis({ ticks }) {
  return html`<div class="axis">${ticks.map(
    // A tick near the end hangs its label to the left of its line, inside the axis.
    (t) => html`<span class=${`tick${t.pct > END_TICK ? ' end' : ''}`} key=${t.at}
      style=${t.pct > END_TICK ? { right: `${100 - t.pct}%` } : { left: `${t.pct}%` }}>${t.label}</span>`,
  )}</div>`;
}
