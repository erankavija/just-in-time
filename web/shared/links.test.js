import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fullId, makeSnapshot } from './fixture.js';
import { addressRoute, documentIndex, folderOf, joinPath, labelLink, resolveLink } from './links.js';
import { parseInline } from './markdown.js';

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

/** The addresses `parseInline` links in `text`, with their routes. @param {string} text */
const addresses = (text) => parseInline(text).flatMap((s) => (s.type === 'address' ? [[s.text, s.route.view, s.code]] : []));

test('test_parseInline_links_bare_addresses_and_keeps_trailing_punctuation_outside', () => {
  assert.deepEqual(addresses('as @/charter/D-11 requires.'), [['@/charter/D-11', 'item', false]]);
  assert.deepEqual(addresses('(see @/inv/dag-acyclic), then @/rule/x.'), [['@/inv/dag-acyclic', 'item', false], ['@/rule/x', 'item', false]]);
  assert.equal(parseInline('see @/inv/dag-acyclic.').at(-1)?.text, '.');
});

test('test_parseInline_links_a_code_span_only_when_it_holds_just_an_address', () => {
  assert.deepEqual(addresses('use `@/inv/dag-acyclic` here'), [['@/inv/dag-acyclic', 'item', true]]);
  assert.deepEqual(addresses('`@/inv/x and more`'), []);
});

test('test_addressRoute_follows_the_core_grammar_for_each_form', () => {
  assert.deepEqual(addressRoute('@/inv/dag-acyclic'), { view: 'item', id: '@/inv/dag-acyclic' }, 'an alias kind is a kind segment');
  assert.deepEqual(addressRoute('@/issue/ab12cd34/requirement/REQ-01'), { view: 'item', id: '@/issue/ab12cd34/requirement/REQ-01' });
  assert.deepEqual(addressRoute('@/issue/ab12cd34'), { view: 'issue', id: 'ab12cd34' });
  assert.deepEqual(addressRoute('@acme/invariant/x'), { view: 'item', id: '@acme/invariant/x' }, 'a named project');
  for (const bad of ['@/inv/a/b', '@acme/issue/ab12/kind/x', '@/issue/ab12/kind', '@/inv/a:b', '@/inv', 'inv/x']) assert.equal(addressRoute(bad), null, bad);
});

test('test_parseInline_leaves_e_mail_and_path_lookalikes_as_text', () => {
  for (const t of ['mail ops@example.org/x/y', 'see a/@/inv/x', 'user@/inv/x']) assert.deepEqual(addresses(t), [], t);
});

test('test_labelLink_links_the_value_of_a_label_in_a_declared_link_namespace', () => {
  const ns = new Set(['per', 'satisfies']);
  assert.deepEqual(labelLink('per:@/charter/D-11', ns), { namespace: 'per', value: '@/charter/D-11', route: { view: 'item', id: '@/charter/D-11' } });
  assert.deepEqual(labelLink('satisfies:ab12cd34/REQ-01', ns)?.route, { view: 'item', id: 'ab12cd34/REQ-01' }, 'the sugar form');
  assert.equal(labelLink('type:task', ns), null, 'a namespace no kind links through');
  assert.equal(labelLink('per:REQ-01', ns), null, 'a bare self-id is no address');
});
