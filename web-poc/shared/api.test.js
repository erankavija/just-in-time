import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ApiError, failure, loadSnapshot } from './api.js';
import { prepareContainer } from './container.js';
import { fullId, makeSnapshot } from './fixture.js';
import { readParams } from './params.js';

test('test_loadSnapshot_reads_archived_records_so_an_archived_container_opens', async () => {
  const store = makeSnapshot([
    { id: 'epic', type: 'inner', state: 'archived', docs: [{ path: 'docs/epic/talk.html', origin: 'owned' }] },
    { id: 'a', parent: 'epic', state: 'done', claimed: 30, done: 20 },
  ]);
  const visible = store.issues.filter((r) => r.state !== 'archived');
  const reads = new Map([
    ['/api/graph', store.graph],
    ['/api/config/hierarchy', store.hierarchy],
    ['/api/health', { project_name: 'fixture' }],
    ['/api/issues', visible],
    ['/api/issues?state=archived', store.issues.filter((r) => r.state === 'archived')],
  ]);
  const snapshot = await loadSnapshot('', async (url) => reads.get(url));
  assert.equal(snapshot.records.get(fullId('epic'))?.state, 'archived');
  assert.equal(snapshot.issues.length, store.issues.length);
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
