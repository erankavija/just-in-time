// The scoped reads each view adds to the shared base: one issue's record and
// neighbourhood, a subtree or completion range of records, and the
// completion histogram. A selection's detail loads in its own pane.

import { timelineRange } from './timeline.js';

/**
 * @typedef {object} Reads
 * @property {string|null} record  Issue whose record the view shows.
 * @property {string|null} around  Issue whose dependencies, dependents, and ancestors it shows.
 * @property {{under: string}|{from: number, to: number}|null} list  Records the view lays out.
 * @property {boolean} days  Whether it draws the completion histogram.
 */

/** No reads. @type {Reads} */
export const NO_READS = { record: null, around: null, list: null, days: false };

/**
 * @param {import('./params.js').Params} params
 * @param {number} now  When the base was loaded.
 * @returns {Reads}
 */
export function viewReads(params, now) {
  const none = NO_READS;
  switch (params.view) {
    case 'timeline': {
      const range = timelineRange(params, now);
      return { ...none, list: { from: range.start, to: range.end }, days: true };
    }
    case 'container':
      return params.id ? { ...none, list: { under: params.id }, around: params.id, record: params.id } : none;
    case 'issue':
      return { ...none, record: params.id, around: params.id };
    case 'doc':
      return { ...none, record: params.id, around: params.id };
    default:
      return none;
  }
}

/** A cache key for a list read. @param {Reads['list']} list */
export const listKey = (list) => (list === null ? null : 'under' in list ? `under ${list.under}` : `closed ${list.from} ${list.to}`);
