// Markdown subset for issue descriptions, parsed to data that the views render
// with Preact's escaping: headings, paragraphs, lists, fenced code, block
// quotes, rules, and pipe tables; inline code, **strong**, *emphasis*, links,
// TeX math, and `@`-tokens the server may resolve to addresses (bare, or alone
// in a code span). Raw HTML stays text. Underscore emphasis is not parsed, because
// identifiers such as `gates_status` are common in descriptions.
//
// Math is `$$…$$` or `\[…\]` (display) and `\(…\)` or `$…$` (inline). A single
// `$` opens only before a non-space and after neither a word character nor a
// backslash, and closes only after a non-space and before no word character,
// so "$5 and $10" stays text; `\$` is a literal dollar.

/**
 * @typedef {{type: 'text', text: string} | {type: 'code', text: string} | {type: 'strong', text: string}
 *   | {type: 'em', text: string} | {type: 'link', text: string, href: string, spans: Span[]}
 *   | {type: 'math', text: string, display: boolean}
 *   | {type: 'address', text: string, code: boolean}} Span  An `address` is an `@`-token the server may resolve.
 */
/**
 * @typedef {{type: 'heading', level: number, spans: Span[]} | {type: 'paragraph', spans: Span[]}
 *   | {type: 'quote', spans: Span[]} | {type: 'code', text: string, lang: string} | {type: 'rule'}
 *   | {type: 'list', ordered: boolean, items: {depth: number, spans: Span[]}[]}
 *   | {type: 'table', head: Span[][], rows: Span[][][]}} Block
 */

/**
 * A prose token that may start an item address: `@` and what follows up to
 * whitespace, not inside a word, path, or e-mail. The server decides how much
 * of it, if any, is an address.
 */
const ADDRESS_TOKEN = '(?<![\\p{L}\\p{N}_@./\\\\-])@\\S+';

const FENCE = /^\s*(```|~~~)/;
const HEADING = /^(#{1,6})\s+(.*?)\s*#*\s*$/;
const RULE = /^\s*([-*_])(\s*\1){2,}\s*$/;
const ITEM = /^(\s*)([-*+]|\d+[.)])\s+(.*)$/;
const QUOTE = /^\s*>\s?(.*)$/;
const TABLE_RULE = /^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?\s*$/;
/** A display-math block's opener at the start of a line, and its closer. */
const MATH_BLOCK = /^\s*(\$\$|\\\[)/;
const MATH_CLOSE = /** @type {Record<string, string>} */ ({ $$: '$$', '\\[': '\\]' });

/** @param {string} line @param {string|undefined} next */
const startsBlock = (line, next) =>
  FENCE.test(line) ||
  MATH_BLOCK.test(line) ||
  HEADING.test(line) ||
  RULE.test(line) ||
  ITEM.test(line) ||
  QUOTE.test(line) ||
  isTable(line, next);

/** @param {string} line @param {string|undefined} next */
const isTable = (line, next) => line.includes('|') && next !== undefined && TABLE_RULE.test(next);

/** @param {string} row */
const cells = (row) =>
  row
    .trim()
    .replace(/^\|/, '')
    .replace(/\|$/, '')
    .split('|')
    .map((c) => parseInline(c.trim()));

/**
 * @param {string} source
 * @returns {Block[]}
 */
export function parseMarkdown(source) {
  const lines = source.replace(/\r\n?/g, '\n').split('\n');
  /** @type {Block[]} */
  const blocks = [];
  let i = 0;
  /** Consecutive lines from `i` while `keep` holds. @param {(l: string) => boolean} keep */
  const take = (keep) => {
    const start = i;
    while (i < lines.length && keep(lines[i])) i++;
    return lines.slice(start, i);
  };
  while (i < lines.length) {
    const line = lines[i];
    const fence = line.match(FENCE);
    const heading = line.match(HEADING);
    const math = line.match(MATH_BLOCK);
    if (!line.trim()) i++;
    else if (math) {
      // Lines up to the one holding the closer, so blank lines and `- x` stay inside.
      const start = i;
      const close = MATH_CLOSE[math[1]];
      const opened = line.indexOf(math[1]) + math[1].length;
      if (!line.includes(close, opened)) while (++i < lines.length && !lines[i].includes(close));
      i++;
      blocks.push({ type: 'paragraph', spans: parseInline(lines.slice(start, i).join('\n')) });
    } else if (fence) {
      const lang = line.trim().slice(fence[1].length).trim().split(/\s/)[0].toLowerCase();
      i++;
      blocks.push({ type: 'code', lang, text: take((l) => !l.trim().startsWith(fence[1])).join('\n') });
      i++;
    } else if (heading) {
      blocks.push({ type: 'heading', level: heading[1].length, spans: parseInline(heading[2]) });
      i++;
    } else if (RULE.test(line)) {
      blocks.push({ type: 'rule' });
      i++;
    } else if (isTable(line, lines[i + 1])) {
      const head = cells(line);
      i += 2;
      blocks.push({ type: 'table', head, rows: take((l) => l.includes('|') && l.trim() !== '').map(cells) });
    } else if (ITEM.test(line)) {
      const items = take((l) => ITEM.test(l) || (/^\s+\S/.test(l) && !FENCE.test(l)));
      blocks.push({
        type: 'list',
        ordered: /^\s*\d/.test(line),
        items: items.reduce(
          (acc, l) => {
            const m = l.match(ITEM);
            if (m) acc.push({ depth: Math.floor(m[1].length / 2), spans: parseInline(m[3]) });
            else if (acc.length) acc[acc.length - 1].spans.push(...parseInline(` ${l.trim()}`));
            return acc;
          },
          /** @type {{depth: number, spans: Span[]}[]} */ ([]),
        ),
      });
    } else if (QUOTE.test(line)) {
      const text = take((l) => QUOTE.test(l)).map((l) => l.replace(QUOTE, '$1'));
      blocks.push({ type: 'quote', spans: parseInline(text.join(' ')) });
    } else {
      const start = i;
      i++;
      while (i < lines.length && lines[i].trim() && !startsBlock(lines[i], lines[i + 1])) i++;
      blocks.push({ type: 'paragraph', spans: parseInline(lines.slice(start, i).join(' ')) });
    }
  }
  return blocks;
}

const INLINE = new RegExp(
  `${/\\\$|(`+)([^`]+?)\1|\$\$([\s\S]+?)\$\$|\\\[([\s\S]+?)\\\]|\\\(([\s\S]+?)\\\)|(?<![\\\w$])\$(?=[^\s$])((?:\\.|[^$\\])+?)(?<=[^\s\\])\$(?![\w$])|\*\*([^*]+)\*\*|\*([^*\s][^*]*?)\*|\[([^\]]+)\]\(([^)\s]+)\)/.source}|(${ADDRESS_TOKEN})`,
  'gu',
);

/** Links keep only web, mail, relative, and fragment targets; others render as text. */
const SAFE_HREF = /^(https?:\/\/|mailto:|\/|\.{0,2}\/|#)|^[^:]*$/i;

/**
 * @param {string} text
 * @returns {Span[]}
 */
export function parseInline(text) {
  /** @type {Span[]} */
  const spans = [];
  let last = 0;
  for (const m of text.matchAll(INLINE)) {
    const at = m.index ?? 0;
    if (at > last) spans.push({ type: 'text', text: text.slice(last, at) });
    const tex = m[3] ?? m[4] ?? m[5] ?? m[6];
    if (m[0] === '\\$') spans.push({ type: 'text', text: '$' });
    else if (m[2] !== undefined)
      spans.push(/^@\S+$/.test(m[2].trim()) ? { type: 'address', text: m[2].trim(), code: true } : { type: 'code', text: m[2] });
    else if (tex !== undefined) spans.push({ type: 'math', text: tex.trim(), display: m[3] !== undefined || m[4] !== undefined });
    else if (m[7] !== undefined) spans.push({ type: 'strong', text: m[7] });
    else if (m[8] !== undefined) spans.push({ type: 'em', text: m[8] });
    // Link text keeps its own code, emphasis, and math; it cannot hold a link.
    else if (m[11] !== undefined) spans.push({ type: 'address', text: m[11], code: false });
    else if (SAFE_HREF.test(m[10])) spans.push({ type: 'link', text: m[9], href: m[10], spans: parseInline(m[9]) });
    else spans.push({ type: 'text', text: m[0] });
    last = at + m[0].length;
  }
  if (last < text.length) spans.push({ type: 'text', text: text.slice(last) });
  return spans;
}

/** Every span of a block. @param {Block} b @returns {Span[]} */
const spansOf = (b) =>
  b.type === 'list'
    ? b.items.flatMap((it) => it.spans)
    : b.type === 'table'
      ? [...b.head, ...b.rows.flat()].flat()
      : 'spans' in b
        ? b.spans
        : [];

/** Whether any block holds math, so a renderer loads its typesetter. @param {Block[]} blocks */
export const hasMath = (blocks) => blocks.some((b) => spansOf(b).some((s) => s.type === 'math'));

/**
 * The references `blocks` hold, for one resolution read: link destinations,
 * and `@`-tokens outside link text.
 * @param {Block[]} blocks
 * @returns {{links: string[], addresses: string[]}}
 */
export function references(blocks) {
  const spans = blocks.flatMap(spansOf);
  return {
    links: [...new Set(spans.flatMap((s) => (s.type === 'link' ? [s.href] : [])))].sort(),
    addresses: [...new Set(spans.flatMap((s) => (s.type === 'address' ? [s.text] : [])))].sort(),
  };
}
