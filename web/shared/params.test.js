import assert from 'node:assert/strict';
import { test } from 'node:test';
import { NOW } from './fixture.js';
import { readParams, writeParams } from './params.js';

test('test_params_round_trip_through_the_url', () => {
  const p = {
    ...readParams(''),
    view: /** @type {const} */ ('container'),
    id: 'box',
    sel: 'x',
    level: 2,
    dkind: 'page',
    dsort: /** @type {const} */ ('created'),
    dtoggle: new Set(['ab', 'cd']),
    ehide: new Set(['gate_passed', 'issue_updated']),
    eissue: 'ab',
    econt: 'cd',
    egate: 'g',
    eactor: 'x',
    edepth: 400,
    from: NOW - 3_600_000 * 24,
    to: NOW,
  };
  const back = readParams(writeParams(p));
  const minute = (/** @type {number|null} */ t) => t && Math.floor(t / 60000);
  assert.deepEqual({ ...back, from: minute(back.from), to: minute(back.to) }, { ...p, from: minute(p.from), to: minute(p.to) });
});

test('test_readParams_hides_issue_updated_events_by_default', () => {
  assert.deepEqual([...readParams('view=feed').ehide], ['issue_updated']);
  assert.deepEqual([...readParams('view=feed&ehide=').ehide], []);
});
