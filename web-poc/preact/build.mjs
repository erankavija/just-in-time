// "Build" without a bundler: copy the page, its sources, and the vendored
// runtime files into dist/, so dist/ is exactly what ships.
import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';

const vendor = {
  'node_modules/preact/dist/preact.mjs': 'vendor/preact.mjs',
  'node_modules/preact/hooks/dist/hooks.mjs': 'vendor/hooks.mjs',
  'node_modules/htm/dist/htm.mjs': 'vendor/htm.mjs',
};
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist/vendor', { recursive: true });
cpSync('src', 'dist/src', { recursive: true });
cpSync('shared', 'dist/shared', { recursive: true, dereference: true, filter: (p) => !p.endsWith('.test.js') && !p.endsWith('fixture.js') });
Object.entries(vendor).forEach(([from, to]) => cpSync(from, `dist/${to}`));
const page = Object.entries(vendor).reduce(
  (html, [from, to]) => html.replace(`./${from}`, `./${to}`),
  readFileSync('index.html', 'utf8'),
);
writeFileSync('dist/index.html', page);
