import assert from 'node:assert/strict';
import { test } from 'node:test';
import { foldEntries, foldedKinds, folderCounts, kindCounts, place, rollup, sortEntries, sortGroups, toFiles } from './doclist.js';
import { fullId, makeSnapshot } from './fixture.js';

/** @type {Record<string, import('./doclist.js').DocKind>} */
const BY_EXT = { html: 'page', md: 'markdown', svg: 'image', json: 'data', py: 'code', css: 'style' };
const kindOf = (/** @type {{path: string}} */ d) => BY_EXT[d.path.split('.').at(-1) ?? ''] ?? 'code';
const s = makeSnapshot([
  { id: 'aa', created: 2000 },
  { id: 'bb', created: 1000 },
]);
const rec = (/** @type {string} */ id) => /** @type {import('./time.js').IssueRecord} */ (s.records.get(fullId(id)));
const dir = 'store/docs/aa000000-slug';
const files = toFiles(
  [
    {
      rec: rec('aa'),
      docs: [
        'notes.md',
        'deck/talk.html',
        'deck/a.css',
        'deck/b.css',
        'deck/sub/c.md',
        'figures/x.svg',
        'figures/y.svg',
        'figures/plot.py',
        'lone/only.json',
        'deck/.keep',
      ].map((p) => ({ path: `${dir}/${p}`, origin: 'owned', address_path: p })),
    },
  ],
  kindOf,
);

test('test_place_folds_an_owned_document_by_its_address_path_and_any_other_by_its_directory', () => {
  const owned = (/** @type {string} */ p) => ({ path: `${dir}/${p}`, origin: 'owned', address_path: p });
  const external = (/** @type {string} */ path) => ({ path, origin: 'external' });
  assert.deepEqual(place(owned('deck/sub/c.md')), { folder: 'deck/', name: 'sub/c.md' });
  assert.deepEqual(place(owned('notes.md')), { folder: null, name: 'notes.md' });
  assert.deepEqual(place(external('dev/design/plan.md')), { folder: 'dev/design/', name: 'plan.md' });
  assert.deepEqual(place(external('README.md')), { folder: null, name: 'README.md' });
  // A folder whose name starts with the short id is no sign of ownership.
  assert.deepEqual(place(external('docs/aa000000-reference/notes.md')), { folder: 'docs/aa000000-reference/', name: 'notes.md' });
});

test('test_foldEntries_shows_a_folder_with_one_top_level_page_as_that_page_and_others_as_counts', () => {
  const entries = new Map(foldEntries(files).map((e) => [e.folder ?? e.lead?.name, e]));
  const deck = entries.get('deck/');
  assert.equal(deck?.lead?.name, 'talk.html');
  assert.equal(foldedKinds(deck.files.filter((f) => f !== deck.lead)), '1 markdown + 1 code + 2 styles');
  const figures = entries.get('figures/');
  assert.equal(figures?.lead, null);
  assert.equal(folderCounts(figures.files), '2 svg + 1 py');
  assert.equal(entries.get('lone/')?.lead?.name, 'only.json', 'a folder of one file shows as the file');
  assert.equal(entries.get('notes.md')?.files.length, 1);
});

test('test_kindCounts_counts_files_per_kind_in_priority_order', () => {
  assert.deepEqual(
    kindCounts(files).map((k) => [k.kind, k.count]),
    [
      ['page', 1],
      ['markdown', 2],
      ['image', 2],
      ['data', 1],
      ['code', 2],
      ['style', 2],
    ],
  );
});

test('test_rollup_counts_files_per_extension_most_first', () => {
  assert.equal(rollup(files), 'css 2, md 2, svg 2, file 1, html 1, json 1, py 1');
});

test('test_sortEntries_orders_by_kind_priority_then_name', () => {
  const entries = foldEntries(files);
  assert.deepEqual(
    sortEntries(entries).map((e) => e.folder ?? e.lead?.name),
    ['deck/', 'notes.md', 'figures/', 'lone/'],
  );
});

test('test_sortGroups_puts_the_highest_priority_kind_first_or_the_newest_issue_first', () => {
  const of = (/** @type {string} */ kind) => files.filter((f) => f.kind === kind);
  // aa is the older issue; bb holds the code.
  const groups = [
    { rec: rec('aa'), files: of('page') },
    { rec: rec('bb'), files: of('code') },
  ];
  assert.deepEqual(
    sortGroups(groups, 'type').map((g) => g.rec.short_id),
    ['aa000000', 'bb000000'],
  );
  assert.deepEqual(
    sortGroups(groups, 'created').map((g) => g.rec.short_id),
    ['bb000000', 'aa000000'],
  );
});
