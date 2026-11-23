// Load and re-render times per view: first render after navigation (snapshot
// fetch included), and the median of repeated re-renders from the URL.
//
// node timing.mjs <page-url> <api-origin> [label]
import { launch, settle } from './browser.mjs';

const [page, api, label = api] = process.argv.slice(2);
const browser = await launch();
for (const view of ['timeline', 'graph', 'container']) {
  const tab = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  await tab.goto(`${page}?view=timeline&api=${encodeURIComponent(api)}`);
  await settle(tab);
  const firstRender = await tab.evaluate(() => performance.now());
  // The container view shows the largest lane's container.
  const id = await tab.evaluate(() =>
    [...document.querySelectorAll('.lane[data-container], .lane')]
      .map((l) => ({ id: l.getAttribute('data-container'), n: Number(l.querySelector('.name .muted')?.textContent ?? 0) }))
      .sort((a, b) => b.n - a.n)[0]?.id ?? '',
  );
  const times = [];
  for (let i = 0; i < 7; i++) {
    const seq = await tab.evaluate(() => Number(document.body.dataset.renderSeq));
    const t0 = await tab.evaluate(
      ({ view, api, id, i }) => {
        const q = new URLSearchParams({ view, api, ...(view === 'container' && id ? { id } : {}), ...(i % 2 ? { level: '1' } : {}) });
        history.pushState(null, '', `?${q}`);
        const t = performance.now();
        dispatchEvent(new PopStateEvent('popstate'));
        return t;
      },
      { view, api, id, i },
    );
    await settle(tab, seq);
    times.push((await tab.evaluate(() => performance.now())) - t0);
  }
  times.sort((a, b) => a - b);
  console.log(JSON.stringify({ label, view, firstRenderMs: Math.round(firstRender), rerenderMedianMs: Math.round(times[3]) }));
  await tab.close();
}
await browser.close();
