// Release build: esbuild bundles and minifies src/main.js with the vendored
// runtime into dist/app.<hash>.js, and the stylesheets into dist/app.<hash>.css,
// so a changed bundle never meets a stale cache. KaTeX, an on-demand renderer,
// is vendored apart into dist/katex/<version>/ (hashed module, style sheet,
// woff2 fonts), and Mermaid into dist/mermaid/<version>/ (its entry and
// hashed chunks, one per diagram type, sharing the vendored KaTeX); both are
// reached through the import map, so the server needs no network. The build
// leaves out the Mermaid parts listed in `excluded`.
// Development needs no build: index.html runs the sources through its import
// map.
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { build } from 'esbuild';

const styles = ['shared/theme.css', 'shared/style.css', 'shared/detail.css', 'shared/levels.css', 'shared/states.css'];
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

const app = emit('', 'app', 'js', await only({ ...js, entryPoints: ['src/main.js'], external: ['katex', 'mermaid'], outfile: 'app.js' }));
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

// What the build leaves out of Mermaid to keep each page within its budget:
// each entry drops a registration and the import that would emit its chunk.
// A diagram that asks for an ELK layout is laid out with dagre, Mermaid's
// fallback; an architecture diagram is a type Mermaid does not detect.
const excluded = [
  { name: 'ELK layouts', registration: '...elkLayoutLoaders()', chunk: /import\("\.\/elk-\w+\.mjs"\)/ },
  {
    name: 'architecture diagrams',
    registration: ', architectureDetector_default)',
    replacement: ')',
    chunk: /import\("\.\/chunks\/mermaid\.core\/architectureDiagram-\w+\.mjs"\)/,
  },
];
/** Applies `excluded`; the build fails when an exclusion does not apply exactly once. */
const exclusions = {
  name: 'exclusions',
  setup(/** @type {import('esbuild').PluginBuild} */ b) {
    const applied = new Map(excluded.map((e) => [e.name, 0]));
    b.onLoad({ filter: /node_modules\/mermaid\/dist\/.*\.mjs$/ }, (args) => {
      const text = readFileSync(args.path, 'utf8');
      const here = excluded.filter((e) => text.includes(e.registration) && e.chunk.test(text));
      if (here.length === 0) return undefined;
      for (const e of here) applied.set(e.name, (applied.get(e.name) ?? 0) + 1);
      const contents = here.reduce((t, e) => t.replace(e.registration, e.replacement ?? '').replace(e.chunk, 'undefined'), text);
      return { contents, loader: 'js' };
    });
    b.onEnd(() => {
      const changed = [...applied].filter(([, n]) => n !== 1);
      if (changed.length)
        throw new Error(`Mermaid changed shape; exclusions not applied once: ${changed.map(([e, n]) => `${e} (${n})`).join(', ')}`);
    });
  },
};

const mermaidVersion = JSON.parse(readFileSync('node_modules/mermaid/package.json', 'utf8')).version;
const mermaidDir = `mermaid/${mermaidVersion}`;
const mermaid = await build({
  ...js,
  write: true,
  stdin: { contents: "export { default } from 'mermaid';", resolveDir: '.', loader: 'js' },
  external: ['katex'],
  splitting: true,
  outdir: `dist/${mermaidDir}`,
  entryNames: 'mermaid.[hash]',
  chunkNames: 'chunk.[hash]',
  metafile: true,
  plugins: [exclusions],
});
const mermaidJs = `${mermaidDir}/${Object.keys(mermaid.metafile.outputs)
  .map((out) => out.split('/').pop() ?? '')
  .find((name) => name.startsWith('mermaid.'))}`;

const page = readFileSync('index.html', 'utf8')
  .replace(/\s*<link rel="stylesheet" href="shared\/[^"]+">/g, '')
  .replace(
    /<script type="importmap">[\s\S]*?<\/script>/,
    `<script type="importmap">{ "imports": { "katex": "./${katexJs}", "mermaid": "./${mermaidJs}" } }</script>`,
  )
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
