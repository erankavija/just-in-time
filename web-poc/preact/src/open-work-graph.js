// Open-work graph view: the dependency DAG of unfinished issues, as cards or
// as groups at one declared level. A plain function of the prepared view.
// Drawn at full size; a layout larger than the canvas scrolls.

import { h } from 'preact';
import htm from 'htm';
import { edgePath } from '../shared/layout.js';
import { groupKey } from '../shared/model.js';
import { stateCounts } from '../shared/openwork.js';
import { CopyButton } from './copy-button.js';

const html = htm.bind(h);

/** @typedef {import('../shared/openwork.js').OpenWorkView} OpenWorkView */
/** @typedef {import('../shared/model.js').GraphNode} GraphNode */
/** @typedef {import('../shared/model.js').Group} Group */

/**
 * @param {{view: OpenWorkView, font: number, onToggle: (key: string) => void,
 *   onSelect: (issue: GraphNode) => void, selected: string|null}} props
 */
export function OpenWorkGraph({ view, font, onToggle, onSelect, selected }) {
  const { scene, layout, geometry: g, work } = view;
  const at = (/** @type {string} */ key) => /** @type {{x: number, y: number}} */ (layout.positions.get(key));
  const groupOf = new Map(
    scene.mode === 'groups' ? scene.groups.flatMap((gr) => gr.members.map((m) => [m.id, groupKey(gr)])) : [],
  );
  const box = (/** @type {string} */ key) => ({
    left: `${at(key).x}px`,
    top: `${at(key).y}px`,
    width: `${g.width}px`,
    height: `${g.height}px`,
  });
  return html`<div class="sizer" style=${{ width: `${layout.width}px`, height: `${layout.height}px` }}>
    <div class="stage" style=${{
      width: `${layout.width}px`,
      height: `${layout.height}px`,
      '--font': `${font}px`,
    }}>
      <svg class="edges" width=${layout.width} height=${layout.height}>
        ${scene.edges.map(
          (e) => html`<path key=${`${e.from}>${e.to}`} d=${edgePath(at(e.from), at(e.to), g)}
            style=${{ strokeWidth: 1.5 + Math.log2(e.weight) }} />`,
        )}
      </svg>
      ${scene.nodes.map((n) =>
        n.kind === 'card'
          ? html`<${Card} key=${n.key} issue=${n.issue} style=${box(n.key)}
              closed=${work.closedDeps.get(n.key) ?? 0} group=${groupOf.get(n.key)} onSelect=${onSelect} selected=${selected === n.key} />`
          : html`<${GroupNode} key=${n.key} group=${n.group} style=${box(n.key)} onToggle=${onToggle} />`,
      )}
    </div></div>`;
}

/** @param {{issue: GraphNode, style: object, closed: number, group?: string, onSelect: (i: GraphNode) => void, selected: boolean}} props */
function Card({ issue, style, closed, group, onSelect, selected }) {
  return html`
    <div class=${`node card s-${issue.state}${issue.blocked ? ' blocked' : ''}${group ? ' member' : ''}${selected ? ' picked' : ''}`}
      style=${style} title=${issue.label}>
      <button type="button" class="stretch" aria-label=${`Show ${issue.short_id}: ${issue.label}`} onClick=${() => onSelect(issue)} />
      <div class="meta">
        <${CopyButton} text=${issue.short_id} class="sid" />
        <span class="state">${issue.blocked ? 'blocked' : issue.state}</span>
        <span class="type">${issue.type ?? ''}</span>
        ${closed > 0 && html`<span class="closed" title="closed dependencies">${closed} closed</span>`}
      </div>
      <div class="title" data-title>${issue.label}</div>
    </div>`;
}

/** @param {{group: Group, style: object, onToggle: (key: string) => void}} props */
function GroupNode({ group, style, onToggle }) {
  const c = group.container;
  return html`
    <div class=${`node group${c ? '' : ' ungrouped'}`} style=${style}>
      <button type="button" class="stretch" aria-label=${`Expand or collapse ${c ? c.label : 'Ungrouped'}`}
        onClick=${() => onToggle(groupKey(group))} />
      <div class="meta">
        ${c && html`<${CopyButton} text=${c.short_id} class="sid" />`}
        <span>${group.members.length} open</span>
        ${stateCounts(group).map(({ state, count }) => html`<span key=${state}>${count} ${state}</span>`)}
      </div>
      <div class="title" data-title>${c ? c.label : 'Ungrouped'}</div>
    </div>`;
}
