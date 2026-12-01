// Where a click on each kind of card leads, as changes to the URL state.

/** @typedef {import('./params.js').Params} Params */
/** @typedef {{id: string, short_id: string}} IssueRef */

/** @param {IssueRef} issue @returns {Partial<Params>} */
const issuePage = (issue) => ({ view: 'issue', id: issue.short_id, sel: null, path: null, frag: '', tab: null });

export const cardRoute = {
  /** A "Now" card opens the issue view. */
  now: issuePage,
  /** A dependency or dependent in a detail pane opens the issue view. */
  dependency: issuePage,
  /** A header search result opens the issue view. */
  search: issuePage,
  /** An issue card in the graph selects the issue beside the graph. @param {IssueRef} issue @returns {Partial<Params>} */
  graphIssue: (issue) => ({ sel: issue.id }),
  /** A group card expands or collapses its group. @param {string} key @param {Set<string>} expanded @returns {Partial<Params>} */
  group: (key, expanded) => {
    const next = new Set(expanded);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    return { expanded: next };
  },
  /** A frame's collapse removes its key and those of the frames it holds. @param {Set<string>} keys @param {Set<string>} expanded @returns {Partial<Params>} */
  collapse: (keys, expanded) => ({ expanded: new Set([...expanded].filter((k) => !keys.has(k))) }),
};

/**
 * The view a resolved reference opens; null for one that opens no view (an
 * anchor or an external URL).
 * @param {import('./api.js').Destination} to
 * @returns {Partial<import('./params.js').Params>|null}
 */
export function destinationRoute(to) {
  switch (to.kind) {
    case 'issue':
      return { view: 'issue', id: to.id, sel: null, path: null, frag: '' };
    case 'item':
      return { view: 'item', id: to.address, path: null, frag: '' };
    case 'document':
      return { view: 'doc', id: to.issue, path: to.path, frag: to.fragment, sel: null };
    case 'file':
      return { view: 'file', id: null, path: to.path, frag: to.fragment, sel: null };
    default:
      return null;
  }
}
