import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ApiError, failure, loadBase, toSnapshot } from './api.js';
import { prepareContainer } from './container.js';
import { fullId, makeSnapshot } from './fixture.js';
import { readParams } from './params.js';

test('test_loadBase_reads_the_open_graph_scope_with_the_hierarchy_and_project', async () => {
  const store = makeSnapshot([{ id: 'a', state: 'ready' }]);
  const asked = [];
  const base = await loadBase('', async (url) => {
    asked.push(url);
    return url.startsWith('/api/health') ? { project_name: 'fixture' } : url.startsWith('/api/graph') ? store.graph : store.hierarchy;
  });
  assert.ok(asked.includes('/api/graph?scope=open'));
  assert.equal(base.project, 'fixture');
  assert.equal(base.graph, store.graph);
});

test('test_toSnapshot_merges_loaded_graph_parts_by_id_and_joins_records_so_an_archived_container_opens', () => {
  const store = makeSnapshot([
    { id: 'epic', type: 'inner', state: 'archived', docs: [{ path: 'docs/epic/talk.html', origin: 'owned' }] },
    { id: 'a', parent: 'epic', state: 'done', claimed: 30, done: 20 },
  ]);
  const empty = { count: 0, nodes: [], edges: [] };
  const base = { graph: empty, hierarchy: store.hierarchy, project: 'fixture', loadedAt: store.loadedAt };
  const under = { count: store.issues.length, issues: store.issues, nodes: store.graph.nodes };
  const snapshot = toSnapshot(base, { graphs: [store.graph], lists: [under] });
  assert.equal(snapshot.byId.size, store.graph.nodes.length);
  assert.equal(snapshot.graph.edges.length, store.graph.edges.length);
  assert.equal(snapshot.records.get(fullId('epic'))?.state, 'archived');
  const slim = { count: 1, issues: [], nodes: [{ id: fullId('a'), label: 'renamed' }] };
  const merged = toSnapshot(base, { graphs: [store.graph], lists: [slim] }).byId.get(fullId('a'));
  assert.deepEqual([merged?.label, merged?.parent], ['renamed', fullId('epic')], 'a slim node keeps the fuller fields');
  const view = prepareContainer(snapshot, { ...readParams('?view=container'), id: fullId('epic') }, { width: 1400, height: 800 });
  assert.equal(view?.tab, 'artifacts');
  assert.equal(view?.overview?.rec.state, 'archived');
});

test('test_failure_reads_the_servers_error_body_and_falls_back_to_the_status', async () => {
  const body = { error: { code: 'INVALID_ARGUMENT', message: 'the address contains a colon' } };
  const e = await failure(new Response(JSON.stringify(body), { status: 400 }));
  assert.ok(e instanceof ApiError);
  assert.deepEqual([e.status, e.code, e.message], [400, 'INVALID_ARGUMENT', 'the address contains a colon']);
  const bare = await failure(new Response('', { status: 502 }));
  assert.deepEqual([bare.code, bare.message], [null, 'HTTP 502']);
});
