// Release build: esbuild bundles and minifies src/main.js with the vendored
// runtime into dist/app.<hash>.js, and the stylesheets into dist/app.<hash>.css,
// so a changed bundle never meets a stale cache. KaTeX, an on-demand renderer,
// is vendored apart into dist/katex/<version>/ (hashed module, style sheet,
// woff2 fonts) and reached through a one-entry import map, so the server needs
// no network. Development needs no build: index.html runs the sources through
// its import map.
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { build } from 'esbuild';

const styles = ['shared/theme.css', 'shared/style.css', 'shared/detail.css', 'shared/levels.css'];
const common = { bundle: true, minify: true, legalComments: 'none', logLevel: 'warning', write: false };
const js = { ...common, format: /** @type {const} */ ('esm'), target: 'es2022' };

/** Writes `text` as `<dir>/<stem>.<hash>.<ext>` and returns that name relative to `dist`. */
function emit(dir, stem, ext, text) {
  const name = `${dir ? `${dir}/` : ''}${stem}.${createHash('sha256').update(text).digest('hex').slice(0, 10)}.${ext}`;
  writeFileSync(`dist/${name}`, text);
  return name;
}
const only = async (options) => (await build(options)).outputFiles[0].contents;

rmSync('dist', { recursive: true, force: true });
const katex = 'node_modules/katex';
const version = JSON.parse(readFileSync(`${katex}/package.json`, 'utf8')).version;
const katexDir = `katex/${version}`;
mkdirSync(`dist/${katexDir}/fonts`, { recursive: true });

const app = emit('', 'app', 'js', await only({ ...js, entryPoints: ['src/main.js'], external: ['katex'], outfile: 'app.js' }));
const css = emit(
  '',
  'app',
  'css',
  await only({
    ...common,
    stdin: { contents: styles.map((s) => `@import "./${s}";`).join('\n'), resolveDir: '.', loader: 'css' },
    outfile: 'app.css',
  }),
);
const katexJs = emit(katexDir, 'katex', 'js', await only({ ...js, entryPoints: [`${katex}/dist/katex.mjs`], outfile: 'katex.js' }));
// The renderer loads the style sheet beside the module; its fonts sit in the version's directory.
cpSync(`${katex}/dist/katex.min.css`, `dist/${katexDir}/katex.min.css`);
// Every supported browser takes woff2, the first source in each @font-face.
for (const f of readdirSync(`${katex}/dist/fonts`).filter((f) => f.endsWith('.woff2'))) {
  cpSync(`${katex}/dist/fonts/${f}`, `dist/${katexDir}/fonts/${f}`);
}

const page = readFileSync('index.html', 'utf8')
  .replace(/\s*<link rel="stylesheet" href="shared\/[^"]+">/g, '')
  .replace(/<script type="importmap">[\s\S]*?<\/script>/, `<script type="importmap">{ "imports": { "katex": "./${katexJs}" } }</script>`)
  // The bundled stylesheet takes the built-in ones' place, before the repository theme.
  .replace(
    '<link rel="stylesheet" href="api/theme.css">',
    `<link rel="stylesheet" href="${css}">\n  <link rel="stylesheet" href="api/theme.css">`,
  )
  .replace('<script type="module" src="src/main.js"></script>', `<script type="module" src="${app}"></script>`);
if (!page.includes(app) || !page.includes(css) || page.includes('node_modules') || page.includes('shared/')) {
  throw new Error('index.html changed shape');
}
writeFileSync('dist/index.html', page);
