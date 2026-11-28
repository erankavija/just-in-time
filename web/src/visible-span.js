// The part of a scrolling element's content the viewer sees, in content px:
// from its scroll position across its client width, which leaves out a
// scrollbar drawn over the content.

import { useLayoutEffect, useState } from 'preact/hooks';

/**
 * The visible span of the element passed to the returned ref callback, kept
 * current as it scrolls or resizes; `full` until it is measured. A callback
 * ref, so observation starts whenever the element mounts, also after a
 * render that did not show it.
 * @param {number} full
 * @returns {[{from: number, to: number}, (el: HTMLElement|null) => void]}
 */
export function useVisibleSpan(full) {
  const [el, setEl] = useState(/** @type {HTMLElement|null} */ (null));
  const [span, setSpan] = useState({ from: 0, to: full });
  useLayoutEffect(() => {
    if (!el) return;
    const measure = () => setSpan({ from: el.scrollLeft, to: el.scrollLeft + el.clientWidth });
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    el.addEventListener('scroll', measure, { passive: true });
    return () => {
      observer.disconnect();
      el.removeEventListener('scroll', measure);
    };
  }, [el, full]);
  return [span, setEl];
}
