// The header's issue search: a box ("/" focuses it) whose list finds issues
// by id and title at once, then by description when the server answers.

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { loadAllNodes, ORIGIN, searchIssueIds } from '../shared/api.js';
import { cardRoute } from '../shared/routes.js';
import { findIssues, MIN_QUERY } from '../shared/search.js';
import { styleOf } from '../shared/states.js';
import { Go } from './go.js';
import { failed, loaded, useLoad } from './load.js';
import { StateChip } from './state-view.js';

const html = htm.bind(h);

/** Results listed; pause after typing before a query runs, ms. */
const LIMIT = 20;
const SETTLE = 200;

/**
 * Where the list drops, under the box in viewport terms: it is fixed, so the
 * header strip, which scrolls sideways on a narrow screen, does not clip it.
 * @param {HTMLElement|null} box
 */
const dropAt = (box) => {
  const r = box?.getBoundingClientRect();
  return r ? { '--drop-top': `${r.bottom}px`, '--drop-left': `${r.left}px` } : {};
};

/** @param {{update: (p: Partial<import('../shared/params.js').Params>) => void}} props */
export function IssueSearch({ update }) {
  const [text, setText] = useState('');
  const [query, setQuery] = useState('');
  const [open, setOpen] = useState(false);
  const [at, setAt] = useState(0);
  const input = useRef(/** @type {HTMLInputElement|null} */ (null));
  useEffect(() => {
    const t = setTimeout(() => {
      setQuery(text.trim());
      setAt(0);
    }, SETTLE);
    return () => clearTimeout(t);
  }, [text]);
  useEffect(() => {
    const focus = (/** @type {KeyboardEvent} */ e) => {
      const typing = /^(INPUT|TEXTAREA|SELECT)$/.test(document.activeElement?.tagName ?? '');
      if (e.key !== '/' || typing || e.ctrlKey || e.metaKey || e.altKey) return;
      e.preventDefault();
      input.current?.focus();
    };
    addEventListener('keydown', focus);
    return () => removeEventListener('keydown', focus);
  }, []);
  const active = open && query.length >= MIN_QUERY;
  const all = useLoad(active ? `search-nodes ${ORIGIN}` : null, () => loadAllNodes(ORIGIN));
  const described = useLoad(active ? `search ${ORIGIN} ${query}` : null, () => searchIssueIds(ORIGIN, query));
  const nodes = loaded(all)?.nodes;
  const hits = nodes ? findIssues(nodes, query, loaded(described) ?? new Set(), LIMIT) : [];
  const close = () => {
    setOpen(false);
    setText('');
    setQuery('');
    input.current?.blur();
  };
  const key = (/** @type {KeyboardEvent} */ e) => {
    if (e.key === 'Escape') close();
    else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      setAt((i) => Math.max(0, Math.min(hits.length - 1, i + (e.key === 'ArrowDown' ? 1 : -1))));
    } else if (e.key === 'Enter' && hits[at]) {
      update(cardRoute.search(hits[at].node));
      close();
    }
  };
  const status = failed(all)
    ? `Could not load the issues: ${all.error}`
    : !nodes
      ? 'Loading…'
      : described === undefined
        ? hits.length
          ? 'Searching descriptions…'
          : 'Searching…'
        : failed(described)
          ? 'Descriptions could not be searched.'
          : hits.length
            ? null
            : 'No issue matches.';
  return html`<div class="isearch" onFocusOut=${(/** @type {FocusEvent} */ e) => {
    if (!(/** @type {HTMLElement} */ (e.currentTarget).contains(/** @type {Node|null} */ (e.relatedTarget)))) setOpen(false);
  }}>
    <input ref=${input} type="search" placeholder="Search issues  /" aria-label="Search issues" value=${text}
      onInput=${(/** @type {Event} */ e) => {
        setText(/** @type {HTMLInputElement} */ (e.target).value);
        setOpen(true);
      }}
      onFocus=${() => setOpen(true)} onKeyDown=${key} />
    ${
      active &&
      html`<div class="isearch-pop" role="listbox" aria-label="Matching issues" style=${dropAt(input.current)}
        onPointerDown=${(/** @type {PointerEvent} */ e) => e.preventDefault()}>
      ${hits.map(
        (hit, i) => html`<div key=${hit.node.id} role="option" aria-selected=${i === at} class=${i === at ? 'on' : ''}
          onMouseEnter=${() => setAt(i)} onClick=${close}>
          <${Go} to=${cardRoute.search(hit.node)} class="hit">
            <${StateChip} style=${styleOf(hit.node.state, hit.node.blocked)} />
            <span class="mono hsid">${hit.node.short_id}</span>
            <span class="htitle">${hit.node.label}</span>
            ${hit.where === 'description' && html`<span class="muted where">in description</span>`}
          <//>
        </div>`,
      )}
      ${status && html`<div class="muted status">${status}</div>`}
    </div>`
    }
  </div>`;
}
