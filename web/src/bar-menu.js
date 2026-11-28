// The toolbar's overflow menu: the low-frequency controls (issue count, theme,
// Refresh) behind one button at the bar's right, so the bar stays one line.

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useRef } from 'preact/hooks';
import { ThemeToggle } from './theme-view.js';

const html = htm.bind(h);

/** @param {{count: number, refresh: () => void}} props */
export function BarMenu({ count, refresh }) {
  const root = useRef(/** @type {HTMLDetailsElement|null} */ (null));
  useEffect(() => {
    const outside = (/** @type {PointerEvent} */ e) => {
      if (root.current?.open && !root.current.contains(/** @type {Node} */ (e.target))) root.current.open = false;
    };
    document.addEventListener('pointerdown', outside);
    return () => document.removeEventListener('pointerdown', outside);
  }, []);
  return html`<details class="menu" ref=${root}><summary aria-label="More">⋯</summary>
    <div class="menu-pop">
      <span class="muted">${count} issues</span>
      <${ThemeToggle} />
      <button type="button" onClick=${() => {
        refresh();
        if (root.current) root.current.open = false;
      }}>Refresh</button>
    </div></details>`;
}
