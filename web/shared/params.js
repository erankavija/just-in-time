// View state in the URL, so every view and selection has an address.

/**
 * @typedef {object} Params
 * @property {View} view
 * @property {string} api  API origin; empty for the page's own origin.
 * @property {number|null} level  Grouping level; null selects the default.
 * @property {Set<string>} expanded  Expanded group keys.
 * @property {number} threshold  Most open issues shown as cards.
 * @property {number} font  Title font size in px; card geometry scales with it.
 * @property {'lr'|'tb'|null} orientation  Null picks by width (see `NARROW`).
 * @property {number|undefined} limit  Measurement only: keep the first `limit` open issues.
 * @property {number|null} from  Start of the time range shown, epoch ms.
 * @property {number|null} to  End of the time range shown, epoch ms.
 * @property {string|null} id  The container or issue shown, or the item address on the item page.
 * @property {string|null} sel  The selected issue (container and graph views).
 * @property {string|null} path  The open document's or repository file's repository-relative path.
 * @property {'time'|'artifacts'|'overview'|null} tab  The container view's tab; null picks the default.
 * @property {string|null} kind  The Project screen's tab: an item kind, `hierarchy`, or `namespaces`; null picks the default.
 * @property {string} q  The Project screen's item search.
 * @property {string|null} dkind  Document lists show only this kind; null shows all.
 * @property {import('./doclist.js').DocSort} dsort  Document list order.
 * @property {Set<string>} dtoggle  Open document groups (issue short ids); a group starts closed.
 * @property {Set<string>} ehide  Feed: event types hidden; `issue_updated` by default.
 * @property {string|null} eissue  Feed: only events of issues whose short id starts so.
 * @property {string|null} econt  Feed: only events of this container (short id) and the issues under it.
 * @property {string|null} egate  Feed: only events of this gate key.
 * @property {string|null} eactor  Feed: only events by this actor.
 * @property {number} edepth  Feed: events read from the log's end.
 * @property {string} frag  The open document's fragment, kept as the URL hash.
 */
/** @typedef {'timeline'|'container'|'graph'|'feed'|'doc'|'file'|'issue'|'project'|'item'} View */

export const VIEWS = /** @type {const} */ (['timeline', 'container', 'graph', 'feed', 'doc', 'file', 'issue', 'project', 'item']);

/** Cards up to this many open issues; measured in web-poc/REPORT.md. */
export const DEFAULT_THRESHOLD = 40;
export const DEFAULT_FONT = 12;
/** Feed events hidden until shown, and events read per "Load older". */
export const FEED_HIDDEN = 'issue_updated';
export const FEED_PAGE = 200;

/** Views narrower than this stack their side panel and scroll sideways; `style.css` repeats it. */
export const NARROW = 900;

/** @param {string} search @param {string} [hash] @returns {Params} */
export function readParams(search, hash = '') {
  const q = new URLSearchParams(search);
  const num = (/** @type {string} */ k) => {
    const v = q.get(k);
    return v === null || v === '' || Number.isNaN(Number(v)) ? undefined : Number(v);
  };
  const time = (/** @type {string} */ k) => {
    const t = Date.parse(q.get(k) ?? '');
    return Number.isNaN(t) ? null : t;
  };
  const view = /** @type {View|undefined} */ (VIEWS.find((v) => v === q.get('view')));
  return {
    view: view ?? 'timeline',
    api: q.get('api') ?? '',
    level: num('level') ?? null,
    expanded: new Set((q.get('expand') ?? '').split(',').filter(Boolean)),
    threshold: num('threshold') ?? DEFAULT_THRESHOLD,
    font: num('font') ?? DEFAULT_FONT,
    orientation: q.get('orient') === 'tb' ? 'tb' : q.get('orient') === 'lr' ? 'lr' : null,
    limit: num('limit'),
    from: time('from'),
    to: time('to'),
    id: q.get('id'),
    sel: q.get('sel'),
    path: q.get('path'),
    tab: /** @type {Params['tab']} */ (['time', 'artifacts', 'overview'].find((t) => t === q.get('tab')) ?? null),
    kind: q.get('kind'),
    q: q.get('q') ?? '',
    dkind: q.get('dkind'),
    dsort: /** @type {Params['dsort']} */ (['created', 'added'].find((t) => t === q.get('dsort')) ?? 'type'),
    dtoggle: new Set((q.get('dtoggle') ?? '').split(',').filter(Boolean)),
    ehide: new Set(q.has('ehide') ? (q.get('ehide') ?? '').split(',').filter(Boolean) : [FEED_HIDDEN]),
    eissue: q.get('eissue'),
    econt: q.get('econt'),
    egate: q.get('egate'),
    eactor: q.get('eactor'),
    edepth: num('edepth') ?? FEED_PAGE,
    frag: decodeURIComponent(hash.replace(/^#/, '')),
  };
}

/** @param {Params} p @returns {string} */
export function writeParams(p) {
  const q = new URLSearchParams();
  q.set('view', p.view);
  if (p.api) q.set('api', p.api);
  if (p.level !== null) q.set('level', String(p.level));
  if (p.expanded.size) q.set('expand', [...p.expanded].join(','));
  if (p.threshold !== DEFAULT_THRESHOLD) q.set('threshold', String(p.threshold));
  if (p.font !== DEFAULT_FONT) q.set('font', String(p.font));
  if (p.orientation) q.set('orient', p.orientation);
  if (p.limit !== undefined) q.set('limit', String(p.limit));
  if (p.from !== null) q.set('from', localIso(p.from));
  if (p.to !== null) q.set('to', localIso(p.to));
  if (p.id) q.set('id', p.id);
  if (p.sel) q.set('sel', p.sel);
  if (p.path) q.set('path', p.path);
  if (p.tab) q.set('tab', p.tab);
  if (p.kind) q.set('kind', p.kind);
  if (p.q) q.set('q', p.q);
  if (p.dkind) q.set('dkind', p.dkind);
  if (p.dsort !== 'type') q.set('dsort', p.dsort);
  if (p.dtoggle.size) q.set('dtoggle', [...p.dtoggle].join(','));
  if ([...p.ehide].join(',') !== FEED_HIDDEN) q.set('ehide', [...p.ehide].join(','));
  for (const k of /** @type {const} */ (['eissue', 'econt', 'egate', 'eactor'])) if (p[k]) q.set(k, /** @type {string} */ (p[k]));
  if (p.edepth !== FEED_PAGE) q.set('edepth', String(p.edepth));
  return `?${q.toString()}${p.frag ? `#${encodeURIComponent(p.frag)}` : ''}`;
}

/** Local time as `YYYY-MM-DDTHH:MM`, which `Date.parse` reads back as local. @param {number} t */
function localIso(t) {
  const d = new Date(t);
  const pad = (/** @type {number} */ n) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}
