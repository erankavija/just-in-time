// Issue search in the header: which issues a query finds, best first. Pure:
// every issue's graph node, and the ids the server found in a description.

import { isOpenState } from './model.js';

/** @typedef {import('./model.js').GraphNode} GraphNode */
/** @typedef {'id'|'title'|'description'} Where */
/** @typedef {{node: GraphNode, where: Where}} Hit */

/** Shortest query the search runs. */
export const MIN_QUERY = 2;

/** Rank of a hit's place, best first. */
const PLACE = { id: 0, title: 1, description: 2 };

/**
 * The issues `query` finds: an id it starts, a title holding it (case
 * blind), else a description the server matched (`described`). Best first:
 * by place, a title match at a word start before one inside a word, open
 * before closed, then short id.
 * @param {GraphNode[]} nodes  Every issue.
 * @param {string} query
 * @param {Set<string>} described  Ids of issues whose description matched.
 * @param {number} limit
 * @returns {Hit[]}
 */
export function findIssues(nodes, query, described, limit) {
  const q = query.trim().toLowerCase();
  if (q.length < MIN_QUERY) return [];
  /** @returns {{where: Where, word: boolean}|null} */
  const place = (/** @type {GraphNode} */ n) => {
    if (n.short_id.startsWith(q) || n.id.startsWith(q)) return { where: 'id', word: true };
    const title = n.label.toLowerCase();
    const at = title.indexOf(q);
    if (at >= 0) return { where: 'title', word: at === 0 || !/\w/.test(title[at - 1]) };
    return described.has(n.id) ? { where: 'description', word: false } : null;
  };
  return nodes
    .flatMap((node) => {
      const p = place(node);
      return p ? [{ node, ...p }] : [];
    })
    .sort(
      (a, b) =>
        PLACE[a.where] - PLACE[b.where] ||
        Number(b.word) - Number(a.word) ||
        Number(isOpenState(b.node.state)) - Number(isOpenState(a.node.state)) ||
        a.node.short_id.localeCompare(b.node.short_id),
    )
    .slice(0, limit)
    .map(({ node, where }) => ({ node, where }));
}
