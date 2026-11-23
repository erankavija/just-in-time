import assert from 'node:assert/strict';
import { test } from 'node:test';
import { readParams, writeParams } from './params.js';
import { cardRoute } from './routes.js';

const issue = { id: 'abcd1234-0000-0000-0000-000000000000', short_id: 'abcd1234' };
/** The URL a route leads to from `from`. @param {string} from @param {Partial<import('./params.js').Params>} change */
const go = (from, change) => readParams(writeParams({ ...readParams(from), ...change }));

test('test_cardRoute_sends_each_card_kind_to_its_view', () => {
  const now = go('?view=timeline', cardRoute.now(issue));
  assert.deepEqual([now.view, now.id], ['issue', 'abcd1234']);
  const dep = go('?view=container&id=x&sel=y&tab=time', cardRoute.dependency(issue));
  assert.deepEqual([dep.view, dep.id, dep.sel, dep.tab], ['issue', 'abcd1234', null, null]);
  const picked = go('?view=graph&level=2', cardRoute.graphIssue(issue));
  assert.deepEqual([picked.view, picked.sel, picked.level], ['graph', issue.id, 2]);
  const opened = go('?view=graph', cardRoute.group('group:g', new Set()));
  assert.deepEqual([opened.view, [...opened.expanded]], ['graph', ['group:g']]);
  assert.deepEqual([...go('?view=graph&expand=group:g', cardRoute.group('group:g', opened.expanded)).expanded], []);
});
