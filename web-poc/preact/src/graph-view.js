// Open-work graph with the selected issue's detail beside it (below it on a
// narrow screen). The graph itself is drawn by open-work-graph.js.

import { h } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import htm from 'htm';
import { DETAIL_WIDTH, issueDetail } from '../shared/container.js';
import { NARROW } from '../shared/params.js';
import { cardRoute } from '../shared/routes.js';
import { IssueDetail } from './issue-detail.js';
import { OpenWorkGraph } from './open-work-graph.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */

/**
 * @param {{view: import('../shared/openwork.js').OpenWorkView, snapshot: import('../shared/api.js').Snapshot,
 *   params: Params, update: (p: Partial<Params>) => void}} props
 */
export function GraphView({ view, snapshot, params, update }) {
  const detail = params.sel ? issueDetail(snapshot, params.sel) : null;
  const aside = useRef(/** @type {HTMLElement|null} */ (null));
  useEffect(() => {
    if (detail && innerWidth < NARROW) aside.current?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }, [params.sel]);
  return html`<div class="split" style=${{ '--aside': `${DETAIL_WIDTH}px` }}>
    <div class="main graph-main">
      <${OpenWorkGraph} view=${view} font=${params.font} selected=${params.sel}
        onToggle=${(/** @type {string} */ key) => update(cardRoute.group(key, params.expanded))}
        onCollapse=${(/** @type {Set<string>} */ keys) => update(cardRoute.collapse(keys, params.expanded))}
        onSelect=${(/** @type {{id: string, short_id: string}} */ issue) => update(cardRoute.graphIssue(issue))} />
    </div>
    ${detail && html`<aside class="detail" ref=${aside}>
      <div class="tools"><a class="link" href=${`?view=issue&id=${detail.rec.short_id}`} onClick=${(/** @type {Event} */ e) => {
        e.preventDefault();
        update(cardRoute.now(detail.rec));
      }}>Open the issue page</a><button type="button" onClick=${() => update({ sel: null })}>Close</button></div>
      <${IssueDetail} detail=${detail} update=${update} params=${params} />
    </aside>`}
  </div>`;
}
