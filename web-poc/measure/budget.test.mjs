// The "hackable" bound as a test: the numbers REPORT.md proposes for the
// rebuild, checked against the recommended stack's sources and build.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { test } from 'node:test';

const STACK = 'preact';
const BUDGET = {
  runtimeDependencies: 2,
  viewLines: 120,
  shellLines: 160,
  sharedModuleLines: 160,
  shippedGzipBytes: 60_000,
  // On-demand renderers (KaTeX) load only when a page needs them, outside the
  // shipped-bytes and dependency bounds; their JS, CSS, and fonts have this one.
  onDemandGzipBytes: 400_000,
};

const metrics = JSON.parse(execFileSync('node', ['metrics.mjs'], { cwd: import.meta.dirname, encoding: 'utf8' }));
const stack = metrics.stacks.find((s) => s.stack === STACK);

test('test_budget_runtime_dependencies_stay_within_the_bound', () => {
  assert.ok(stack.runtimeDependencies.length <= BUDGET.runtimeDependencies, stack.runtimeDependencies.join(', '));
});

test('test_budget_every_view_module_stays_within_the_line_bound', () => {
  Object.entries(stack.lines)
    .filter(([file]) => file !== 'main.js')
    .forEach(([file, lines]) => assert.ok(lines <= BUDGET.viewLines, `${file}: ${lines}`));
  assert.ok(stack.lines['main.js'] <= BUDGET.shellLines, `main.js: ${stack.lines['main.js']}`);
});

test('test_budget_every_shared_module_stays_within_the_line_bound', () => {
  Object.entries(metrics.shared).forEach(([file, lines]) =>
    assert.ok(lines <= BUDGET.sharedModuleLines, `${file}: ${lines}`),
  );
});

test('test_budget_shipped_bytes_stay_within_the_bound', () => {
  assert.ok(stack.shippedGzipBytes <= BUDGET.shippedGzipBytes, String(stack.shippedGzipBytes));
});

test('test_budget_on_demand_renderers_stay_within_their_own_bound', () => {
  const parts = Object.values(stack.onDemand).flatMap((pkg) => Object.values(pkg));
  const total = parts.reduce((n, p) => n + p.gzipBytes, 0);
  assert.ok(parts.length > 0 && total <= BUDGET.onDemandGzipBytes, String(total));
});
