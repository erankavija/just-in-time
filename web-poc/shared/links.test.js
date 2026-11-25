import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fullId, makeSnapshot } from './fixture.js';
import { documentIndex, folderOf, joinPath, resolveLink } from './links.js';

const s = makeSnapshot([
  { id: 'aa', docs: [{ path: 'store/docs/aa-x/plan.md', origin: 'owned' }, { path: 'shared/notes.md', origin: 'external' }] },
  { id: 'bb', docs: [{ path: 'shared/notes.md', origin: 'external' }, { path: 'store/docs/bb-y/report.md', origin: 'owned' }] },
]);
const documents = documentIndex(s);
const from = { base: folderOf('store/docs/aa-x/design.md'), documents, issueId: s.records.get(fullId('aa'))?.short_id };

test('test_resolveLink_opens_a_sibling_listed_document_of_the_holding_issue', () => {
  assert.deepEqual(resolveLink('plan.md', from), { kind: 'doc', issueId: 'aa000000', path: 'store/docs/aa-x/plan.md', frag: '' });
  assert.deepEqual(resolveLink('./plan.md#goals', from), { kind: 'doc', issueId: 'aa000000', path: 'store/docs/aa-x/plan.md', frag: 'goals' });
});

test('test_resolveLink_climbs_with_dotdot_to_the_root_and_reads_unlisted_paths_as_repository_files', () => {
  assert.deepEqual(resolveLink('../../../crates/x/src/lib.rs#L40', from), { kind: 'file', path: 'crates/x/src/lib.rs', frag: 'L40' });
  assert.deepEqual(resolveLink('/crates/x/a%20b.rs', from), { kind: 'file', path: 'crates/x/a b.rs', frag: '' }, 'a rooted path starts at the root');
});

test('test_resolveLink_marks_a_path_above_the_root_unresolvable', () => {
  assert.equal(resolveLink('../../../../etc/passwd', from).kind, 'unresolvable');
  assert.equal(joinPath('', '../x'), null);
});

test('test_resolveLink_keeps_anchors_item_addresses_and_absolute_urls_apart', () => {
  assert.deepEqual(resolveLink('#sources-of-truth', from), { kind: 'anchor', frag: 'sources-of-truth' });
  assert.deepEqual(resolveLink('@/inv/dag-acyclic', from), { kind: 'item', address: '@/inv/dag-acyclic' });
  assert.deepEqual(resolveLink('https://example.org/a', from), { kind: 'external', href: 'https://example.org/a' });
  assert.equal(resolveLink('mailto:a@example.org', from).kind, 'external');
  assert.equal(resolveLink('ftp://example.org', from).kind, 'unresolvable');
});

test('test_resolveLink_opens_a_document_listed_by_another_issue_and_prefers_the_holding_issue', () => {
  assert.deepEqual(resolveLink('../bb-y/report.md', from), { kind: 'doc', issueId: 'bb000000', path: 'store/docs/bb-y/report.md', frag: '' });
  assert.equal(resolveLink('/shared/notes.md', from).kind === 'doc' && resolveLink('/shared/notes.md', from).issueId, 'aa000000');
  assert.equal(resolveLink('/shared/notes.md', { ...from, issueId: 'bb000000' }).issueId, 'bb000000');
});

test('test_resolveLink_resolves_a_description_link_against_the_repository_root', () => {
  assert.deepEqual(resolveLink('crates/x/lib.rs', { base: '', documents }), { kind: 'file', path: 'crates/x/lib.rs', frag: '' });
});
