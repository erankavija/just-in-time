// Document lists: a container's Artifacts tab (one group per issue under it)
// and an issue's Documents. Roll-up chips filter by kind, groups (closed until
// opened) and folders collapse, and the order is by file type, issue creation, or first commit.

import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import htm from 'htm';
import { loadAddedAt } from '../shared/api.js';
import {
  DOC_SORTS, folderCounts, foldedKinds, foldEntries, kindCounts, rollup, sortEntries, sortGroups, toFiles, addedAt,
} from '../shared/doclist.js';
import { artifactsUnder } from '../shared/documents.js';
import { docKind } from './renderers.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */
/** @typedef {import('../shared/doclist.js').DocFile} DocFile */
/** @typedef {import('../shared/doclist.js').DocEntry} DocEntry */
/** @typedef {{params: Params, update: (p: Partial<Params>) => void, open: (issueId: string, path: string) => void}} ListProps */

/** History reads in flight at once. */
const PARALLEL = 6;
/** First-commit times by API origin and file key; a failed read is undated. */
const added = new Map();

/** First-commit times of `files`, read lazily while `on`; null until every one is known. @param {string} api @param {DocFile[]} files @param {boolean} on */
function useAddedDates(api, files, on) {
  const [, setDone] = useState(0);
  const key = (/** @type {DocFile} */ f) => `${api} ${f.key}`;
  useEffect(() => {
    if (!on) return;
    const todo = files.filter((f) => !added.has(key(f)));
    for (const f of todo) added.set(key(f), undefined);
    let next = 0;
    const read = () => {
      const f = todo[next++];
      if (!f) return;
      loadAddedAt(api, f.rec.id, f.doc.path)
        .catch(() => null)
        .then((t) => added.set(key(f), t))
        .then(() => setDone((n) => n + 1))
        .then(read);
    };
    Array.from({ length: PARALLEL }, read);
  }, [on, api, files.length]);
  const known = files.filter((f) => added.get(key(f)) !== undefined).length;
  return { known, dates: on && known === files.length ? new Map(files.map((f) => [f.key, added.get(key(f))])) : null };
}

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
  const { known, dates } = useAddedDates(params.api, all, sort === 'added');
  const files = params.dkind ? all.filter((f) => f.kind === params.dkind) : all;
  const kinds = kindCounts(all);
  const chip = (/** @type {string|null} */ kind, /** @type {string} */ label, /** @type {number} */ count) => html`<button type="button" key=${kind}
    class=${`chip${params.dkind === kind ? ' on' : ''}`} onClick=${() => update({ dkind: kind })}>${label} ${count}</button>`;
  /** @param {DocEntry[]} entries @param {boolean} [issue] Rows name their issue. */
  const rows = (entries, issue) => sortEntries(entries, dates).map((e) => html`<${Entry} key=${e.key} entry=${e} issue=${issue} dates=${dates} open=${open} />`);
  const grouped = sortGroups(groups.map(({ rec }) => ({ rec, files: files.filter((f) => f.rec.id === rec.id) })), sort).filter((g) => g.files.length);
  return html`<div class="doclist">
    <div class="tools">${kinds.length > 1 && html`<span class="kinds">${chip(null, 'All', all.length)}${kinds.map((k) => chip(k.kind, k.label, k.count))}</span>`}
      <label class="muted">Sort <select value=${sort} onChange=${(/** @type {Event} */ e) =>
        update({ dsort: /** @type {Params['dsort']} */ (/** @type {HTMLSelectElement} */ (e.target).value) })}>
        ${DOC_SORTS.filter(([s]) => !single || s !== 'created').map(([s, label]) => html`<option key=${s} value=${s}>${label}</option>`)}</select></label></div>
    ${sort === 'added' && !dates && html`<p class="muted loading">Reading document history: ${known} of ${all.length}</p>`}
    ${files.length === 0 && html`<p class="muted">No documents of this kind.</p>`}
    ${single || (sort === 'added' && dates) ? rows(foldEntries(files), !single)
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
      })}
  </div>`;
}

/** A file row, or a folder folded to its page or to its counts. @param {{entry: DocEntry, issue?: boolean, dates: Map<string, number|null>|null, open: ListProps['open']}} props */
function Entry({ entry, issue, dates, open }) {
  const { lead, folder, files } = entry;
  const rest = files.filter((f) => f !== lead);
  const when = dates && html`<span class="mono muted">${((t) => (t === null ? 'undated' : new Date(t).toISOString().slice(0, 16).replace('T', ' ')))(addedAt(entry, dates))}</span>`;
  const who = issue && html`<span class="mono muted">${entry.rec.short_id}</span>`;
  const file = (/** @type {DocFile} */ f, /** @type {string} */ name) => html`<${DocRow} key=${f.key} file=${f} name=${name} onOpen=${() => open(f.rec.id, f.doc.path)} />`;
  if (lead && rest.length === 0) return html`<div class="entry">${who}${file(lead, (lead.folder ?? '') + lead.name)}${when}</div>`;
  return html`<details class="entry folder"><summary><span class="fh">${who}${lead ? file(lead, (folder ?? '') + lead.name) : html`<span class="mono">${folder}</span>`}${when}</span>
    <span class="roll">${lead ? `+ ${foldedKinds(rest)}` : folderCounts(files)}</span></summary>
    ${rest.map((f) => file(f, f.name))}</details>`;
}

/** One document; a declared label names it before its path. @param {{file: DocFile, name: string, onOpen: () => void}} props */
export function DocRow({ file, name, onOpen }) {
  const { doc } = file;
  return html`<span class="docrow" onClick=${(/** @type {Event} */ e) => {
    e.preventDefault();
    onOpen();
  }}><span class="link">${doc.label || name}</span>
    <span class="mono muted">${[doc.doc_type, doc.label ? name : null].filter(Boolean).join(' · ')}</span></span>`;
}
