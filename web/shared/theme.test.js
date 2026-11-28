// Contrast of the colour tokens, computed from theme.css in both themes:
// text pairs at least 4.5:1, non-text marks (outlines, edges, bars, bands,
// chip and frame borders) at least 3:1 (WCAG 1.4.3, 1.4.11).
// Outside theme.css, no stylesheet or component writes a colour, font family,
// font size, spacing or radius except through a token.
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

const css = (/** @type {string} */ name) => readFileSync(new URL(name, import.meta.url), 'utf8');
const theme = css('theme.css');

/** The `--token: value` declarations of the block opened by `selector`. @param {string} selector */
function tokens(selector) {
  const start = theme.indexOf(`${selector} {`);
  assert.ok(start >= 0, selector);
  const body = theme.slice(start + selector.length + 2, theme.indexOf('}', start));
  return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2].trim()]));
}
const THEMES = { dark: tokens(':root'), light: tokens(':root[data-theme="light"]') };

/** sRGB channels and alpha of `#rrggbb` or `rgb(r g b / a%)`. @param {string} value */
function rgba(value) {
  const hex = /^#([0-9a-f]{6})$/i.exec(value);
  if (hex) return { rgb: [0, 2, 4].map((i) => parseInt(hex[1].slice(i, i + 2), 16)), a: 1 };
  const fn = /^rgb\((\d+) (\d+) (\d+) \/ (\d+)%\)$/.exec(value);
  assert.ok(fn, `unparsed colour ${value}`);
  return { rgb: fn.slice(1, 4).map(Number), a: Number(fn[4]) / 100 };
}
const mix = (/** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number} */ p) => a.map((v, i) => v * p + b[i] * (1 - p));
const lum = (/** @type {number[]} */ rgb) => {
  const [r, g, b] = rgb.map((c) => (c / 255 <= 0.03928 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
const ratio = (/** @type {number[]} */ a, /** @type {number[]} */ b) => {
  const [x, y] = [lum(a), lum(b)].sort((m, n) => n - m);
  return (x + 0.05) / (y + 0.05);
};

const TEXT = ['text', 'text-2', 'muted', 'accent', 'ready', 'progress', 'gated', 'blocked', 'backlog', 'tv-string', 'tv-number', 'tv-bool'];
const SURFACES = ['bg', 'panel', 'card', 'group-bg', 'hover'];
const MARKS = ['border', 'edge', 'ready', 'progress', 'gated', 'blocked', 'backlog', 'accent'];
const LEVELS = ['lv0', 'lv1', 'lv2', 'lv3', 'lv4', 'lvleaf'];

test('test_theme_light_blocks_for_the_system_preference_and_the_explicit_choice_are_equal', () => {
  assert.deepEqual(tokens(':root:not([data-theme="dark"])'), THEMES.light);
  assert.deepEqual(Object.keys(THEMES.light).sort(), Object.keys(THEMES.dark).sort());
});

test('test_theme_stylesheets_name_every_colour_by_token', () => {
  for (const name of ['style.css', 'detail.css', 'levels.css']) {
    assert.deepEqual(css(name).match(/#[0-9a-f]{3,8}\b|rgba?\(/gi) ?? [], [], name);
  }
});

/** Properties whose every value must come from a token. */
const TOKENIZED = /^(font|font-size|font-family|letter-spacing|padding|margin|gap|row-gap|column-gap|border-radius)(-[a-z-]+)?$/;
/** A length written as a number with a unit, or a font family named in place. */
const LITERAL = /(?<![\w-])\d+(\.\d+)?(px|em|rem|pt)\b|["']|\b(sans-serif|serif|monospace|system-ui|ui-monospace)\b/;

const STYLESHEETS = ['style.css', 'detail.css', 'levels.css'];
/** Every `property: value` declaration of the stylesheets, custom properties included. */
const declarations = STYLESHEETS.flatMap((name) =>
  [...css(name).matchAll(/(?<![\w-])(-?-?[a-z][a-z0-9-]*)\s*:\s*([^;{}]+)/g)].map(([decl, prop, value]) => ({
    name,
    decl: decl.trim(),
    prop,
    value,
  })),
);
/** Custom properties, other than the theme's tokens, that a tokenized declaration reads. */
const TOKENIZED_VARIABLES = new Set(
  declarations
    .filter((d) => TOKENIZED.test(d.prop))
    .flatMap((d) => [...d.value.matchAll(/var\((--[\w-]+)/g)].map((m) => m[1]))
    .filter((v) => !(v.slice(2) in THEMES.dark) && !theme.includes(`${v}:`)),
);

test('test_theme_stylesheets_take_every_font_spacing_and_radius_from_a_token', () => {
  const literals = declarations
    .filter((d) => TOKENIZED.test(d.prop) || TOKENIZED_VARIABLES.has(d.prop))
    .filter((d) => LITERAL.test(d.value.replace(/var\([^)]*\)/g, '')))
    .map((d) => `${d.name}: ${d.decl}`);
  assert.deepEqual(literals, []);
});

/** The object literal of every `style=${{ … }}` attribute in `source`, nested braces included. @param {string} source */
function inlineStyles(source) {
  return [...source.matchAll(/style=\$\{\{/g)].map((m) => {
    const start = (m.index ?? 0) + m[0].length;
    let depth = 2;
    let at = start;
    for (; at < source.length && depth > 0; at++) depth += source[at] === '{' ? 1 : source[at] === '}' ? -1 : 0;
    return source.slice(start, at);
  });
}

test('test_components_write_no_colour_font_spacing_or_radius_literal_in_inline_styles', () => {
  const dir = new URL('../src/', import.meta.url);
  const key =
    /\b(color|background\w*|border\w*Color|fill|stroke|font\w*|letterSpacing|margin\w*|padding\w*|gap|rowGap|columnGap|border\w*Radius)\s*:\s*(['"`])/;
  // A custom property that a tokenized declaration reads, set to a length or a name in place.
  const variable = new RegExp(`'(${[...TOKENIZED_VARIABLES].join('|') || '(?!)'})'\\s*:\\s*['"\`]`);
  for (const file of readdirSync(dir).filter((f) => f.endsWith('.js'))) {
    const source = readFileSync(new URL(file, dir), 'utf8');
    const styles = inlineStyles(source);
    assert.deepEqual(
      styles.filter((style) => key.test(style) || variable.test(style)),
      [],
      file,
    );
    assert.deepEqual(source.match(/style="[^"]*"/g) ?? [], [], `${file}: a literal style attribute`);
    assert.deepEqual(source.match(/#[0-9a-f]{6}\b|rgba?\(/gi) ?? [], [], `${file}: a colour literal`);
  }
});

for (const [name, t] of Object.entries(THEMES)) {
  test(`test_theme_${name}_tokens_meet_text_and_non_text_contrast`, () => {
    const c = (/** @type {string} */ k) => rgba(t[k]).rgb;
    const over = (/** @type {string} */ k, /** @type {number[]} */ base) => {
      const { rgb, a } = rgba(t[k]);
      return mix(rgb, base, a);
    };
    const pct = (/** @type {string} */ k) => parseFloat(t[k]) / 100;
    /** @type {string[]} */
    const low = [];
    const need = (/** @type {string} */ what, /** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number} */ min) => {
      if (ratio(a, b) < min) low.push(`${what} ${ratio(a, b).toFixed(2)} < ${min}`);
    };
    for (const fg of TEXT) for (const bg of SURFACES) need(`${fg} on ${bg}`, c(fg), c(bg), 4.5);
    for (const bg of ['hit', 'hit-strong', 'window-bg', 'frame-bg']) need(`text on ${bg}`, c('text'), over(bg, c('card')), 4.5);
    need('text on label-bg', c('text'), over('label-bg', c('hist')), 4.5);
    for (const bar of ['hist', 'open']) need(`bar-text on ${bar}`, c('bar-text'), c(bar), 4.5);
    for (const mark of MARKS) for (const bg of ['bg', 'card', 'panel', 'group-bg']) need(`${mark} on ${bg}`, c(mark), c(bg), 3);
    for (const mark of ['hist', 'open', 'span', 'span-open']) need(`${mark} on bg`, c(mark), c('bg'), 3);
    for (const lv of LEVELS) {
      need(`${lv} band`, c(lv), c('card'), 3);
      need(`text on ${lv} chip`, c('text'), mix(c(lv), c('card'), 0.22), 4.5);
      need(`${lv} chip border`, mix(c(lv), c('card'), pct('lv-border')), c('card'), 3);
      need(`${lv} frame border`, mix(c(lv), c('bg'), pct('lv-frame')), c('bg'), 3);
    }
    assert.deepEqual(low, []);
  });
}

test('test_theme_tokens_sit_in_a_layer_that_the_repository_theme_linked_after_them_overrides', () => {
  const code = theme.replace(/\/\*[\s\S]*?\*\//g, '').trim();
  assert.ok(code.startsWith('@layer jit-tokens {') && code.endsWith('}'), 'every token inside the jit-tokens layer');
  const page = readFileSync(new URL('../index.html', import.meta.url), 'utf8');
  const repository = page.indexOf('href="api/theme.css"');
  assert.ok(repository > 0, 'the page links the repository theme');
  for (const name of ['theme.css', 'style.css', 'detail.css', 'levels.css']) assert.ok(page.indexOf(`shared/${name}`) < repository, name);
});

test('test_theme_tokens_are_exactly_those_the_web_ui_guide_lists', () => {
  const guide = readFileSync(new URL('../../docs/how-to/web-ui.md', import.meta.url), 'utf8');
  const listed = [...guide.matchAll(/^\| `--([\w-]+)` \|/gm)].map((m) => m[1]).sort();
  const declared = [...new Set([...theme.matchAll(/--([\w-]+):/g)].map((m) => m[1]))].sort();
  assert.deepEqual(listed, declared);
});
