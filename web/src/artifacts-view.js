// Document lists: a container's Artifacts tab (one group per issue under it)
// and an issue's Documents. Roll-up chips filter by kind, groups (closed until
// opened) and folders collapse, and the order is by file type or issue creation.

import htm from 'htm';
import { h } from 'preact';
import {
  DOC_SORTS,
  foldEntries,
  foldedKinds,
  folderCounts,
  kindCounts,
  rollup,
  sortEntries,
  sortGroups,
  toFiles,
} from '../shared/doclist.js';
import { artifactsUnder } from '../shared/documents.js';
import { Go } from './go.js';
import { docKind } from './renderers.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {import('../shared/doclist.js').DocFile} DocFile */
/** @typedef {import('../shared/doclist.js').DocEntry} DocEntry */
/** @typedef {{params: Params, update: (p: Partial<Params>) => void, open: (issueId: string, path: string) => Partial<Params>}} ListProps  `open` is the view a document opens. */

/** @param {{snapshot: import('../shared/api.js').Snapshot, rootId: string} & ListProps} props */
export function Artifacts({ snapshot, rootId, ...props }) {
  const groups = artifactsUnder(snapshot, rootId);
  if (!groups.length) return html`<p class="muted">No documents in this container or under it.</p>`;
  return html`<div class="artifacts"><${DocList} groups=${groups} ...${props} /></div>`;
}

/** One list over `groups`; a single group shows its files without a group row. @param {{groups: {rec: import('../shared/time.js').IssueRecord, docs: import('../shared/documents.js').DocumentEntry[]}[]} & ListProps} props */
export function DocList({ groups, params, update, open }) {
  const all = toFiles(groups, docKind);
  const single = groups.length === 1;
  const sort = single && params.dsort === 'created' ? 'type' : params.dsort;
  const files = params.dkind ? all.filter((f) => f.kind === params.dkind) : all;
  const kinds = kindCounts(all);
  const chip = (
    /** @type {string|null} */ kind,
    /** @type {string} */ label,
    /** @type {number} */ count,
  ) => html`<button type="button" key=${kind}
    class=${`chip${params.dkind === kind ? ' on' : ''}`} onClick=${() => update({ dkind: kind })}>${label} ${count}</button>`;
  /** @param {DocEntry[]} entries @param {boolean} [issue] Rows name their issue. */
  const rows = (entries, issue) => sortEntries(entries).map((e) => html`<${Entry} key=${e.key} entry=${e} issue=${issue} open=${open} />`);
  const grouped = sortGroups(
    groups.map(({ rec }) => ({ rec, files: files.filter((f) => f.rec.id === rec.id) })),
    sort,
  ).filter((g) => g.files.length);
  return html`<div class="doclist">
    <div class="tools">${kinds.length > 1 && html`<span class="kinds">${chip(null, 'All', all.length)}${kinds.map((k) => chip(k.kind, k.label, k.count))}</span>`}
      <label class="muted">Sort <select value=${sort} onChange=${(/** @type {Event} */ e) =>
        update({ dsort: /** @type {Params['dsort']} */ (/** @type {HTMLSelectElement} */ (e.target).value) })}>
        ${DOC_SORTS.filter(([s]) => !single || s !== 'created').map(([s, label]) => html`<option key=${s} value=${s}>${label}</option>`)}</select></label></div>
    ${files.length === 0 && html`<p class="muted">No documents of this kind.</p>`}
    ${
      single
        ? rows(foldEntries(files))
        : grouped.map(({ rec, files: mine }) => {
            const opened = params.dtoggle.has(rec.short_id);
            const toggle = (/** @type {Event} */ e) => {
              if (/** @type {HTMLDetailsElement} */ (e.currentTarget).open === opened) return;
              const next = new Set(params.dtoggle);
              if (!next.delete(rec.short_id)) next.add(rec.short_id);
              update({ dtoggle: next });
            };
            return html`<details key=${rec.id} class="docgroup" open=${opened} onToggle=${toggle}>
          <summary><span class="gh"><span class="mono">${rec.short_id}</span> ${rec.title}</span>
            <span class="roll">${mine.length} file${mine.length === 1 ? '' : 's'} · ${rollup(mine)}</span></summary>
          ${opened && rows(foldEntries(mine))}</details>`;
          })
    }
  </div>`;
}

/** A file row, or a folder folded to its page or to its counts. @param {{entry: DocEntry, issue?: boolean, open: ListProps['open']}} props */
function Entry({ entry, issue, open }) {
  const { lead, folder, files } = entry;
  const rest = files.filter((f) => f !== lead);
  const who = issue && html`<span class="mono muted">${entry.rec.short_id}</span>`;
  const file = (/** @type {DocFile} */ f, /** @type {string} */ name) =>
    html`<${DocRow} key=${f.key} file=${f} name=${name} to=${open(f.rec.id, f.doc.path)} />`;
  if (lead && rest.length === 0) return html`<div class="entry">${who}${file(lead, (lead.folder ?? '') + lead.name)}</div>`;
  return html`<details class="entry folder"><summary><span class="fh">${who}${lead ? file(lead, (folder ?? '') + lead.name) : html`<span class="mono">${folder}</span>`}</span>
    <span class="roll">${lead ? `+ ${foldedKinds(rest)}` : folderCounts(files)}</span></summary>
    ${rest.map((f) => file(f, f.name))}</details>`;
}

/** One document; a declared label names it before its path. @param {{file: DocFile, name: string, to: Partial<Params>}} props */
export function DocRow({ file, name, to }) {
  const { doc } = file;
  return html`<span class="docrow"><${Go} to=${to}>${doc.label || name}<//>
    <span class="mono muted">${[doc.doc_type, doc.label ? name : null].filter(Boolean).join(' · ')}</span></span>`;
}
