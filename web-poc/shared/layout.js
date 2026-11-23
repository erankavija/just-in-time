// Layered DAG layout, the PoC's replacement for dagre. Pure: keys and edges in,
// coordinates out. Connected nodes take longest-path layers ordered by
// barycenter sweeps, wrapped to the cross axis; nodes without edges, then the
// `last` nodes, pack into a grid after the layers, shaped to the available area.

/**
 * @typedef {object} Geometry
 * @property {number} width  Node width.
 * @property {number} height  Node height.
 * @property {number} gapMain  Gap between layers.
 * @property {number} gapCross  Gap between nodes of one layer.
 * @property {'lr'|'tb'} orientation  Dependencies left of (`lr`) or above (`tb`) dependents.
 */
/** @typedef {{x: number, y: number}} Point */
/** @typedef {{positions: Map<string, Point>, width: number, height: number, scale: number}} Layout */

const SWEEPS = 4;

/**
 * @param {string[]} keys  Nodes in their preferred order.
 * @param {{from: string, to: string}[]} edges  `from` is laid out before `to`.
 * @param {Set<string>} last  Keys placed at the end of the grid, edges or not.
 * @param {Geometry} geometry
 * @param {{width: number, height: number}} available
 * @returns {Layout}
 */
export function layoutDag(keys, edges, last, geometry, available) {
  const known = new Set(keys);
  const inner = edges.filter((e) => known.has(e.from) && known.has(e.to) && e.from !== e.to);
  const preds = adjacency(inner, 'to', 'from');
  const succs = adjacency(inner, 'from', 'to');
  const linked = (/** @type {string} */ k) => !last.has(k) && (preds.has(k) || succs.has(k));
  const connected = keys.filter(linked);
  const isolated = keys.filter((k) => !linked(k));
  const lr = geometry.orientation === 'lr';
  const main = lr ? geometry.width : geometry.height;
  const cross = lr ? geometry.height : geometry.width;
  const availMain = lr ? available.width : available.height;
  const availCross = lr ? available.height : available.width;
  // A layer longer than the cross axis holds wraps into consecutive layers.
  const capacity = Math.max(1, Math.floor((availCross + geometry.gapCross) / (cross + geometry.gapCross)));
  const layers = orderLayers(assignLayers(connected, preds), preds, succs, keys).flatMap((layer) =>
    Array.from({ length: Math.ceil(layer.length / capacity) }, (_, i) => layer.slice(i * capacity, (i + 1) * capacity)),
  );
  const layeredRows = Math.max(0, ...layers.map((l) => l.length));
  const extent = (/** @type {number} */ n, /** @type {number} */ size, /** @type {number} */ gap) =>
    n === 0 ? 0 : n * size + (n - 1) * gap;
  const rows = bestGridRows(isolated.length, layeredRows, (r) => {
    const cols = layers.length + Math.ceil(isolated.length / r);
    const rowCount = Math.max(layeredRows, r);
    const mainRatio = extent(cols, main, geometry.gapMain) / availMain;
    const crossRatio = extent(rowCount, cross, geometry.gapCross) / availCross;
    // Fit across first; what does not fit scrolls along the main axis.
    return Math.max(crossRatio, 1) * 1e6 + Math.max(mainRatio, crossRatio);
  });
  const grid = [...isolated.filter((k) => !last.has(k)), ...isolated.filter((k) => last.has(k))];
  const cells = [
    ...layers.flatMap((layer, col) => layer.map((key, row) => ({ key, col, row }))),
    ...grid.map((key, i) => ({ key, col: layers.length + Math.floor(i / rows), row: i % rows })),
  ];
  const cols = layers.length + Math.ceil(isolated.length / Math.max(rows, 1));
  const totalMain = extent(cols, main, geometry.gapMain);
  const totalCross = extent(Math.max(layeredRows, isolated.length ? rows : 0), cross, geometry.gapCross);
  const positions = new Map(
    cells.map(({ key, col, row }) => {
      const m = col * (main + geometry.gapMain);
      const c = row * (cross + geometry.gapCross);
      return [key, lr ? { x: m, y: c } : { x: c, y: m }];
    }),
  );
  const width = lr ? totalMain : totalCross;
  const height = lr ? totalCross : totalMain;
  return {
    positions,
    width,
    height,
    scale: Math.min(1, available.width / Math.max(width, 1), available.height / Math.max(height, 1)),
  };
}

/**
 * Grid row count with the smallest required down-scale; never shorter than the layered block.
 * @param {number} count
 * @param {number} minRows
 * @param {(rows: number) => number} cost
 */
function bestGridRows(count, minRows, cost) {
  if (count === 0) return Math.max(minRows, 1);
  const candidates = Array.from({ length: count }, (_, i) => i + 1).filter(
    (r) => r >= Math.min(minRows, count),
  );
  return candidates.reduce((best, r) => (cost(r) < cost(best) ? r : best), candidates[0]);
}

/**
 * Longest-path layering: a node sits one layer after its deepest predecessor.
 * @param {string[]} keys
 * @param {Map<string, string[]>} preds
 * @returns {string[][]}
 */
function assignLayers(keys, preds) {
  /** @type {Map<string, number>} */
  const layer = new Map();
  /** @type {Set<string>} */
  const visiting = new Set();
  /** @param {string} key @returns {number} */
  const depth = (key) => {
    const known = layer.get(key);
    if (known !== undefined) return known;
    if (visiting.has(key)) return 0;
    visiting.add(key);
    const d = Math.max(-1, ...(preds.get(key) ?? []).map(depth)) + 1;
    visiting.delete(key);
    layer.set(key, d);
    return d;
  };
  keys.forEach(depth);
  const count = Math.max(-1, ...layer.values()) + 1;
  return Array.from({ length: count }, (_, i) => keys.filter((k) => layer.get(k) === i));
}

/**
 * Barycenter sweeps, alternating forward over predecessors and backward over successors.
 * @param {string[][]} layers
 * @param {Map<string, string[]>} preds
 * @param {Map<string, string[]>} succs
 * @param {string[]} preferred
 */
function orderLayers(layers, preds, succs, preferred) {
  const initial = new Map(preferred.map((k, i) => [k, i]));
  /** @param {string[][]} current @param {number} i @param {Map<string, string[]>} neighbours */
  const reorder = (current, i, neighbours) => {
    const position = new Map(current.flatMap((layer) => layer.map((k, j) => [k, j / Math.max(layer.length, 1)])));
    const center = (/** @type {string} */ k) => {
      const ps = (neighbours.get(k) ?? []).map((n) => position.get(n)).filter((p) => p !== undefined);
      return ps.length ? ps.reduce((a, b) => a + b, 0) / ps.length : (position.get(k) ?? 0);
    };
    const sorted = [...current[i]].sort(
      (a, b) =>
        center(a) - center(b) ||
        (initial.get(a) ?? 0) - (initial.get(b) ?? 0),
    );
    return current.map((layer, j) => (j === i ? sorted : layer));
  };
  const indices = layers.map((_, i) => i);
  return Array.from({ length: SWEEPS }).reduce(
    (/** @type {string[][]} */ current, _, sweep) =>
      sweep % 2 === 0
        ? indices.slice(1).reduce((acc, i) => reorder(acc, i, preds), current)
        : indices
            .slice(0, -1)
            .reverse()
            .reduce((acc, i) => reorder(acc, i, succs), current),
    layers,
  );
}

/**
 * @param {{from: string, to: string}[]} edges
 * @param {'from'|'to'} key
 * @param {'from'|'to'} value
 * @returns {Map<string, string[]>}
 */
function adjacency(edges, key, value) {
  return edges.reduce((map, e) => {
    map.set(e[key], [...(map.get(e[key]) ?? []), e[value]]);
    return map;
  }, /** @type {Map<string, string[]>} */ (new Map()));
}

/**
 * Node geometry in px for a title font of `font` px; everything scales with it.
 * @param {number} font
 * @param {'lr'|'tb'} orientation
 * @returns {Geometry}
 */
export function geometryFor(font, orientation) {
  return {
    width: 16.5 * font,
    height: 4.75 * font,
    gapMain: (orientation === 'lr' ? 3 : 2.5) * font,
    gapCross: 0.75 * font,
    orientation,
  };
}

/**
 * `g` with nodes narrowed, down to `minWidth`, so whole columns fill `width`.
 * For the top-to-bottom orientation on a narrow screen.
 * @param {Geometry} g
 * @param {number} width
 * @param {number} minWidth
 * @returns {Geometry}
 */
export function fitColumns(g, width, minWidth) {
  const cols = Math.max(1, Math.floor((width + g.gapCross) / (minWidth + g.gapCross)));
  return { ...g, width: Math.min(g.width, Math.max(minWidth, (width - (cols - 1) * g.gapCross) / cols)) };
}

/**
 * Endpoints of an edge between two laid-out nodes, as an SVG cubic path.
 * @param {Point} from
 * @param {Point} to
 * @param {Geometry} g
 */
export function edgePath(from, to, g) {
  if (g.orientation === 'lr') {
    const [x1, y1, x2, y2] = [from.x + g.width, from.y + g.height / 2, to.x, to.y + g.height / 2];
    const dx = Math.max((x2 - x1) / 2, g.gapMain / 2);
    return `M${x1},${y1} C${x1 + dx},${y1} ${x2 - dx},${y2} ${x2},${y2}`;
  }
  const [x1, y1, x2, y2] = [from.x + g.width / 2, from.y + g.height, to.x + g.width / 2, to.y];
  const dy = Math.max((y2 - y1) / 2, g.gapMain / 2);
  return `M${x1},${y1} C${x1},${y1 + dy} ${x2},${y2 - dy} ${x2},${y2}`;
}
