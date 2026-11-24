import assert from 'node:assert/strict';
import { test } from 'node:test';
import { childPath, children, onPath, parseJsonl, pathSegments, resolves, tryParse } from './structured.js';
import { parseToml } from './toml.js';

test('test_parseToml_reads_tables_arrays_of_tables_keys_strings_and_numbers', () => {
  const text = [
    '# comment',
    'title = "a \\"b\\" \\u00e9" # trailing',
    "path = 'C:\\raw'",
    'site."key.with.dots" = 1',
    'n = [1_000, -2, 0x1f, 3.5e2, inf, true]',
    'nested = [[1, 2], ["x"],',
    '  ]',
    'inline = { a = 1, b.c = "d" }',
    'when = 1979-05-27T07:32:00Z',
    'long = """',
    'one \\',
    '   two"""',
    "lit = '''",
    "keep \\n'''",
    '[server.http]',
    'port = 80',
    '[[run]]',
    'id = 1',
    '[[run]]',
    'id = 2',
    '[run.meta]',
    'ok = false',
  ].join('\n');
  assert.deepEqual(parseToml(text), {
    title: 'a "b" é',
    path: 'C:\\raw',
    site: { 'key.with.dots': 1 },
    n: [1000, -2, 31, 350, Infinity, true],
    nested: [[1, 2], ['x']],
    inline: { a: 1, b: { c: 'd' } },
    when: '1979-05-27T07:32:00Z',
    long: 'one two',
    lit: 'keep \\n',
    server: { http: { port: 80 } },
    run: [{ id: 1 }, { id: 2, meta: { ok: false } }],
  });
});

test('test_parseToml_rejects_malformed_input', () => {
  for (const bad of ['a = ', 'a = "open', '[t', 'a = 1 b = 2', 'a = [1 2]', 'a = what']) {
    assert.throws(() => parseToml(bad), SyntaxError, bad);
  }
});

test('test_tryParse_reads_json_lines_per_line_and_reports_any_bad_line_as_null', () => {
  assert.deepEqual(parseJsonl('{"a":1}\n\n[2]\n'), [{ a: 1 }, [2]]);
  assert.equal(tryParse('jsonl', '{"a":1}\nnot json'), null);
  assert.equal(tryParse('json', '{'), null);
  assert.deepEqual(tryParse('json', '{"a":[1]}')?.value, { a: [1] });
});

test('test_path_fragments_round_trip_keys_with_slashes_and_name_only_existing_nodes', () => {
  const value = { results: [{ score: 0.5 }], 'a/b': { '50%': null } };
  const path = childPath(childPath('', 'a/b'), '50%');
  assert.deepEqual(pathSegments(path), ['a/b', '50%']);
  assert.ok(resolves(value, path));
  assert.ok(resolves(value, 'results/0/score'));
  assert.ok(!resolves(value, 'results/1'));
  assert.ok(!resolves(value, 'results/0/score/x'));
  assert.ok(!resolves(value, '%E0%A4%A'));
  assert.deepEqual(children([7]), [['0', 7]]);
  assert.deepEqual([onPath('', 'x'), onPath('results', 'results/0'), onPath('res', 'results/0')], [true, true, false]);
});
