// Theme toggle: follow the system, or force light or dark. The choice is this
// viewer's: kept in localStorage when the browser allows, never in the URL,
// and applied as `data-theme` on the root, which theme.css reads.

import { h } from 'preact';
import { useState } from 'preact/hooks';
import htm from 'htm';

const html = htm.bind(h);
const KEY = 'jit-poc-theme';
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
