import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artifactsUnder, decodeText, docAddress, lineFragment, parseCsv, pickRenderer, rawUrl, rowFragment, slugify } from './documents.js';
import { fullId, makeSnapshot } from './fixture.js';

const REGISTRY = [
  { name: 'md', formats: ['markdown'], extensions: ['md'], accepts: () => true },
  { name: 'table', formats: [], extensions: ['csv'], accepts: () => true },
  { name: 'text', formats: [], extensions: [], accepts: () => true },
];

test('test_pickRenderer_uses_the_extension_and_the_declared_format_only_without_one', () => {
  const pick = (/** @type {string} */ path, /** @type {string|null} */ format) => pickRenderer(REGISTRY, { path, format }, 'text').name;
  assert.equal(pick('notes.csv', 'markdown'), 'table');
  assert.equal(pick('notes', 'markdown'), 'md');
  assert.equal(pick('tool.py', 'markdown'), 'text');
  assert.equal(pick('data/Run.CSV', null), 'table');
  assert.equal(pick('script.unknown', null), 'text');
  assert.equal(pick('no-extension', null), 'text');
});

test('test_parseCsv_skips_comment_lines_and_keeps_quoted_commas_quotes_and_newlines', () => {
  const csv = '# produced by run 7\nname,note\n# mid-file comment\r\na,"x, ""y""\nz"\nb,#not-a-comment\n\n';
  assert.deepEqual(parseCsv(csv), [
    ['name', 'note'],
    ['a', 'x, "y"\nz'],
    ['b', '#not-a-comment'],
  ]);
});

test('test_rowFragment_accepts_only_a_positive_row', () => {
  assert.equal(rowFragment('row-6'), 6);
  assert.deepEqual(['row-0', 'row-x', 'rows-1', ''].map(rowFragment), [null, null, null, null]);
});

test('test_lineFragment_accepts_one_line_or_an_ascending_range', () => {
  assert.deepEqual(lineFragment('L10-L20'), { from: 10, to: 20 });
  assert.deepEqual(lineFragment('L7'), { from: 7, to: 7 });
  assert.deepEqual(['L20-L10', 'L0', 'l3', '10'].map(lineFragment), [null, null, null, null]);
});

test('test_slugify_keeps_lowercase_words_joined_by_hyphens', () => {
  assert.equal(slugify('Success Criteria: v1.0!'), 'success-criteria-v10');
});

test('test_docAddress_uses_the_listed_address_path', () => {
  const owned = { path: '.jit/docs/abcd1234-slug/results/curve.csv', origin: 'owned', address_path: 'results/curve.csv' };
  const linked = { path: 'dev/design/plan.md', origin: 'external', address_path: 'dev/design/plan.md' };
  assert.equal(docAddress('abcd1234', owned, 'row-6'), 'abcd1234/doc/results/curve.csv#row-6');
  assert.equal(docAddress('abcd1234', linked), 'abcd1234/doc/dev/design/plan.md');
});

test('test_rawUrl_encodes_the_path_as_one_segment', () => {
  const path = '.jit/docs/abcd1234-slug/results/curve.csv';
  assert.equal(rawUrl('', 'abcd1234', path), '/api/issues/abcd1234/documents/.jit%2Fdocs%2Fabcd1234-slug%2Fresults%2Fcurve.csv/raw');
});

test('test_artifactsUnder_groups_documents_of_the_container_and_its_subtree_depth_first', () => {
  const doc = (/** @type {string} */ p) => [{ path: p, origin: 'owned' }];
  const s = makeSnapshot([
    { id: 'top', type: 'inner', docs: doc('top.md') },
    { id: 'mid', type: 'leafish', parent: 'top' },
    { id: 'deep', parent: 'mid', docs: doc('deep.csv') },
    { id: 'side', parent: 'top', docs: doc('side.png') },
    { id: 'other', docs: doc('other.md') },
  ]);
  const groups = artifactsUnder(s, fullId('top'));
  assert.deepEqual(
    groups.map((g) => g.rec.id),
    ['top', 'deep', 'side'].map(fullId),
  );
});

test('test_decodeText_reads_utf8_bodies_whatever_their_label_and_refuses_binary', () => {
  const bytes = (/** @type {number[]} */ b) => new Uint8Array(b).buffer;
  const utf8 = new TextEncoder().encode('{"a":"é"}\n').buffer;
  assert.equal(decodeText('application/octet-stream', utf8), '{"a":"é"}\n');
  assert.equal(decodeText('application/octet-stream', bytes([0x89, 0x50, 0x4e, 0x47])), null);
  assert.equal(decodeText('application/octet-stream', bytes([0x61, 0x00, 0x62])), null);
  assert.equal(decodeText('text/plain', bytes([0x61, 0xff])), 'a�');
});
