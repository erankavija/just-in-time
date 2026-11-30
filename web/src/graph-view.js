// Open-work graph with the selected issue's detail beside it (below it on a
// narrow screen). The graph itself is drawn by open-work-graph.js.

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { ORIGIN } from '../shared/api.js';
import { DETAIL_WIDTH } from '../shared/container.js';
import { NARROW } from '../shared/params.js';
import { cardRoute } from '../shared/routes.js';
import { Go } from './go.js';
import { IssueDetail, useIssueDetail } from './issue-detail.js';
import { OpenWorkGraph } from './open-work-graph.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */

/**
 * @param {{view: import('../shared/openwork.js').OpenWorkView, params: Params, update: (p: Partial<Params>) => void}} props
 */
export function GraphView({ view, params, update }) {
  const detail = useIssueDetail(ORIGIN, params.sel);
  const aside = useRef(/** @type {HTMLElement|null} */ (null));
  const main = useRef(/** @type {HTMLElement|null} */ (null));
  // The pane narrows the graph's viewport on a wide screen, so keep the picked card in it.
  useEffect(() => {
    if (!detail) return;
    if (innerWidth < NARROW) aside.current?.scrollIntoView({ behavior: 'smooth', block: 'start' });
    else main.current?.querySelector('.picked')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }, [params.sel, Boolean(detail)]);
  return html`<div class="split" style=${{ '--aside': `${DETAIL_WIDTH}px` }}>
    <div class="main graph-main" ref=${main}>
      <${OpenWorkGraph} view=${view} selected=${params.sel}
        onToggle=${(/** @type {string} */ key) => update(cardRoute.group(key, params.expanded))}
        onCollapse=${(/** @type {Set<string>} */ keys) => update(cardRoute.collapse(keys, params.expanded))}
        onSelect=${(/** @type {{id: string, short_id: string}} */ issue) => update(cardRoute.graphIssue(issue))} />
    </div>
    ${
      detail &&
      html`<aside class="detail" ref=${aside}>
      <div class="tools"><${Go} to=${cardRoute.now(detail.rec)}>Open the issue page<//><button type="button" onClick=${() => update({ sel: null })}>Close</button></div>
      <${IssueDetail} detail=${detail} update=${update} params=${params} />
    </aside>`
    }
  </div>`;
}
