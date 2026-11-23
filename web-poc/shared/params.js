// View state in the URL, so every view and selection has an address.

/**
 * @typedef {object} Params
 * @property {string} api  API origin; empty for the page's own origin.
 * @property {number|null} level  Grouping level; null selects the default.
 * @property {Set<string>} expanded  Expanded group keys.
 * @property {number} threshold  Most open issues shown as cards.
 * @property {number} font  Title font size in px; card geometry scales with it.
 * @property {'lr'|'tb'} orientation
 * @property {number|undefined} limit  Measurement only: keep the first `limit` open issues.
 */

/** Cards up to this many open issues; measured in web-poc/REPORT.md. */
export const DEFAULT_THRESHOLD = 40;
export const DEFAULT_FONT = 12;

/** @param {string} search @returns {Params} */
export function readParams(search) {
  const q = new URLSearchParams(search);
  const num = (/** @type {string} */ k) => {
    const v = q.get(k);
    return v === null || v === '' || Number.isNaN(Number(v)) ? undefined : Number(v);
  };
  return {
    api: q.get('api') ?? '',
    level: num('level') ?? null,
    expanded: new Set((q.get('expand') ?? '').split(',').filter(Boolean)),
    threshold: num('threshold') ?? DEFAULT_THRESHOLD,
    font: num('font') ?? DEFAULT_FONT,
    orientation: q.get('orient') === 'tb' ? 'tb' : 'lr',
    limit: num('limit'),
  };
}

/** @param {Params} p @returns {string} */
export function writeParams(p) {
  const q = new URLSearchParams();
  if (p.api) q.set('api', p.api);
  if (p.level !== null) q.set('level', String(p.level));
  if (p.expanded.size) q.set('expand', [...p.expanded].join(','));
  if (p.threshold !== DEFAULT_THRESHOLD) q.set('threshold', String(p.threshold));
  if (p.font !== DEFAULT_FONT) q.set('font', String(p.font));
  if (p.orientation !== 'lr') q.set('orient', p.orientation);
  if (p.limit !== undefined) q.set('limit', String(p.limit));
  const s = q.toString();
  return s ? `?${s}` : '';
}
