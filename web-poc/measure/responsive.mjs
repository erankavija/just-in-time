// Phone and foldable check: every view at outer-screen (360–412 px) and
// inner-screen (700–800 px) widths under mobile emulation (device scale
// factor 3, touch). Prints one JSON line per (width, view) and exits non-zero
// on a failure.
//
// node responsive.mjs <page-url> <api-origin> [screenshot-dir]
import { launch, settle } from './browser.mjs';

const [page, api, shots] = process.argv.slice(2);
const SIZES = [
  [360, 780],
  [390, 880],
  [412, 900],
  [700, 760],
  [760, 840],
  [800, 800],
];
const browser = await launch();
let failed = false;

for (const [width, height] of SIZES) {
  const tab = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 3, isMobile: true, hasTouch: true });
  await tab.goto(`${page}?view=timeline&api=${encodeURIComponent(api)}`);
  await settle(tab);
  // The container view shows the lane with the most issues.
  const id = await tab.evaluate(async () => {
    const r = await fetch(`${new URLSearchParams(location.search).get('api') ?? ''}/api/graph`).then((x) => x.json());
    const counts = new Map();
    r.nodes.forEach((n) => n.parent && counts.set(n.parent, (counts.get(n.parent) ?? 0) + 1));
    return [...counts].sort((a, b) => b[1] - a[1])[0]?.[0] ?? '';
  });
  for (const view of ['timeline', 'graph', 'container']) {
    const seq = await tab.evaluate(() => Number(document.body.dataset.renderSeq));
    await tab.evaluate(
      ({ view, api, id }) => {
        history.pushState(null, '', `?${new URLSearchParams({ view, api, ...(view === 'container' ? { id } : {}) })}`);
        dispatchEvent(new PopStateEvent('popstate'));
      },
      { view, api, id },
    );
    await settle(tab, seq);
    const result = await tab.evaluate(() => {
      const w = innerWidth;
      const inside = (/** @type {Element} */ el) => el.getBoundingClientRect().right <= w + 0.5;
      const fonts = [...document.querySelectorAll('[data-title], .lane .name .t, .nt, .blabel, .bar-i .lbl')]
        .map((el) => parseFloat(getComputedStyle(el).fontSize));
      const main = document.querySelector('.split > .main');
      const taps = [...document.querySelectorAll('.bar button, .bar select, .tools button')].map((el) => el.getBoundingClientRect().height);
      return {
        pageOverflowPx: document.documentElement.scrollWidth - w,
        headerInside: [...document.querySelectorAll('.bar > *')].every(inside),
        mainWidthPx: main ? Math.round(main.getBoundingClientRect().width) : null,
        minTextPx: fonts.length ? Math.min(...fonts) : null,
        titleOverlaps: window.__poc.measure(0).overlaps,
        minTapPx: taps.length ? Math.min(...taps) : null,
      };
    });
    const ok =
      result.pageOverflowPx <= 0 &&
      result.headerInside &&
      (result.mainWidthPx === null || result.mainWidthPx >= width - 1) &&
      (result.minTextPx === null || result.minTextPx >= 12) &&
      result.titleOverlaps === 0 &&
      (result.minTapPx === null || result.minTapPx >= 36);
    failed ||= !ok;
    console.log(JSON.stringify({ width, height, view, ok, ...result }));
    if (shots) await tab.screenshot({ path: `${shots}/${view}-${width}x${height}.png` });
  }
  await tab.close();
}
await browser.close();
process.exit(failed ? 1 : 0);
