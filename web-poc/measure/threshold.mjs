// Card threshold of the open-work graph: the largest open-issue count at which
// every card title renders at the minimum size, without overlap, inside the
// window. Open issues are taken as prefixes in dependency order (`limit`).
//
// node threshold.mjs <page-url> <api-origin> [label]
// Prints one JSON line per (viewport, font, orientation).
import { launch, settle } from './browser.mjs';

const [page, api, label = api] = process.argv.slice(2);
const VIEWPORTS = [
  [1440, 900],
  [1440, 800],
  [1280, 800],
  [1920, 1080],
];
const FONTS = [11, 12, 13, 14];

const browser = await launch();

async function scan(width, height, font, orient) {
  const tab = await browser.newPage({ viewport: { width, height } });
  await tab.goto(`${page}?view=graph&api=${encodeURIComponent(api)}&threshold=100000`);
  await settle(tab);
  const total = await tab.evaluate(() => document.querySelectorAll('[data-title]').length);
  const fits = [];
  for (let k = 1; k <= total; k++) {
    const seq = await tab.evaluate(() => Number(document.body.dataset.renderSeq));
    await tab.evaluate(
      ({ k, font, orient, api }) => {
        const q = new URLSearchParams({ view: 'graph', api, threshold: '100000', limit: String(k), font: String(font), orient });
        history.pushState(null, '', `?${q}`);
        dispatchEvent(new PopStateEvent('popstate'));
      },
      { k, font, orient, api },
    );
    await settle(tab, seq);
    fits.push((await tab.evaluate((px) => window.__poc.measure(px), font)).fits);
  }
  await tab.close();
  const firstFail = fits.indexOf(false);
  return {
    label,
    viewport: `${width}x${height}`,
    font,
    orient,
    open: total,
    threshold: firstFail === -1 ? total : firstFail,
    largestFitting: fits.lastIndexOf(true) + 1,
    allFit: firstFail === -1,
  };
}

for (const [w, h] of VIEWPORTS)
  for (const font of FONTS)
    for (const orient of w === 1440 && h === 900 && font === 12 ? ['lr', 'tb'] : ['lr'])
      console.log(JSON.stringify(await scan(w, h, font, orient)));

// Groups mode at each declared level, at the default viewport and font.
const tab = await browser.newPage({ viewport: { width: 1440, height: 900 } });
await tab.goto(`${page}?view=graph&api=${encodeURIComponent(api)}&threshold=0`);
await settle(tab);
const levels = await tab.evaluate(() => [...document.querySelectorAll('select option')].map((o) => o.value));
for (const level of levels) {
  const seq = await tab.evaluate(() => Number(document.body.dataset.renderSeq));
  await tab.evaluate(
    ({ level, api }) => {
      history.pushState(null, '', `?${new URLSearchParams({ view: 'graph', api, threshold: '0', level })}`);
      dispatchEvent(new PopStateEvent('popstate'));
    },
    { level, api },
  );
  await settle(tab, seq);
  const m = await tab.evaluate(() => window.__poc.measure(12));
  console.log(JSON.stringify({ label, groups: true, level: Number(level), nodes: m.titles, fits: m.fits, minFontPx: m.minFontPx }));
}
await browser.close();
