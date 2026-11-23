// Drag-to-select a time range: the shared gesture of the timeline window and
// the container view's zoom.

/** Drags narrower than this many px are clicks. */
export const MIN_DRAG = 4;

/**
 * The time range between two x positions over an element showing `domain`, or
 * null for a click.
 * @param {number} x0
 * @param {number} x1
 * @param {number} width
 * @param {{start: number, end: number}} domain
 */
export function brushRange(x0, x1, width, domain) {
  if (Math.abs(x1 - x0) < MIN_DRAG || width <= 0) return null;
  const at = (/** @type {number} */ x) =>
    domain.start + (Math.min(Math.max(x, 0), width) / width) * (domain.end - domain.start);
  return { from: Math.round(at(Math.min(x0, x1))), to: Math.round(at(Math.max(x0, x1))) };
}

/**
 * `range` narrowed twofold about its center.
 * @param {{start: number, end: number}} range
 */
export function zoomIn(range) {
  const quarter = (range.end - range.start) / 4;
  return { from: Math.round(range.start + quarter), to: Math.round(range.end - quarter) };
}

/**
 * `range` widened twofold about its center, clipped to `full`.
 * @param {{start: number, end: number}} range
 * @param {{start: number, end: number}} full
 */
export function zoomOut(range, full) {
  const half = range.end - range.start;
  const center = (range.start + range.end) / 2;
  const from = Math.max(full.start, center - half);
  const to = Math.min(full.end, center + half);
  return from <= full.start && to >= full.end ? null : { from, to };
}
