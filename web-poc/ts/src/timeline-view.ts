// Timeline view (screen 1): weekly completions with a draggable range window,
// one lane per container, and the "Now" column. `data-brush="history"` marks
// the histogram the shell's drag gesture reads.

import type { Lane } from '../shared/time.js';
import { timeTicks } from '../shared/time.js';
import { markHeight, NOW_WIDTH, pct, type TimelineView } from '../shared/timeline.js';
import { type Html, html } from './html.ts';

type Range = { start: number; end: number };

export function timelineView(view: TimelineView): Html {
  const max = Math.max(1, ...view.weeks.map((w) => w.count));
  const width = 100 / Math.max(view.weeks.length, 1);
  const win = `left:${pct(view.range.start, view.history)}%;width:${pct(view.range.end, view.history) - pct(view.range.start, view.history)}%`;
  return html`
    <div class="split" style="--aside:${NOW_WIDTH}px">
      <div class="main">
        <div class="h2">Completed issues per week
          <span class="sub">drag to choose the range below${view.range.start !== view.history.start && html` · <span class="link"
            data-range="${view.history.start}-${view.history.end}">whole history</span>`}</span></div>
        <div class="hist" data-brush="history">
          ${view.weeks.map((w, i) => html`<div class="wk"
            style="left:calc(${i * width}% + 1px);width:calc(${width}% - 2px);height:${w.count ? Math.max(2, (w.count / max) * 56) : 1}px"></div>`)}
          <div class="window" style="${win}"></div>
        </div>
        ${axis(view.history)}
        <div class="h2" style="margin:6px 0 4px">Closed work by container
          <span class="sub">${view.lanes.length} with work closed in the range · one mark per day, taller means more closed</span></div>
        <div style="display:grid;grid-template-columns:260px minmax(0,1fr)"><span></span>${axis(view.range)}</div>
        <div class="lanes">
          ${view.lanes.map((l) => lane(l, l.container?.label ?? '', view.range))}
          ${view.ungrouped && lane(view.ungrouped, `Ungrouped · ${view.ungrouped.total}`, view.range)}
          ${view.notStarted.length > 0 && html`<div class="notstarted">Not started in this range · ${view.notStarted.length} containers,
            ${view.notStarted.reduce((n, l) => n + l.open, 0)} open issues:
            ${view.notStarted.map((l, i) => html`<span class="link" data-container="${l.key}">${i ? ', ' : ' '}${l.container?.label} (${l.open})</span>`)}</div>`}
        </div>
      </div>
      <aside class="now">
        <div class="h2">Now <span class="sub">${view.openCount} open of ${view.total}</span></div>
        ${view.now.map((s) => html`<section>
          <h3 class="s-${s.key}">${s.label} · ${s.count}</h3>
          ${s.cards.map((n) => html`<div class="nowcard">
            <div class="nm">${n.type ?? ''} ${n.short_id}${n.assignee ? ` · ${n.assignee}` : ''}</div>
            <div class="nt" title="${n.label}">${n.label}</div></div>`)}
          ${s.groups.map((g) => html`<div class="nowcount">
            <span class="nt">${g.container?.label ?? 'Ungrouped'}</span><span class="muted">${g.count}</span></div>`)}
        </section>`)}
        <p><span class="link" data-view="graph">Open the dependency graph</span></p>
      </aside>
    </div>`;
}

function lane(l: Lane, name: string, range: Range): Html {
  return html`
    <div class="lane${l.container ? '' : ' ungrouped'}" ${l.container ? html`data-container="${l.key}"` : null}>
      <div class="name"><span class="t" title="${name}">${name}</span><span class="muted">${l.total}</span></div>
      <div class="track">
        ${l.days.length > 0 && html`<div class="span${l.open ? ' open' : ''}"
          style="left:${pct(l.first, range)}%;width:${(l.open ? 100 : pct(l.last, range)) - pct(l.first, range)}%"></div>`}
        ${l.days.map((d) => html`<div class="mark" style="left:${pct(d.day, range)}%;height:${markHeight(d.count)}px" title="${d.count} closed"></div>`)}
        ${l.open > 0 && html`<div class="openmark" title="${l.open} open"></div>`}
      </div>
    </div>`;
}

function axis(range: Range): Html {
  return html`<div class="axis">${timeTicks(range, 900, 70).map(
    (t) => html`<span class="tick" style="left:${pct(t.at, range)}%">${t.label}</span>`,
  )}</div>`;
}
