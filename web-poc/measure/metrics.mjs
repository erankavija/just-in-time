// Size metrics per stack: runtime dependencies, lines per view module, and
// shipped bytes. Run after `npm run build` in each stack.
//
// node metrics.mjs   (from web-poc/measure)
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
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

/** Runtime packages: `dependencies` and their transitive closure in the lockfile. */
function runtimeDeps(stack) {
  const lock = JSON.parse(readFileSync(join(root, stack, 'package-lock.json'), 'utf8'));
  const pkgs = lock.packages;
  const seen = new Set();
  const visit = (name) => {
    if (seen.has(name)) return;
    seen.add(name);
    Object.keys(pkgs[`node_modules/${name}`]?.dependencies ?? {}).forEach(visit);
  };
  Object.keys(pkgs[''].dependencies ?? {}).forEach(visit);
  return [...seen].sort();
}

const report = STACKS.map((stack) => {
  const src = join(root, stack, 'src');
  const dist = files(join(root, stack, 'dist'));
  const bytes = dist.map((f) => readFileSync(f));
  return {
    stack,
    runtimeDependencies: runtimeDeps(stack),
    devDependencies: Object.keys(JSON.parse(readFileSync(join(root, stack, 'package.json'), 'utf8')).devDependencies ?? {}),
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
