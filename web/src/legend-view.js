// Hierarchy legend and type chip: each declared level's tone (top band, chip
// fill, title weight, frame tint) with its types and declared icons, all read
// from the hierarchy configuration. The left bar stays the state.

import htm from 'htm';
import { h } from 'preact';
import { useState } from 'preact/hooks';

const html = htm.bind(h);

/** @typedef {import('../shared/openwork.js').LevelTones} LevelTones */

/** A type name as a chip in its level's tone, after its declared icon. @param {{type: string|null|undefined, tones: LevelTones}} props */
export function TypeChip({ type, tones }) {
  if (!type) return null;
  const icon = tones.icon(type);
  return html`<span class="type">${icon && html`<span aria-hidden="true">${icon} </span>`}${type}</span>`;
}

/** The toolbar's legend: one row per declared level. @param {{tones: LevelTones}} props */
export function Legend({ tones }) {
  // Fixed under its button: the toolbar strip scrolls sideways and would clip it.
  const [at, setAt] = useState({ top: 0, left: 0 });
  const place = (/** @type {Event} */ e) => {
    const r = /** @type {HTMLElement} */ (e.currentTarget).querySelector('summary')?.getBoundingClientRect();
    if (r) setAt({ top: r.bottom + 4, left: Math.max(8, Math.min(r.left, innerWidth - 368)) });
  };
  return html`<details class="levels" onToggle=${place}><summary>Levels</summary>
    <div class="legend-pop" style=${{ top: `${at.top}px`, left: `${at.left}px` }}>
      ${tones.legend.map(
        (row) => html`<div key=${row.level} class=${`lrow ${row.tone}`}>
        <span class="swatch" aria-hidden="true"></span><span class="muted">level ${row.level}</span>
        ${row.types.map((t) => html`<${TypeChip} key=${t.name} type=${t.name} tones=${tones} />`)}
      </div>`,
      )}
      <div class="muted">Top band, chip, and title weight: level. Left bar: state.</div>
    </div></details>`;
}
