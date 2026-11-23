// Copy-address control: copies `text` and says so for a moment. Without the
// Clipboard API (plain HTTP off localhost) it copies through a hidden field.

import { h } from 'preact';
import { useState } from 'preact/hooks';
import htm from 'htm';

const html = htm.bind(h);

/** @param {string} text */
async function copy(text) {
  if (navigator.clipboard && isSecureContext) return navigator.clipboard.writeText(text);
  const field = Object.assign(document.createElement('textarea'), { value: text });
  document.body.append(field);
  field.select();
  document.execCommand('copy');
  field.remove();
}

/** @param {{text: string, label?: string, class?: string}} props */
export function CopyButton({ text, label, class: cls = '' }) {
  const [done, setDone] = useState(false);
  const click = (/** @type {Event} */ e) => {
    e.stopPropagation();
    copy(text).then(() => {
      setDone(true);
      setTimeout(() => setDone(false), 1200);
    });
  };
  return html`<button type="button" class=${`copy ${cls}`} title=${`Copy ${text}`} onClick=${click}>${done ? 'copied' : (label ?? text)}</button>`;
}
