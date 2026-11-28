// One visual style per issue state, shared by every view that shows one: the
// Time tab's bars, the Now column, graph cards, Feed chips, and the legend.
// Each style is a class `st-<key>` in states.css: a colour token plus a cue
// that does not rely on colour.

/**
 * The styles in legend order. `blocked` is derived: a not-started issue
 * (ready or backlog) whose dependencies the server reports unmet.
 */
export const STATE_STYLES = /** @type {const} */ ([
  { key: 'in_progress', label: 'In progress' },
  { key: 'gated', label: 'Gated' },
  { key: 'ready', label: 'Ready' },
  { key: 'blocked', label: 'Blocked' },
  { key: 'backlog', label: 'Backlog' },
  { key: 'done', label: 'Done' },
  { key: 'rejected', label: 'Rejected' },
  { key: 'archived', label: 'Archived' },
]);

/** @typedef {typeof STATE_STYLES[number]['key']} StateStyle */

const KEYS = new Set(STATE_STYLES.map((s) => s.key));

/** Each style's label. */
export const STATE_LABEL = /** @type {Record<StateStyle, string>} */ (Object.fromEntries(STATE_STYLES.map((s) => [s.key, s.label])));

/**
 * The style of an issue in `state`: `blocked` when it has not started and
 * `blocked` (the server's unmet-dependency flag) is set, else its state.
 * @param {string} state @param {boolean} [blocked]
 * @returns {StateStyle}
 */
export function styleOf(state, blocked = false) {
  if (blocked && (state === 'ready' || state === 'backlog')) return 'blocked';
  return KEYS.has(/** @type {StateStyle} */ (state)) ? /** @type {StateStyle} */ (state) : 'backlog';
}

/** The class that draws `style`. @param {StateStyle} style */
export const styleClass = (style) => `st-${style}`;

/** The legend entries for the styles in `present`, in legend order. @param {Iterable<StateStyle>} present */
export function legendOf(present) {
  const shown = new Set(present);
  return STATE_STYLES.filter((s) => shown.has(s.key));
}
