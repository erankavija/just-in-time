// Size metrics per stack: runtime dependencies, lines per view module, and
// shipped bytes. Run after `npm run build` in each stack. Packages a stack's
// package.json lists under `onDemand` load only when a page needs them: they
// are left out of the runtime dependencies and the shipped bytes, and their
// `dist/<name>/` files are measured apart as JS, CSS, and fonts.
//
// node metrics.mjs   (from web-poc/measure)
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { extname, join, sep } from 'node:path';
import { gzipSync } from 'node:zlib';

const STACKS = ['preact', 'ts'];
const root = new URL('..', import.meta.url).pathname;

/** Lines that are neither blank nor comment-only. */
const loc = (file) =>
  readFileSync(file, 'utf8')
    .split('\n')
    .filter((l) => {
      const t = l.trim();
      return t && !t.startsWith('//') && !t.startsWith('*') && !t.startsWith('/*');
    }).length;

const files = (dir) =>
  readdirSync(dir).flatMap((f) => {
    const p = join(dir, f);
    return statSync(p).isDirectory() ? files(p) : [p];
  });

const manifest = (stack) => JSON.parse(readFileSync(join(root, stack, 'package.json'), 'utf8'));

/** Runtime packages: `dependencies` other than on-demand ones, and their transitive closure in the lockfile. */
function runtimeDeps(stack) {
  const onDemand = manifest(stack).onDemand ?? [];
  const lock = JSON.parse(readFileSync(join(root, stack, 'package-lock.json'), 'utf8'));
  const pkgs = lock.packages;
  const seen = new Set();
  const visit = (name) => {
    if (seen.has(name)) return;
    seen.add(name);
    Object.keys(pkgs[`node_modules/${name}`]?.dependencies ?? {}).forEach(visit);
  };
  Object.keys(pkgs[''].dependencies ?? {})
    .filter((name) => !onDemand.includes(name))
    .forEach(visit);
  return [...seen].sort();
}

const sizes = (paths) => {
  const bytes = paths.map((f) => readFileSync(f));
  return { files: paths.length, bytes: bytes.reduce((n, b) => n + b.length, 0), gzipBytes: bytes.reduce((n, b) => n + gzipSync(b, { level: 9 }).length, 0) };
};
const PARTS = { js: ['.js', '.mjs'], css: ['.css'], fonts: ['.woff2', '.woff', '.ttf', '.otf'] };

const report = STACKS.map((stack) => {
  const src = join(root, stack, 'src');
  const onDemandDirs = (manifest(stack).onDemand ?? []).map((name) => [name, join(root, stack, 'dist', name)]);
  const dist = files(join(root, stack, 'dist')).filter((f) => !onDemandDirs.some(([, dir]) => f.startsWith(dir + sep)));
  const bytes = dist.map((f) => readFileSync(f));
  return {
    stack,
    runtimeDependencies: runtimeDeps(stack),
    devDependencies: Object.keys(manifest(stack).devDependencies ?? {}),
    onDemand: Object.fromEntries(
      onDemandDirs.map(([name, dir]) => {
        const all = files(dir);
        return [name, Object.fromEntries(Object.entries(PARTS).map(([part, exts]) => [part, sizes(all.filter((f) => exts.includes(extname(f))))]))];
      }),
    ),
    lines: Object.fromEntries(readdirSync(src).map((f) => [f, loc(join(src, f))])),
    shippedFiles: dist.length,
    shippedBytes: bytes.reduce((n, b) => n + b.length, 0),
    shippedGzipBytes: bytes.reduce((n, b) => n + gzipSync(b, { level: 9 }).length, 0),
  };
});
const shared = Object.fromEntries(
  readdirSync(join(root, 'shared'))
    .filter((f) => !f.endsWith('.test.js') && f !== 'fixture.js')
    .map((f) => [f, loc(join(root, 'shared', f))]),
);
console.log(JSON.stringify({ stacks: report, shared }, null, 2));
