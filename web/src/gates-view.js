// Gates section of the issue detail: one expandable row per required gate.
// The issue's gate runs are read through the shared loader when a row is first
// opened, keyed by issue. Run output is rendered as text nodes, never as HTML.

import htm from 'htm';
import { h } from 'preact';
import { useState } from 'preact/hooks';
import { loadGateRuns } from '../shared/api.js';
import { gateRows, latestRun } from '../shared/gates.js';
import { formatTime } from '../shared/time.js';
import { failed, useLoad } from './load.js';

const html = htm.bind(h);

/** @typedef {import('../shared/gates.js').GateRun} GateRun */

/** @param {{rec: import('../shared/time.js').IssueRecord, api: string}} props */
export function Gates({ rec, api }) {
  // The issue whose runs were asked for; another issue's rows start closed.
  const [opened, setOpened] = useState(/** @type {string|null} */ (null));
  const read = useLoad(opened === rec.id ? `gate-runs ${api} ${rec.id}` : null, () => loadGateRuns(api, rec.id));
  const runs = opened === rec.id ? (read ?? 'loading') : null;
  const rows = gateRows(rec);
  if (!rows.length) return null;
  const load = () => setOpened(rec.id);
  /** @param {string} key */
  const run = (key) => {
    if (runs === null || runs === 'loading') return html`<div class="muted">Loading…</div>`;
    if (failed(runs)) return html`<div class="muted">Could not load the gate runs: ${runs.error}</div>`;
    const r = latestRun(runs, key);
    if (!r) return html`<div class="muted">No run recorded.</div>`;
    return html`<div class="gate-run">
      <div><span class=${`gs gs-${r.status}`}>${r.status}</span>${r.exitCode !== null && ` · exit ${r.exitCode}`}
        ${r.at && ` · ${formatTime(r.at)}`}${r.duration && ` · ${r.duration}`}${r.by && ` · ${r.by}`}</div>
      ${r.note && html`<div class="note">${r.note}</div>`}
      ${r.tail && html`<details class="out"><summary>stderr, last lines</summary><pre class="gate-out">${r.tail}</pre></details>`}
      ${
        (r.stdout || r.stderr) &&
        html`<details class="out"><summary>Show output</summary>
        ${r.stdout && html`<div class="muted">stdout</div><pre class="gate-out">${r.stdout}</pre>`}
        ${r.stderr && html`<div class="muted">stderr</div><pre class="gate-out">${r.stderr}</pre>`}</details>`
      }
    </div>`;
  };
  return html`<h4>Gates · ${rows.length}</h4>
    ${rows.map(
      (g) => html`<details key=${g.key} class="gate-row"
      onToggle=${(/** @type {Event} */ e) => /** @type {HTMLDetailsElement} */ (e.currentTarget).open && load()}>
      <summary><span class="mono">${g.key}</span><span class=${`gs gs-${g.status}`}>${g.status}</span>
        <span class="muted">${g.at ? formatTime(g.at) : '—'}</span></summary>
      ${run(g.key)}
    </details>`,
    )}`;
}
