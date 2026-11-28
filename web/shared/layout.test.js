import assert from 'node:assert/strict';
import { test } from 'node:test';
import { rng } from './fixture.js';
import { geometryFor, layoutDag } from './layout.js';

/** Random DAG over `n` keys: edges only from lower to higher index. @param {number} seed */
function randomDag(seed) {
  const r = rng(seed);
  const n = 1 + Math.floor(r() * 40);
  const keys = Array.from({ length: n }, (_, i) => `k${i}`);
  const edges = keys.flatMap((to, j) =>
    keys
      .slice(0, j)
      .filter(() => r() < 0.08)
      .map((from) => ({ from, to })),
  );
  return { keys, edges, last: new Set(r() < 0.5 && n > 1 ? [keys[n - 1]] : []) };
}

const AREA = { width: 1400, height: 800 };

for (const orientation of /** @type {const} */ (['lr', 'tb'])) {
  test(`test_layoutDag_places_every_node_without_overlap_and_dependencies_first_${orientation}`, () => {
    const g = geometryFor(12, orientation);
    for (let seed = 1; seed <= 200; seed++) {
      const { keys, edges, last } = randomDag(seed);
      const { positions } = layoutDag(keys, edges, last, g, AREA);
      assert.equal(positions.size, keys.length, `seed ${seed}`);
      const boxes = keys.map((k) => /** @type {{x: number, y: number}} */ (positions.get(k)));
      boxes.forEach((a, i) =>
        boxes
          .slice(i + 1)
          .forEach((b) => assert.ok(Math.abs(a.x - b.x) >= g.width || Math.abs(a.y - b.y) >= g.height, `seed ${seed} overlap`)),
      );
      const main = (/** @type {string} */ k) => {
        const p = /** @type {{x: number, y: number}} */ (positions.get(k));
        return orientation === 'lr' ? p.x : p.y;
      };
      edges
        .filter((e) => !last.has(e.from) && !last.has(e.to))
        .forEach((e) => assert.ok(main(e.from) < main(e.to), `seed ${seed} ${e.from}->${e.to}`));
    }
  });
}

test('test_layoutDag_places_last_keys_after_every_other_node', () => {
  const g = geometryFor(12, 'lr');
  const keys = ['a', 'b', 'c', 'u'];
  const { positions } = layoutDag(
    keys,
    [
      { from: 'a', to: 'u' },
      { from: 'a', to: 'b' },
    ],
    new Set(['u']),
    g,
    AREA,
  );
  const u = /** @type {{x: number, y: number}} */ (positions.get('u'));
  keys.slice(0, 3).forEach((k) => {
    const p = /** @type {{x: number, y: number}} */ (positions.get(k));
    assert.ok(p.x < u.x || (p.x === u.x && p.y < u.y));
  });
});

test('test_layoutDag_scale_is_one_exactly_when_the_layout_fits_the_area', () => {
  const g = geometryFor(12, 'lr');
  [1, 5, 40, 200].forEach((n) => {
    const keys = Array.from({ length: n }, (_, i) => `k${i}`);
    const out = layoutDag(keys, [], new Set(), g, AREA);
    assert.equal(out.scale === 1, out.width <= AREA.width && out.height <= AREA.height);
    assert.ok(out.width * out.scale <= AREA.width + 1e-6 && out.height * out.scale <= AREA.height + 1e-6);
  });
});
