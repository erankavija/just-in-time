// Open-work graph view: the dependency DAG of unfinished issues, as cards or
// as groups at one declared level, each expanded group a framed sub-DAG. A
// plain function of the prepared view.
// Drawn at full size; a layout larger than the canvas scrolls.

import { h } from 'preact';
import htm from 'htm';
import { edgePath } from '../shared/layout.js';
import { groupKey } from '../shared/model.js';
import { frameKeys, stateCounts } from '../shared/openwork.js';
import { CopyButton } from './copy-button.js';

const html = htm.bind(h);

/** @typedef {import('../shared/openwork.js').OpenWorkView} OpenWorkView */
/** @typedef {import('../shared/model.js').GraphNode} GraphNode */
/** @typedef {import('../shared/scene.js').Frame} Frame */
/** @typedef {import('../shared/scene.js').Box} Box */
/** @typedef {import('../shared/model.js').Group} Group */

/**
 * @param {{view: OpenWorkView, font: number, onToggle: (key: string) => void, onCollapse: (keys: Set<string>) => void,
 *   onSelect: (issue: GraphNode) => void, selected: string|null}} props
 */
export function OpenWorkGraph({ view, font, onToggle, onCollapse, onSelect, selected }) {
  const { scene, layout, geometry: g, work } = view;
  const at = (/** @type {string} */ key) => /** @type {Box} */ (layout.boxes.get(key));
  const box = (/** @type {string} */ key) => ({
    left: `${at(key).x}px`,
    top: `${at(key).y}px`,
    width: `${at(key).width}px`,
    height: `${at(key).height}px`,
  });
  return html`<div class="sizer" style=${{ width: `${layout.width}px`, height: `${layout.height}px` }}>
    <div class="stage" data-orient=${g.orientation} style=${{
      width: `${layout.width}px`,
      height: `${layout.height}px`,
      '--font': `${font}px`,
      '--head': `${g.frameHead}px`,
    }}>
      ${scene.frames.map((f) => html`<${FrameBox} key=${f.key} frame=${f} style=${box(f.key)} onCollapse=${() => onCollapse(frameKeys(scene, f.key))} />`)}
      <svg class="edges" width=${layout.width} height=${layout.height}>
        ${scene.edges.map(
          (e) => html`<path key=${`${e.from}>${e.to}`} d=${edgePath(at(e.from), at(e.to), g)}
            style=${{ strokeWidth: 1.5 + Math.log2(e.weight) }} />`,
        )}
      </svg>
      ${scene.nodes.map((n) =>
        n.kind === 'card'
          ? html`<${Card} key=${n.key} issue=${n.issue} style=${box(n.key)} frame=${n.frame}
              closed=${work.closedDeps.get(n.key) ?? 0} onSelect=${onSelect} selected=${selected === n.key} />`
          : html`<${GroupNode} key=${n.key} group=${n.group} style=${box(n.key)} frame=${n.frame} onToggle=${onToggle} />`,
      )}
    </div></div>`;
}

/** @param {{issue: GraphNode, style: object, closed: number, frame: string|null, onSelect: (i: GraphNode) => void, selected: boolean}} props */
function Card({ issue, style, closed, frame, onSelect, selected }) {
  return html`
    <div class=${`node card s-${issue.state}${issue.blocked ? ' blocked' : ''}${selected ? ' picked' : ''}`}
      style=${style} title=${issue.label} data-frame=${frame ?? undefined}>
      <button type="button" class="stretch" aria-label=${`Show ${issue.short_id}: ${issue.label}`} onClick=${() => onSelect(issue)} />
      <div class="meta">
        <${CopyButton} text=${issue.short_id} class="sid" />
        ${issue.type && html`<span class="type">${issue.type}</span>`}
        <span class="state">${issue.blocked ? 'blocked' : issue.state}</span>
        ${closed > 0 && html`<span class="closed" title="closed dependencies">${closed} closed</span>`}
      </div>
      <div class="title" data-title>${issue.label}</div>
    </div>`;
}

/** @param {{group: Group, style: object, frame: string|null, onToggle: (key: string) => void}} props */
function GroupNode({ group, style, frame, onToggle }) {
  const c = group.container;
  return html`
    <div class=${`node group${c ? '' : ' ungrouped'}`} style=${style} data-key=${groupKey(group)} data-frame=${frame ?? undefined}>
      <button type="button" class="stretch" aria-label=${`Expand ${c ? c.label : 'Ungrouped'}`}
        onClick=${() => onToggle(groupKey(group))} />
      <div class="meta">
        ${c && html`<${CopyButton} text=${c.short_id} class="sid" />`}
        <span class="count">${c?.type ? `${c.type} · ` : ''}${group.members.length} open</span>
        <span class="counts">${stateCounts(group).map(({ state, count }) => `${count} ${state}`).join('  ')}</span>
      </div>
      <div class="title" data-title>${c ? c.label : 'Ungrouped'}</div>
    </div>`;
}

/** An expanded group's frame: a shaded box behind its members, with a header that collapses it. @param {{frame: Frame, style: object, onCollapse: () => void}} props */
function FrameBox({ frame, style, onCollapse }) {
  const c = frame.group.container;
  const name = c ? c.label : 'Ungrouped';
  return html`<div class="frame" style=${style} data-key=${frame.key} data-frame=${frame.frame ?? undefined}>
    <div class="fhead">
      ${c && html`<${CopyButton} text=${c.short_id} class="sid" />`}
      ${c?.type && html`<span class="type">${c.type}</span>`}
      <span class="ftitle" title=${name}>${name}</span>
      <button type="button" class="x" aria-label=${`Collapse ${name}`} title="Collapse" onClick=${onCollapse}>×</button>
    </div>
  </div>`;
}
