// The Feed's filters: event types as toggle chips, issue, container, gate,
// and actor, each written to the URL as it changes. Inline on a wide screen;
// below NARROW, one bar ("Filters · N" and the match count) opens them as a
// panel that closes on Done or a tap outside it.

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useRef, useState } from 'preact/hooks';
import { feedChanged, feedReset, typeLabel, typeTone } from '../shared/feed.js';
import { FEED_HIDDEN } from '../shared/params.js';

const html = htm.bind(h);

/** @typedef {import('../shared/params.js').Params} Params */

/**
 * @param {{params: Params, update: (p: Partial<Params>) => void, status: string,
 *   choices: {types: string[], gates: string[], actors: string[]}, containers: import('../shared/model.js').GraphNode[]}} props
 */
export function FeedFilters({ params, update, choices, containers, status }) {
  const [open, setOpen] = useState(false);
  const root = useRef(/** @type {HTMLDivElement|null} */ (null));
  useEffect(() => {
    if (!open) return;
    const outside = (/** @type {PointerEvent} */ e) => root.current?.contains(/** @type {Node} */ (e.target)) || setOpen(false);
    const onKey = (/** @type {KeyboardEvent} */ e) => e.key === 'Escape' && setOpen(false);
    document.addEventListener('pointerdown', outside);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('pointerdown', outside);
      document.removeEventListener('keydown', onKey);
    };
  }, [open]);
  // Every filter and the depth back to where the Feed starts.
  const reset = feedChanged(params) && html`<button type="button" class="reset" onClick=${() => update(feedReset())}>Reset</button>`;
  const active =
    [params.eissue, params.econt, params.egate, params.eactor].filter(Boolean).length +
    ([...params.ehide].join(',') !== FEED_HIDDEN ? 1 : 0);
  /** @param {'egate'|'eactor'|'econt'} key @param {[string, string][]} options @param {string} all */
  const pick = (
    key,
    options,
    all,
  ) => html`<select aria-label=${all} onChange=${(/** @type {Event} */ e) => update({ [key]: /** @type {HTMLSelectElement} */ (e.target).value || null })}>
      <option value="" selected=${!params[key]}>${all}</option>
      ${options.map(([v, label]) => html`<option key=${v} value=${v} selected=${params[key] === v}>${label}</option>`)}</select>`;
  const toggle = (/** @type {string} */ type) => {
    const hide = new Set(params.ehide);
    hide.has(type) ? hide.delete(type) : hide.add(type);
    update({ ehide: hide });
  };
  return html`<div class=${`filters${open ? ' open' : ''}`} ref=${root}>
    <div class="fbar"><button type="button" aria-expanded=${open} onClick=${() => setOpen(!open)}>Filters${active ? ` · ${active}` : ''}</button>
      <span class="muted">${status}</span>${reset}</div>
    <div class="fctl tools">
      <details class="types"><summary>Types · ${choices.types.filter((t) => !params.ehide.has(t)).length}/${choices.types.length}</summary>
        <div class="types-pop">
          <div class="chips">${choices.types.map(
            (t) => html`<button type="button" key=${t} class=${`mark ${typeTone(t)}${params.ehide.has(t) ? ' off' : ''}`}
            aria-pressed=${!params.ehide.has(t)} onClick=${() => toggle(t)}>${typeLabel(t)}</button>`,
          )}</div>
          <div class="shortcuts"><button type="button" onClick=${() => update({ ehide: new Set() })}>All</button>
            <button type="button" onClick=${() => update({ ehide: new Set(choices.types) })}>None</button>
            <button type="button" onClick=${() => update({ ehide: new Set([FEED_HIDDEN]) })}>Default</button></div>
        </div></details>
      <input class="search" type="search" placeholder="Issue id" value=${params.eissue ?? ''} aria-label="Issue id"
        onChange=${(/** @type {Event} */ e) => update({ eissue: /** @type {HTMLInputElement} */ (e.target).value.trim() || null })} />
      ${pick(
        'econt',
        containers.map((c) => [c.short_id, `${c.short_id} ${c.type ?? ''} · ${c.label}`]),
        'All containers',
      )}
      ${pick(
        'egate',
        choices.gates.map((g) => [g, g]),
        'All gates',
      )}${pick(
        'eactor',
        choices.actors.map((a) => [a, a]),
        'All actors',
      )}
      <span class="muted status">${status}</span>${reset}
      <button type="button" class="done" onClick=${() => setOpen(false)}>Done</button>
    </div>
  </div>`;
}
