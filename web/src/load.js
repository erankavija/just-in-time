// Reads shared across views: each key loads once until the next refresh, and
// every component waiting on it re-renders when it settles.

import { useEffect, useState } from 'preact/hooks';
import { errorText } from '../shared/api.js';

/** @typedef {{value?: any, error?: string, waiting: Set<() => void>}} Entry */

/** A loader with its own cache; the UI uses the one exported below, a test its own. */
export function createLoader() {
  /** @type {Map<string, Entry>} */
  const entries = new Map();
  let generation = 0;

  /** Forget every read, so the next render loads afresh. */
  const forgetLoads = () => {
    entries.clear();
    generation += 1;
  };

  /** How many times the reads were forgotten: a cache kept outside `useLoad` keys on it to reset with them. */
  const loadGeneration = () => generation;

  /**
   * The value `load` resolves for `key`, `undefined` while it loads, or
   * `{error}` when it failed. A null key loads nothing.
   * @template T
   * @param {string|null} key
   * @param {() => Promise<T>} load
   * @returns {T|undefined|{error: string}}
   */
  function useLoad(key, load) {
    const [, rerender] = useState(0);
    let entry = key === null ? undefined : entries.get(key);
    if (key !== null && !entry) {
      const fresh = /** @type {Entry} */ ({ waiting: new Set() });
      entries.set(key, fresh);
      const settle = (/** @type {Partial<Entry>} */ outcome) => {
        Object.assign(fresh, outcome);
        for (const wake of fresh.waiting) wake();
      };
      load().then(
        (value) => settle({ value }),
        (e) => settle({ error: errorText(e) }),
      );
      entry = fresh;
    }
    const settled = (/** @type {Entry|undefined} */ e) => !e || 'value' in e || e.error !== undefined;
    const loading = !settled(entry);
    useEffect(() => {
      if (!loading || !entry) return;
      const wake = () => rerender((n) => n + 1);
      // It may have settled between this render and the effect.
      if (settled(entry)) return wake();
      entry.waiting.add(wake);
      return () => void entry?.waiting.delete(wake);
    }, [entry, loading]);
    if (!entry) return undefined;
    return entry.error ? { error: entry.error } : entry.value;
  }

  return { useLoad, forgetLoads, loadGeneration };
}

export const { useLoad, forgetLoads, loadGeneration } = createLoader();

/** Whether a `useLoad` result is a failure. @param {unknown} v @returns {v is {error: string}} */
export const failed = (v) => typeof v === 'object' && v !== null && 'error' in v && Object.keys(v).length === 1;

/**
 * A `useLoad` result's value once it has loaded, else undefined.
 * @template T @param {T|undefined|{error: string}} v @returns {T|undefined}
 */
export const loaded = (v) => (v === undefined || failed(v) ? undefined : /** @type {T} */ (v));
