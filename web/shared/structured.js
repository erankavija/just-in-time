// Structured documents (JSON, JSON Lines, TOML) as one value tree, addressed by
// path fragments such as `results/0/score`: object keys and array indexes from
// the root, joined by `/`, with `%` and `/` in a key percent-encoded.

import { parseToml } from './toml.js';

/** Children a branch draws before it is cut short. */
export const MAX_NODES = 2000;

/** One value per non-blank line; a line that does not parse fails the file. @param {string} text */
export const parseJsonl = (text) =>
  text
    .split('\n')
    .filter((line) => line.trim())
    .map((line) => JSON.parse(line));

/** Parsers by renderer name. */
export const PARSERS = /** @type {const} */ ({ json: JSON.parse, jsonl: parseJsonl, toml: parseToml });
/** @typedef {keyof typeof PARSERS} StructuredKind */

/**
 * The parsed value, or null when the text does not parse.
 * @param {StructuredKind} kind
 * @param {string} text
 * @returns {{value: unknown}|null}
 */
export function tryParse(kind, text) {
  try {
    return { value: PARSERS[kind](text) };
  } catch {
    return null;
  }
}

/** @param {string} key */
const encodeKey = (key) => key.replace(/%/g, '%25').replace(/\//g, '%2F');

/** The fragment of a child of `parent`. @param {string} parent @param {string|number} key */
export const childPath = (parent, key) => (parent ? `${parent}/` : '') + encodeKey(String(key));

/** Path segments of a fragment; null when one is not validly encoded. @param {string} fragment */
export function pathSegments(fragment) {
  try {
    return fragment.split('/').map(decodeURIComponent);
  } catch {
    return null;
  }
}

/** Whether `value` is an object or an array, which the tree folds. @param {unknown} value */
export const isBranch = (value) => typeof value === 'object' && value !== null;

/** Children of a branch as `[key, value]` pairs, in document order. @param {unknown} value */
export const children = (value) =>
  Array.isArray(value)
    ? value.map((v, i) => /** @type {[string, unknown]} */ ([String(i), v]))
    : Object.entries(isBranch(value) ? /** @type {object} */ (value) : {});

/**
 * Whether `fragment` names a node of `value`.
 * @param {unknown} value
 * @param {string} fragment
 */
export function resolves(value, fragment) {
  const segments = pathSegments(fragment);
  if (!segments) return false;
  /** @type {unknown} */
  let node = value;
  for (const key of segments) {
    if (!isBranch(node) || !Object.hasOwn(/** @type {object} */ (node), key)) return false;
    node = /** @type {Record<string, unknown>} */ (node)[key];
  }
  return true;
}

/** Whether `path` is `fragment` or one of its ancestors, so the tree opens it. @param {string} path @param {string} fragment */
export const onPath = (path, fragment) => !path || fragment === path || fragment.startsWith(`${path}/`);

/** A leaf as one line of text. @param {unknown} value */
export const leafText = (value) => (typeof value === 'string' ? JSON.stringify(value) : String(value));
