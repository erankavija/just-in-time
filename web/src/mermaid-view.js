// Mermaid diagrams: a ```mermaid block drawn as SVG. Mermaid is an on-demand
// renderer: its module loads the first time a page shows a diagram. It runs
// at the strict security level with HTML labels off, so a diagram's text is
// escaped and click handlers never bind; the theme follows the page's. A
// diagram that does not render shows its source with a notice.

import htm from 'htm';
import { h } from 'preact';
import { useEffect, useState } from 'preact/hooks';

const html = htm.bind(h);

/** @type {Promise<any>|null} */
let loading = null;
let drawn = 0;

/** Whether the page shows the dark theme: an explicit choice, else the system's. */
const dark = () => {
  const chosen = document.documentElement.getAttribute('data-theme');
  return chosen ? chosen === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
};

/** The page's theme, kept current as the choice or the system preference changes. */
function useDark() {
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

/**
 * The notice above a diagram that did not render. Mermaid reports a type it
 * does not detect, including the types the build leaves out, as an
 * `UnknownDiagramError`.
 * @param {unknown} error
 */
export const failureNotice = (error) =>
  error instanceof Error && error.name === 'UnknownDiagramError'
    ? 'This diagram type is not included in this UI.'
    : `This diagram did not render: ${error instanceof Error ? error.message : String(error)}`;

/** @param {{source: string}} props */
export function MermaidDiagram({ source }) {
  const isDark = useDark();
  const [state, setState] = useState(/** @type {{svg?: string, error?: string}} */ ({}));
  useEffect(() => {
    let live = true;
    loading ??= import('mermaid').then((m) => m.default);
    loading
      .then(async (mermaid) => {
        mermaid.initialize({
          startOnLoad: false,
          securityLevel: 'strict',
          htmlLabels: false,
          flowchart: { htmlLabels: false },
          theme: isDark ? 'dark' : 'default',
        });
        await mermaid.parse(source);
        const { svg } = await mermaid.render(`mermaid-${++drawn}`, source);
        if (live) setState({ svg });
      })
      .catch((/** @type {unknown} */ e) => live && setState({ error: failureNotice(e) }));
    return () => {
      live = false;
    };
  }, [source, isDark]);
  if (state.svg) return html`<div class="mermaid" dangerouslySetInnerHTML=${{ __html: state.svg }} />`;
  return html`<div class="mermaid-source">
    ${state.error && html`<p class="notice">${state.error}</p>`}
    <pre><code>${source}</code></pre>
  </div>`;
}
