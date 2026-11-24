// Release build: esbuild bundles and minifies src/main.js with the vendored
// runtime into dist/app.js, and the stylesheets into dist/app.css. Development
// needs no build: index.html runs the sources through its import map.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { build } from 'esbuild';

const styles = ['shared/style.css', 'shared/detail.css'];
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist', { recursive: true });
const common = { bundle: true, minify: true, legalComments: 'none', logLevel: 'warning' };
await build({ ...common, entryPoints: ['src/main.js'], format: 'esm', target: 'es2022', outfile: 'dist/app.js' });
await build({
  ...common,
  stdin: { contents: styles.map((s) => `@import "./${s}";`).join('\n'), resolveDir: '.', loader: 'css' },
  outfile: 'dist/app.css',
});
const page = readFileSync('index.html', 'utf8')
  .replace(/\s*<link rel="stylesheet" href="shared\/[^"]+">/g, '')
  .replace(/\s*<script type="importmap">[\s\S]*?<\/script>/, '')
  .replace('<script type="module" src="src/main.js"></script>', '<link rel="stylesheet" href="app.css">\n  <script type="module" src="app.js"></script>');
if (!page.includes('app.js') || page.includes('importmap') || page.includes('shared/')) throw new Error('index.html changed shape');
writeFileSync('dist/index.html', page);
