// Open-work graph view: the dependency DAG of unfinished issues, as cards or
// as groups at one declared level. A plain function from the prepared view to
// HTML; `data-toggle` names the group a click expands or collapses.

import { edgePath } from '../shared/layout.js';
import { type Group, type GraphNode, groupKey } from '../shared/model.js';
import { type OpenWorkView, stateCounts } from '../shared/openwork.js';
import { type Html, html } from './html.ts';

export function openWorkGraph(view: OpenWorkView, font: number): Html {
  const { scene, layout, geometry: g, work } = view;
  const at = (key: string) => layout.positions.get(key) ?? { x: 0, y: 0 };
  const groupOf = new Map(
    scene.mode === 'groups' ? scene.groups.flatMap((gr) => gr.members.map((m) => [m.id, groupKey(gr)])) : [],
  );
  const box = (key: string) =>
    `left:${at(key).x}px;top:${at(key).y}px;width:${g.width}px;height:${g.height}px`;
  return html`
    <div class="stage" style="width:${layout.width}px;height:${layout.height}px;transform:scale(${layout.scale});--font:${font}px">
      <svg class="edges" width="${layout.width}" height="${layout.height}">
        ${scene.edges.map(
          (e) => html`<path d="${edgePath(at(e.from), at(e.to), g)}" style="stroke-width:${1.5 + Math.log2(e.weight)}"/>`,
        )}
      </svg>
      ${scene.nodes.map((n) =>
        n.kind === 'card' && n.issue
          ? card(n.issue, box(n.key), work.closedDeps.get(n.key) ?? 0, groupOf.get(n.key))
          : n.group
            ? groupNode(n.group, box(n.key))
            : null,
      )}
    </div>`;
}

function card(issue: GraphNode, style: string, closed: number, group: string | undefined): Html {
  return html`
    <div class="node card s-${issue.state}${issue.blocked ? ' blocked' : ''}${group ? ' member' : ''}"
      style="${style}" title="${issue.label}" ${group ? html`data-toggle="${group}"` : null}>
      <div class="meta">
        <span class="sid">${issue.short_id}</span>
        <span class="state">${issue.blocked ? 'blocked' : issue.state}</span>
        <span class="type">${issue.type ?? ''}</span>
        ${closed > 0 && html`<span class="closed" title="closed dependencies">${closed} closed</span>`}
      </div>
      <div class="title" data-title>${issue.label}</div>
    </div>`;
}

function groupNode(group: Group, style: string): Html {
  const c = group.container;
  return html`
    <div class="node group${c ? '' : ' ungrouped'}" style="${style}" data-toggle="${groupKey(group)}">
      <div class="meta">
        ${c && html`<span class="sid">${c.short_id}</span>`}
        <span>${group.members.length} open</span>
        ${stateCounts(group).map(({ state, count }) => html`<span>${count} ${state}</span>`)}
      </div>
      <div class="title" data-title>${c ? c.label : 'Ungrouped'}</div>
    </div>`;
}
