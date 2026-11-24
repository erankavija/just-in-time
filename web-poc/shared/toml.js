// TOML 1.0 reader for display: tables, arrays of tables, dotted and quoted
// keys, all four string forms, numbers, booleans, arrays, and inline tables.
// Dates and times stay strings. Malformed input throws; it checks less than a
// validating parser (a key defined twice keeps the last value).

const BARE = /[A-Za-z0-9_-]/;
const ESCAPES = /** @type {Record<string, string>} */ ({ b: '\b', t: '\t', n: '\n', f: '\f', r: '\r', '"': '"', '\\': '\\' });
const SCALAR = /^[^\s,\]}#]+/;
const DATE = /^\d{4}-\d{2}-\d{2}([Tt ]\d{2}:\d{2}(:\d{2}(\.\d+)?)?)?([Zz]|[+-]\d{2}:\d{2})?|^\d{2}:\d{2}:\d{2}(\.\d+)?/;

/** @typedef {Record<string, unknown>} Table */

/** @param {string} text @returns {Table} */
export function parseToml(text) {
  let i = 0;
  const fail = (/** @type {string} */ what) => {
    throw new SyntaxError(`TOML: ${what} at line ${text.slice(0, i).split('\n').length}`);
  };
  const skip = (/** @type {boolean} */ newlines) => {
    for (;;) {
      const c = text[i];
      if (c === ' ' || c === '\t' || c === '\r' || (newlines && c === '\n')) i++;
      else if (c === '#') while (i < text.length && text[i] !== '\n') i++;
      else return;
    }
  };
  const expect = (/** @type {string} */ s) => {
    if (!text.startsWith(s, i)) fail(`expected ${s}`);
    i += s.length;
  };
  const string = () => {
    const quote = text[i];
    const multi = text.startsWith(quote.repeat(3), i);
    i += multi ? 3 : 1;
    if (multi && text[i] === '\r') i++;
    if (multi && text[i] === '\n') i++;
    let out = '';
    for (;;) {
      if (i >= text.length || (!multi && text[i] === '\n')) fail('unterminated string');
      if (multi ? text.startsWith(quote.repeat(3), i) && text[i + 3] !== quote : text[i] === quote) break;
      const c = text[i++];
      if (c !== '\\' || quote === "'") out += c;
      else if (multi && /^[ \t]*\r?\n/.test(text.slice(i))) i = text.slice(i).search(/\S|$/) + i;
      else if (text[i] === 'u' || text[i] === 'U') {
        const n = text[i] === 'u' ? 4 : 8;
        out += String.fromCodePoint(Number.parseInt(text.slice(i + 1, i + 1 + n), 16));
        i += n + 1;
      } else out += ESCAPES[text[i++]] ?? fail('bad escape');
    }
    i += multi ? 3 : 1;
    return out;
  };
  const key = () => {
    /** @type {string[]} */
    const parts = [];
    do {
      skip(false);
      if (text[i] === '"' || text[i] === "'") parts.push(string());
      else {
        const start = i;
        while (i < text.length && BARE.test(text[i])) i++;
        if (i === start) fail('expected a key');
        parts.push(text.slice(start, i));
      }
      skip(false);
    } while (text[i] === '.' && ++i);
    return parts;
  };
  /** @returns {unknown} */
  const value = () => {
    const c = text[i];
    if (c === '"' || c === "'") return string();
    if (c === '[') {
      i++;
      const items = [];
      for (skip(true); text[i] !== ']'; skip(true)) {
        items.push(value());
        skip(true);
        if (text[i] === ',') i++;
        else if (text[i] !== ']') fail('expected , or ]');
      }
      i++;
      return items;
    }
    if (c === '{') {
      i++;
      /** @type {Table} */
      const table = {};
      for (skip(false); text[i] !== '}'; skip(false)) {
        const path = key();
        expect('=');
        skip(false);
        assign(table, path, value());
        skip(false);
        if (text[i] === ',') i++;
        else if (text[i] !== '}') fail('expected , or }');
      }
      i++;
      return table;
    }
    const date = text.slice(i).match(DATE);
    if (date) {
      i += date[0].length;
      return date[0];
    }
    const word = text.slice(i).match(SCALAR)?.[0] ?? fail('expected a value');
    i += word.length;
    if (word === 'true' || word === 'false') return word === 'true';
    const num = word.replace(/_/g, '');
    if (/^[+-]?(inf|nan)$/.test(num)) return num.includes('nan') ? Number.NaN : num.startsWith('-') ? -Infinity : Infinity;
    if (/^0[xob]/.test(num)) return Number(num);
    if (/^[+-]?\d+(\.\d+)?([eE][+-]?\d+)?$/.test(num)) return Number(num);
    return fail(`bad value ${word}`);
  };
  /** The table at `path` under `root`, created as needed; an array's last table. @param {Table} root @param {string[]} path */
  const descend = (root, path) =>
    path.reduce((t, k) => {
      if (t[k] === undefined) t[k] = {};
      const next = t[k];
      const table = Array.isArray(next) ? next[next.length - 1] : next;
      return typeof table === 'object' && table !== null ? /** @type {Table} */ (table) : fail(`${k} is not a table`);
    }, root);
  /** @param {Table} table @param {string[]} path @param {unknown} v */
  const assign = (table, path, v) => {
    descend(table, path.slice(0, -1))[/** @type {string} */ (path.at(-1))] = v;
  };
  /** @type {Table} */
  const root = {};
  let current = root;
  for (skip(true); i < text.length; skip(true)) {
    if (text.startsWith('[[', i)) {
      i += 2;
      const path = key();
      expect(']]');
      const parent = descend(root, path.slice(0, -1));
      const name = /** @type {string} */ (path.at(-1));
      if (!Array.isArray(parent[name])) parent[name] = [];
      current = {};
      /** @type {unknown[]} */ (parent[name]).push(current);
    } else if (text[i] === '[') {
      i++;
      const path = key();
      expect(']');
      current = descend(root, path);
    } else {
      const path = key();
      expect('=');
      skip(false);
      assign(current, path, value());
    }
    skip(false);
    if (i < text.length && text[i] !== '\n') fail('expected a new line');
  }
  return root;
}
