// Contrast of the colour tokens, computed from theme.css in both themes:
// text pairs at least 4.5:1, non-text marks (outlines, edges, bars, bands,
// chip and frame borders) at least 3:1 (WCAG 1.4.3, 1.4.11).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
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
