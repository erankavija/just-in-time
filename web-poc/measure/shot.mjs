// Screenshot one page: node shot.mjs <url> <out.png> [width] [height]
// MOBILE=1 emulates a phone: device scale factor 3, touch, and a mobile viewport.
import { launch, settle } from './browser.mjs';

const [url, out, width = '1440', height = '900'] = process.argv.slice(2);
const browser = await launch();
const mobile = process.env.MOBILE === '1';
const page = await browser.newPage({
  viewport: { width: Number(width), height: Number(height) },
  ...(mobile ? { deviceScaleFactor: 3, isMobile: true, hasTouch: true } : {}),
});
page.on('console', (m) => console.log('console:', m.type(), m.text()));
page.on('pageerror', (e) => console.log('pageerror:', e.message));
await page.goto(url);
await settle(page);
await page.waitForTimeout(300);
await settle(page, 0);
console.log(JSON.stringify(await page.evaluate(() => window.__poc.measure(12))));
await page.screenshot({ path: out });
await browser.close();
