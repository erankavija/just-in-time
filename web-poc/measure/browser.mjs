// Headless Chromium for the measurement scripts. CHROMIUM overrides the binary.
import { chromium } from 'playwright-core';

export const launch = () =>
  chromium.launch({ executablePath: process.env.CHROMIUM ?? '/usr/bin/chromium', headless: true });

/** Resolves once the app has rendered and settled. */
export async function settle(page, previous = 0) {
  await page.waitForFunction(
    (n) =>
      Number(document.body.dataset.renderSeq ?? 0) > n &&
      (document.querySelector('.stage, .view') ||
        [...document.querySelectorAll('.message')].some((m) => !m.textContent?.startsWith('Loading'))),
    previous,
  );
  await page.evaluate(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
}
