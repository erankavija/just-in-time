import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { legendOf, STATE_STYLES, styleOf } from './states.js';

const css = readFileSync(new URL('states.css', import.meta.url), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
const theme = readFileSync(new URL('theme.css', import.meta.url), 'utf8');
const KEYS = STATE_STYLES.map((s) => s.key);

/** The declarations of every rule whose selector names `selector` exactly, in source order. @param {string} selector */
const declarationsOf = (selector) =>
  [...css.matchAll(/([^{}]+)\{([^}]*)\}/g)]
    .filter(([, sel]) => sel.split(',').some((s) => s.trim() === selector))
    .map(([, , body]) => body.replace(/\s+/g, ' ').trim())
    .join(' ');

test('test_styleOf_calls_only_a_not_started_issue_with_unmet_dependencies_blocked', () => {
  assert.equal(styleOf('ready', true), 'blocked');
  assert.equal(styleOf('backlog', true), 'blocked');
  for (const state of ['in_progress', 'gated', 'done', 'rejected', 'archived']) assert.equal(styleOf(state, true), state);
  for (const state of ['ready', 'backlog', 'in_progress', 'gated', 'done', 'rejected', 'archived'])
    assert.equal(styleOf(state, false), state);
});

test('test_legendOf_lists_each_present_style_once_in_legend_order_and_nothing_else', () => {
  assert.deepEqual(
    legendOf(['done', 'ready', 'done', 'blocked']).map((s) => s.key),
    KEYS.filter((k) => ['ready', 'blocked', 'done'].includes(k)),
  );
  assert.deepEqual(legendOf([]), []);
});

test('test_every_state_style_takes_its_colour_from_a_theme_token', () => {
  for (const key of KEYS) {
    const token = declarationsOf(`.st-${key}`).match(/--st:\s*var\((--[\w-]+)\)/)?.[1];
    assert.ok(token && theme.includes(`${token}:`), `${key}: ${token}`);
  }
  assert.equal(new Set(KEYS.map((key) => declarationsOf(`.st-${key}`))).size, KEYS.length, 'one colour per style');
});

test('test_every_state_style_has_a_non_colour_cue_no_other_style_shares_on_bars_and_chips', () => {
  for (const shape of ['.bar-i', '.stchip']) {
    const cues = KEYS.map((key) =>
      [declarationsOf(`.st-${key}`).replace(/--st:[^;]*;/, ''), declarationsOf(`${shape}.st-${key}`)]
        .join(' ')
        .replace(/var\(--st\)|color-mix\([^)]*\)/g, ''),
    );
    assert.equal(new Set(cues).size, KEYS.length, `${shape}: ${JSON.stringify(cues)}`);
  }
});

test('test_never_ready_markers_carry_their_states_outline_so_backlog_and_blocked_differ_without_colour', () => {
  assert.match(declarationsOf('.unready'), /outline: var\(--outline-width\) var\(--outline-style\)/);
  const outline = (/** @type {string} */ key) => declarationsOf(`.st-${key}`).replace(/--st:[^;]*;/, '');
  assert.notEqual(outline('backlog'), outline('blocked'));
});

test('test_a_selected_bar_rings_outside_it_so_a_states_inner_outline_stays', () => {
  const style = readFileSync(new URL('style.css', import.meta.url), 'utf8');
  const selected = style.match(/\.bar-i\.sel \{([^}]*)\}/)?.[1] ?? '';
  assert.match(selected, /box-shadow/);
  assert.doesNotMatch(selected, /outline/);
  assert.match(css, /\.bar-i:is\([^)]*\) \{ outline:/);
});

test('test_a_rejected_bars_label_never_covers_its_strike', () => {
  assert.doesNotMatch(css, /\.bar-i\.st-rejected \.lbl \{[^}]*background/);
  assert.match(declarationsOf('.bar-i.st-rejected'), /linear-gradient\(var\(--on-state\), var\(--on-state\)\) center \/ 100% 2px/);
});
