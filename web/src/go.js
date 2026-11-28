// In-app links: the link context markdown and labels resolve through, and
// links that carry their real URL, so a modified or middle click opens a new
// tab while a plain click routes in place.

import htm from 'htm';
import { createContext, h } from 'preact';
import { useContext } from 'preact/hooks';
import { destinationRoute } from '../shared/routes.js';

const html = htm.bind(h);

/**
 * @typedef {object} LinkEnv  Where references in markdown are written and how the viewer follows them.
 * @property {string|null} issue  The holding issue's id, preferred among the issues listing a document.
 * @property {string|null} document  The holding document's repository path; null for a description.
 * @property {(change: Partial<import('../shared/params.js').Params>) => void} go
 * @property {(change: Partial<import('../shared/params.js').Params>) => string} href
 * @property {(frag: string) => void} [select]  Selects a fragment of the holding document.
 * @property {string} api  API origin, whose server resolves the references.
 */
/** Links in markdown resolve through this; without it they open their raw href in a new tab. */
export const LinkContext = createContext(/** @type {LinkEnv|null} */ (null));

/** A click handler that runs `go` in place and leaves modified clicks to the browser. @param {() => void} go */
export const follow = (go) => (/** @type {MouseEvent} */ e) => {
  if (e.ctrlKey || e.metaKey || e.shiftKey || e.button) return;
  e.preventDefault();
  go();
};

/**
 * A link to where a reference leads; its children as they are without a link context.
 * @param {{to: import('../shared/api.js').Destination, children?: any}} props
 */
export function DestinationLink({ to, children }) {
  const env = useContext(LinkContext);
  if (to.kind === 'external') return html`<a class="mdlink" href=${to.href} target="_blank" rel="noopener noreferrer">${children}</a>`;
  if (to.kind === 'dangling') return html`<span class="mdlink dangling" title=${`No item at ${to.address}`}>${children}</span>`;
  if (!env) return children;
  const change = destinationRoute(to);
  const go = () => {
    if (change) env.go(change);
    else if (to.kind === 'anchor')
      env.select ? env.select(to.fragment) : document.getElementById(to.fragment)?.scrollIntoView({ block: 'start' });
  };
  return html`<a class="mdlink" href=${change ? env.href(change) : `#${to.kind === 'anchor' ? to.fragment : ''}`} onClick=${follow(go)}>${children}</a>`;
}

/**
 * A link to the view `to` changes to: its URL from the link context, followed
 * in place on a plain click.
 * @param {{to: Partial<import('../shared/params.js').Params>, class?: string, children?: any}} props
 */
export function Go({ to, class: cls = 'link', children }) {
  const env = useContext(LinkContext);
  if (!env) return children;
  return html`<a class=${cls} href=${env.href(to)} onClick=${follow(() => env.go(to))}>${children}</a>`;
}
