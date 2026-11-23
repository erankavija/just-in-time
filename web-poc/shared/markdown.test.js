import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseInline, parseMarkdown } from './markdown.js';

const types = (/** @type {string} */ md) => parseMarkdown(md).map((b) => b.type);

test('test_parseMarkdown_recognises_each_block_kind', () => {
  const md = [
    '## Success criteria',
    '',
    'A paragraph',
    'continues here.',
    '',
    '- one',
    '  - nested',
    '1. first',
    '',
    '```sh',
    '# not a heading',
    '```',
    '> quoted',
    '',
    '---',
    '',
    '| a | b |',
    '|---|---|',
    '| 1 | 2 |',
  ].join('\n');
  assert.deepEqual(types(md), ['heading', 'paragraph', 'list', 'code', 'quote', 'rule', 'table']);
  const [, paragraph, list, code, , , table] = parseMarkdown(md);
  assert.equal(paragraph.type === 'paragraph' && paragraph.spans.map((s) => s.text).join(''), 'A paragraph continues here.');
  assert.ok(list.type === 'list' && list.items.length === 3 && list.items[1].depth === 1);
  assert.equal(code.type === 'code' && code.text, '# not a heading');
  assert.ok(table.type === 'table' && table.head.length === 2 && table.rows.length === 1);
});

test('test_parseInline_parses_code_strong_emphasis_and_links_but_not_underscores', () => {
  const spans = parseInline('use `jit` **now** *please* see [docs](https://x.test/a) gates_status_field');
  assert.deepEqual(
    spans.filter((s) => s.type !== 'text').map((s) => s.type),
    ['code', 'strong', 'em', 'link'],
  );
  assert.ok(spans.some((s) => s.type === 'text' && s.text.includes('gates_status_field')));
});

test('test_parseInline_renders_links_with_unsafe_targets_as_text', () => {
  const spans = parseInline('[x](javascript:alert(1)) [y](data:text/html,1) [z](../rel) [w](#frag)');
  assert.deepEqual(spans.filter((s) => s.type === 'link').map((s) => s.type === 'link' && s.href), ['../rel', '#frag']);
});

test('test_parseMarkdown_keeps_raw_html_as_text', () => {
  const [p] = parseMarkdown('<script>alert(1)</script>');
  assert.ok(p.type === 'paragraph' && p.spans.every((s) => s.type === 'text'));
});
