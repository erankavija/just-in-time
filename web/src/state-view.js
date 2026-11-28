// A state as a chip, and the legend of the states a view shows, both drawn
// from the one state definition (shared/states.js).

import htm from 'htm';
import { h } from 'preact';
import { legendOf, STATE_LABEL, styleClass } from '../shared/states.js';

const html = htm.bind(h);

/** @typedef {import('../shared/states.js').StateStyle} StateStyle */

/** One state's chip: its colour and cue, with its label. @param {{style: StateStyle, class?: string}} props */
export const StateChip = ({ style, class: cls = '' }) =>
  html`<span class=${`stchip ${styleClass(style)}${cls ? ` ${cls}` : ''}`}>${STATE_LABEL[style]}</span>`;

/** The legend of `styles`, the states on screen, each once, in legend order. @param {{styles: Iterable<StateStyle>}} props */
export function StateLegend({ styles }) {
  const entries = legendOf(styles);
  if (!entries.length) return null;
  return html`<span class="stlegend" role="list" aria-label="States">${entries.map(
    (s) => html`<span role="listitem" key=${s.key}><${StateChip} style=${s.key} /></span>`,
  )}</span>`;
}
