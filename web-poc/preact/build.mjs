// Release build: esbuild bundles and minifies src/main.js with the vendored
// runtime into dist/app.js, and the stylesheets into dist/app.css. KaTeX, an
// on-demand renderer, is vendored apart into dist/katex/ (module, style sheet,
// woff2 fonts) and reached through a one-entry import map, so the server needs
// no network. Development needs no build: index.html runs the sources through
// its import map.
import { cpSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { build } from 'esbuild';

const styles = ['shared/style.css', 'shared/detail.css'];
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist', { recursive: true });
const common = { bundle: true, minify: true, legalComments: 'none', logLevel: 'warning' };
await build({ ...common, entryPoints: ['src/main.js'], format: 'esm', target: 'es2022', outfile: 'dist/app.js', external: ['katex'] });
const katex = 'node_modules/katex/dist';
await build({ ...common, entryPoints: [`${katex}/katex.mjs`], format: 'esm', target: 'es2022', outfile: 'dist/katex/katex.js' });
cpSync(`${katex}/katex.min.css`, 'dist/katex/katex.min.css');
// Every supported browser takes woff2, the first source in each @font-face.
readdirSync(`${katex}/fonts`)
  .filter((f) => f.endsWith('.woff2'))
  .forEach((f) => cpSync(`${katex}/fonts/${f}`, `dist/katex/fonts/${f}`));
await build({
  ...common,
  stdin: { contents: styles.map((s) => `@import "./${s}";`).join('\n'), resolveDir: '.', loader: 'css' },
  outfile: 'dist/app.css',
});
const page = readFileSync('index.html', 'utf8')
  .replace(/\s*<link rel="stylesheet" href="shared\/[^"]+">/g, '')
  .replace(/<script type="importmap">[\s\S]*?<\/script>/, '<script type="importmap">{ "imports": { "katex": "./katex/katex.js" } }</script>')
  .replace('<script type="module" src="src/main.js"></script>', '<link rel="stylesheet" href="app.css">\n  <script type="module" src="app.js"></script>');
if (!page.includes('app.js') || page.includes('node_modules') || page.includes('shared/')) throw new Error('index.html changed shape');
writeFileSync('dist/index.html', page);
