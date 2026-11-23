// Container-in-time view (screen 2): the container's issues as bars from claim
// to close, dependency lines between them, and the selected issue's details.
// `data-brush="container"` marks the plot the shell's drag gesture reads.

import { type ContainerView, DETAIL_WIDTH, ROW_HEIGHT } from '../shared/container.js';
import { formatTime } from '../shared/time.js';
import { type Html, html } from './html.ts';

type Detail = NonNullable<ContainerView['detail']>;

export function containerView(view: ContainerView): Html {
  const c = view.container;
  const sel = view.detail?.rec.id ?? null;
  return html`
    <div class="split" style="--aside:${DETAIL_WIDTH}px">
      <div class="main">
        <div class="mono muted"><span class="link" data-view="timeline">All containers</span> / ${c.short_id}</div>
        <div class="h2" style="font-size:16px;margin:4px 0">${c.label}
          <span class="sub mono">${c.type} ${c.short_id} · ${view.bars.length} issues</span></div>
        <div class="tools muted">Bars run from claim to close; hatched bars have no claim time. Drag across the bars to zoom.
          ${view.zoomed && html`<button type="button" data-zoom="out">Zoom out</button>
            <button type="button" data-zoom="reset">Reset</button>`}</div>
        <div class="axis" style="width:${view.plotWidth}px">${view.ticks.map(
          (t) => html`<span class="tick" style="left:${t.x}px">${t.label}</span>`,
        )}</div>
        <div class="plot" style="width:${view.plotWidth}px" data-brush="container">
          <div style="position:relative;height:${view.height + ROW_HEIGHT}px">
            ${view.ticks.map((t) => html`<div class="grid" style="left:${t.x}px"></div>`)}
            <svg width="${view.plotWidth}" height="${view.height}">
              ${view.edges.map((e) => html`<path class="${e.selected ? 'sel' : ''}" d="${e.path}"/>`)}
            </svg>
            ${view.bars.map((b) => html`<div class="barrow" style="top:${b.y}px">
              <div class="bar-i${b.inferred ? ' inferred' : ''}${b.open ? ' open' : ''}${b.rec.id === sel ? ' sel' : ''}"
                style="left:${b.left}px;width:${b.width}px" title="${b.rec.title}" data-sel="${b.rec.id}">
                ${b.inside && html`<span class="lbl">${b.rec.short_id}  ${b.rec.title}</span>`}
                ${b.rec.id === sel && b.gateXs.map((g) => html`<span class="gate" title="${g.key}" style="left:${g.x - b.left}px"></span>`)}
              </div>
              ${!b.inside && html`<div class="blabel" data-sel="${b.rec.id}" style="${b.labelLeft
                ? `left:${b.left + b.width}px;right:0`
                : `left:0;width:${b.left}px;text-align:right`}"><span class="c"><span class="mono muted">${b.rec.short_id}</span> ${b.rec.title}</span></div>`}
            </div>`)}
            ${view.closedX !== null && html`<div class="closemark" title="container closed" style="left:${view.closedX - 5}px;top:${view.height + 8}px"></div>`}
          </div>
        </div>
      </div>
      <aside class="detail">${view.detail ? detail(view.detail) : html`<p class="muted">Select a bar to see its times and dependencies.</p>`}</aside>
    </div>`;
}

function detail(d: Detail): Html {
  const r = d.rec;
  const list = (title: string, items: Detail['dependsOn']) => html`<h4>${title} · ${items.length}</h4>${items.map(
    (i) => html`<div style="font-size:12px;margin-bottom:4px">
      <span class="mono link" data-sel="${i.id}">${i.short_id}</span> ${i.title} <span class="muted">${i.state}</span></div>`,
  )}`;
  return html`
    <div class="mono muted">${d.type ?? ''} ${r.short_id}</div>
    <div class="h2" style="font-size:15px;margin-top:4px">${r.title}</div>
    <div class="chips mono">${[r.state, r.priority, r.assignee, ...r.labels].filter(Boolean).map((t) => html`<span>${t}</span>`)}</div>
    <h4>Time</h4>
    <div class="ev">${d.events.map((e) => html`<span class="mono muted">${formatTime(e.at)}</span><span>${e.text}</span>`)}</div>
    ${list('Depends on', d.dependsOn)}
    ${list('Unblocks', d.unblocks)}
    <h4>Description</h4><div class="desc">${r.description}</div>`;
}
