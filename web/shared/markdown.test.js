import assert from 'node:assert/strict';
import { test } from 'node:test';
import { hasMath, parseInline, parseMarkdown } from './markdown.js';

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
  assert.deepEqual(
    spans.filter((s) => s.type === 'link').map((s) => s.type === 'link' && s.href),
    ['../rel', '#frag'],
  );
});

test('test_parseMarkdown_keeps_raw_html_as_text', () => {
  const [p] = parseMarkdown('<script>alert(1)</script>');
  assert.ok(p.type === 'paragraph' && p.spans.every((s) => s.type === 'text'));
});

test('test_parseInline_reads_the_four_math_delimiters', () => {
  const math = (/** @type {string} */ t) =>
    parseInline(t)
      .filter((s) => s.type === 'math')
      .map((s) => s.type === 'math' && [s.text, s.display]);
  assert.deepEqual(math('a $x^2$ b $$\\int f$$ c \\(y\\) d \\[z\\]'), [
    ['x^2', false],
    ['\\int f', true],
    ['y', false],
    ['z', true],
  ]);
  assert.deepEqual(math('`$x$` stays code'), []);
});

test('test_parseInline_keeps_dollar_amounts_and_escaped_dollars_as_text', () => {
  for (const t of ['costs $5 and $10 total', 'US$5-$10', '($5/$10)', '$HOME/$PATH', 'a $ b $ c']) {
    assert.deepEqual(
      parseInline(t).map((s) => s.type),
      ['text'],
      t,
    );
  }
  assert.equal(
    parseInline('price \\$5 and $x$')
      .map((s) => s.text)
      .join(''),
    'price $5 and x',
  );
});

test('test_parseMarkdown_keeps_a_display_math_block_whole_across_blank_and_list_like_lines', () => {
  const blocks = parseMarkdown('Intro\n$$\na\n\n- b\n$$\nafter');
  assert.deepEqual(
    blocks.map((b) => b.type),
    ['paragraph', 'paragraph', 'paragraph'],
  );
  assert.deepEqual(blocks[1].type === 'paragraph' && blocks[1].spans, [{ type: 'math', text: 'a\n\n- b', display: true }]);
  assert.ok(hasMath(blocks) && !hasMath(parseMarkdown('costs $5 and $10')));
});

test('test_parseInline_parses_code_and_emphasis_inside_link_text', () => {
  const [link] = parseInline('[`plan.md` *draft*](plan.md)');
  assert.ok(link.type === 'link');
  assert.deepEqual(
    link.spans.map((s) => s.type),
    ['code', 'text', 'em'],
  );
  assert.equal(parseInline('[mail](mailto:a@example.org)')[0].type, 'link');
});

test('test_parseMarkdown_keeps_a_fenced_blocks_language', () => {
  const [mermaid, plain] = parseMarkdown('```Mermaid title\ngraph TD; A-->B\n```\n\n```\nx\n```');
  assert.deepEqual(mermaid, { type: 'code', lang: 'mermaid', text: 'graph TD; A-->B' });
  assert.deepEqual(plain, { type: 'code', lang: '', text: 'x' });
});
