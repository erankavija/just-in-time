// Readability probe for the card threshold: reads rendered titles from the DOM.

/**
 * @typedef {object} Measurement
 * @property {number} titles
 * @property {number} minFontPx  Smallest rendered title font size.
 * @property {number} overlaps  Pairs of intersecting title boxes.
 * @property {number} offscreen  Titles not wholly inside the viewport.
 * @property {number} truncated  Titles cut by the line clamp.
 * @property {boolean} fits  Every title at `minPx` or larger, none overlapping or off screen.
 */

/**
 * @param {ParentNode} root
 * @param {number} minPx
 * @returns {Measurement}
 */
export function measureTitles(root, minPx) {
  const titles = /** @type {HTMLElement[]} */ ([...root.querySelectorAll('[data-title]')]);
  const boxes = titles.map((t) => {
    const rect = t.getBoundingClientRect();
    const scale = cssScale(t);
    return { rect, px: parseFloat(getComputedStyle(t).fontSize) * scale, cut: t.scrollHeight > t.clientHeight + 1 };
  });
  const hit = (/** @type {DOMRect} */ a, /** @type {DOMRect} */ b) =>
    Math.min(a.right, b.right) - Math.max(a.left, b.left) > 0.5 &&
    Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top) > 0.5;
  const overlaps = boxes.reduce(
    (n, a, i) => n + boxes.slice(i + 1).filter((b) => hit(a.rect, b.rect)).length,
    0,
  );
  const offscreen = boxes.filter(
    ({ rect: r }) => r.left < -0.5 || r.top < -0.5 || r.right > innerWidth + 0.5 || r.bottom > innerHeight + 0.5,
  ).length;
  const minFontPx = Math.min(...boxes.map((b) => b.px));
  return {
    titles: titles.length,
    minFontPx,
    overlaps,
    offscreen,
    truncated: boxes.filter((b) => b.cut).length,
    fits: titles.length > 0 && minFontPx >= minPx - 0.01 && overlaps === 0 && offscreen === 0,
  };
}

/**
 * Product of the CSS transform scales on `el` and its ancestors.
 * @param {Element} el
 */
function cssScale(el) {
  /** @type {Element|null} */
  let node = el;
  let scale = 1;
  while (node) {
    const transform = getComputedStyle(node).transform;
    if (transform && transform !== 'none') scale *= new DOMMatrix(transform).a;
    node = node.parentElement;
  }
  return scale;
}
