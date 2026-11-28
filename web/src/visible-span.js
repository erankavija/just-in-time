// The part of a scrolling element's content the viewer sees, in content px:
// from its scroll position across its client width, which leaves out a
// scrollbar drawn over the content.

import { useLayoutEffect, useState } from 'preact/hooks';

/**
 * The visible span of the element `ref` holds, kept current as it scrolls or
 * resizes; `full` until it is measured.
 * @param {{current: HTMLElement|null}} ref @param {number} full
 * @returns {{from: number, to: number}}
 */
export function useVisibleSpan(ref, full) {
  const [span, setSpan] = useState({ from: 0, to: full });
  useLayoutEffect(() => {
    const el = ref.current;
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
  }, [ref.current, full]);
  return span;
}
