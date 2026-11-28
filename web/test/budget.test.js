// The UI's size bounds, checked against the sources and the production build
// in dist/ (run `npm run build` first). Packages listed under `onDemand` in
// package.json load only on a page that needs them: together they count against
// their own bound instead of the runtime dependencies and shipped bytes.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, sep } from 'node:path';
import { test } from 'node:test';
import { gzipSync } from 'node:zlib';

const BUDGET = {
  runtimeDependencies: 2,
  viewLines: 120,
  shellLines: 160,
  sharedModuleLines: 160,
  shippedGzipBytes: 60_000,
  onDemandGzipBytes: 400_000,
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

test('test_budget_on_demand_renderers_stay_within_their_own_bound', () => {
  const parts = onDemandDirs.flatMap(files);
  const bytes = gzipBytes(parts);
  assert.ok(parts.length > 0 && bytes <= BUDGET.onDemandGzipBytes, String(bytes));
});
