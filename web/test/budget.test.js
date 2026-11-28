// The UI's size bounds, checked against the sources and the production build
// in dist/ (run `npm run build` first). Packages listed under `onDemand` in
// package.json load only on a page that needs them, so they count against a
// bound per page instead of the runtime dependencies and shipped bytes: what a
// page downloads for one renderer is its eager part (the static import closure
// of the module the import map names, with the renderer's style sheets and
// fonts) plus, at most, one chunk it imports dynamically (a diagram type or a
// layout) and everything that chunk reaches.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { dirname, join, relative, sep } from 'node:path';
import { test } from 'node:test';
import { gzipSync } from 'node:zlib';

const BUDGET = {
  runtimeDependencies: 2,
  viewLines: 120,
  shellLines: 160,
  sharedModuleLines: 160,
  shippedGzipBytes: 60_000,
  onDemandPageGzipBytes: 400_000,
};

const root = join(import.meta.dirname, '..');
const manifest = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
const onDemand = manifest.onDemand ?? [];

/** Lines that are neither blank nor comment-only. @param {string} file */
const loc = (file) =>
  readFileSync(file, 'utf8')
    .split('\n')
    .map((l) => l.trim())
    .filter((t) => t && !t.startsWith('//') && !t.startsWith('*') && !t.startsWith('/*')).length;

/** @param {string} dir @returns {string[]} */
const files = (dir) =>
  readdirSync(dir).flatMap((f) => {
    const p = join(dir, f);
    return statSync(p).isDirectory() ? files(p) : [p];
  });

/** @param {string[]} paths */
const gzipBytes = (paths) => paths.reduce((n, f) => n + gzipSync(readFileSync(f), { level: 9 }).length, 0);

/** Runtime packages: non-on-demand `dependencies` and their transitive closure in the lockfile. */
function runtimeDependencies() {
  const pkgs = JSON.parse(readFileSync(join(root, 'package-lock.json'), 'utf8')).packages;
  const seen = new Set();
  /** @param {string} name */
  const visit = (name) => {
    if (seen.has(name)) return;
    seen.add(name);
    for (const dep of Object.keys(pkgs[`node_modules/${name}`]?.dependencies ?? {})) visit(dep);
  };
  for (const name of Object.keys(pkgs[''].dependencies ?? {}).filter((n) => !onDemand.includes(n))) visit(name);
  return [...seen].sort();
}

const dist = join(root, 'dist');
const onDemandDirs = onDemand.map((/** @type {string} */ name) => join(dist, name));
const isOnDemand = (/** @type {string} */ f) => onDemandDirs.some((dir) => f.startsWith(dir + sep));

test('test_budget_runtime_dependencies_stay_within_the_bound', () => {
  const deps = runtimeDependencies();
  assert.ok(deps.length <= BUDGET.runtimeDependencies, deps.join(', '));
});

test('test_budget_every_view_module_stays_within_the_line_bound', () => {
  for (const f of readdirSync(join(root, 'src'))) {
    const lines = loc(join(root, 'src', f));
    assert.ok(lines <= (f === 'main.js' ? BUDGET.shellLines : BUDGET.viewLines), `${f}: ${lines}`);
  }
});

test('test_budget_every_shared_module_stays_within_the_line_bound', () => {
  for (const f of readdirSync(join(root, 'shared')).filter((f) => f.endsWith('.js') && !f.endsWith('.test.js') && f !== 'fixture.js')) {
    const lines = loc(join(root, 'shared', f));
    assert.ok(lines <= BUDGET.sharedModuleLines, `${f}: ${lines}`);
  }
});

test('test_budget_shipped_bytes_stay_within_the_bound', () => {
  const bytes = gzipBytes(files(dist).filter((f) => !isOnDemand(f)));
  assert.ok(bytes <= BUDGET.shippedGzipBytes, String(bytes));
});

/** The relative static and dynamic imports of a built module, as paths. @param {string} file */
function imports(file) {
  const text = readFileSync(file, 'utf8');
  const resolve = (/** @type {RegExpMatchArray} */ m) => join(dirname(file), m[1]);
  return {
    eager: [...text.matchAll(/(?:from|import)\s*"(\.\/[^"]+)"/g)].map(resolve),
    lazy: [...text.matchAll(/import\(\s*"(\.\/[^"]+)"\s*\)/g)].map(resolve),
  };
}

/** `seen` grown by what `file` reaches: its static imports, and its dynamic ones too when `lazy`. */
function reach(/** @type {string} */ file, /** @type {Set<string>} */ seen, lazy = false) {
  if (seen.has(file)) return seen;
  seen.add(file);
  const { eager, lazy: later } = imports(file);
  for (const next of lazy ? [...eager, ...later] : eager) reach(next, seen, lazy);
  return seen;
}

/** Per on-demand renderer: its eager bytes, and its largest page with the chunk that page adds. */
function onDemandPages() {
  const map = JSON.parse(/<script type="importmap">([\s\S]*?)<\/script>/.exec(readFileSync(join(dist, 'index.html'), 'utf8'))?.[1] ?? '{}');
  return onDemand.map((/** @type {string} */ name) => {
    const dir = join(dist, name);
    const entry = join(dist, map.imports[name]);
    const assets = files(dir).filter((f) => !f.endsWith('.js'));
    const eager = reach(entry, new Set(assets));
    const chunks = [...new Set([...eager].filter((f) => f.endsWith('.js')).flatMap((f) => imports(f).lazy))];
    const pages = chunks.map((chunk) => ({ chunk: relative(dir, chunk), bytes: gzipBytes([...reach(chunk, new Set(eager), true)]) }));
    const largest = pages.reduce((a, b) => (b.bytes > a.bytes ? b : a), { chunk: '(none)', bytes: gzipBytes([...eager]) });
    return { name, eagerBytes: gzipBytes([...eager]), chunks: chunks.length, largest };
  });
}

test('test_budget_every_on_demand_page_stays_within_the_page_bound', (t) => {
  const renderers = onDemandPages();
  for (const r of renderers) {
    t.diagnostic(`${r.name}: eager ${r.eagerBytes} B, ${r.chunks} chunks, largest page ${r.largest.bytes} B with ${r.largest.chunk}`);
  }
  assert.equal(renderers.length, onDemand.length);
  for (const r of renderers)
    assert.ok(r.largest.bytes <= BUDGET.onDemandPageGzipBytes, `${r.name}: ${r.largest.bytes} B with ${r.largest.chunk}`);
});
