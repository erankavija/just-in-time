// Theme toggle: follow the system, or force light or dark. The choice is this
// viewer's: kept in localStorage when the browser allows, never in the URL,
// and applied as `data-theme` on the root, which theme.css reads.

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';

const html = htm.bind(h);
const KEY = 'jit-theme';
const CHOICES = ['system', 'light', 'dark'];

/** The stored choice, or `system` when there is none or storage is unavailable. */
function stored() {
  try {
    const choice = localStorage.getItem(KEY);
    return choice && CHOICES.includes(choice) ? choice : 'system';
  } catch {
    return 'system';
  }
}

/** @param {string} choice */
function apply(choice) {
  if (choice === 'system') delete document.documentElement.dataset.theme;
  else document.documentElement.dataset.theme = choice;
}

if (typeof document !== 'undefined') apply(stored());

/** The size the length token `name` resolves to, in px, as the page's style sheets set it. @param {string} name */
export function tokenPx(name) {
  const probe = document.createElement('div');
  probe.style.cssText = `position:absolute;visibility:hidden;width:var(${name})`;
  document.body.append(probe);
  const px = probe.getBoundingClientRect().width;
  probe.remove();
  return px;
}

/** Whether the page shows the dark theme: an explicit choice, else the system's. */
const dark = () => {
  const chosen = document.documentElement.getAttribute('data-theme');
  return chosen ? chosen === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
};

/** The page's theme, kept current as the choice or the system preference changes. */
export function useDark() {
  const [isDark, setDark] = useState(() => typeof document !== 'undefined' && dark());
  useEffect(() => {
    const update = () => setDark(dark());
    const observer = new MutationObserver(update);
    observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
    const media = matchMedia('(prefers-color-scheme: dark)');
    media.addEventListener('change', update);
    return () => {
      observer.disconnect();
      media.removeEventListener('change', update);
    };
  }, []);
  return isDark;
}

export function ThemeToggle() {
  const [choice, setChoice] = useState(stored);
  const choose = (/** @type {Event} */ e) => {
    const next = /** @type {HTMLSelectElement} */ (e.target).value;
    setChoice(next);
    apply(next);
    try {
      localStorage.setItem(KEY, next);
    } catch {
      // The choice holds for this page only.
    }
  };
  return html`<select aria-label="Theme" onChange=${choose}>
    ${CHOICES.map((c) => html`<option key=${c} value=${c} selected=${c === choice}>${c === 'system' ? 'System theme' : `${c[0].toUpperCase()}${c.slice(1)} theme`}</option>`)}</select>`;
}
