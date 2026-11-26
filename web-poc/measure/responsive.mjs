// Phone and foldable check, in the dark and the light theme (the system
// preference the browser reports): every view, the Artifacts tab (also by date added,
// and with every group open, where each level's roll-ups must start at one x
// below their titles) and Overview tab, a
// graph selection, the Feed (its last row reachable; narrowed, with Reset
// shown and, on phones, still in the one-line bar; on phones its closed
// filter bar at most one line, 52 px with padding), the toolbar one line in
// every view (the nested graph brings its expand chips), a graph with a group and its largest sub-group expanded
// at the default, smallest, and largest fonts (each node wholly inside or
// outside each frame, no card type cut), an issue page, an issue with typeset math, a markdown and a
// JSON document, that JSON file as a repository file, the Project
// screen's panels, and an item page at
// outer-screen (360–412 px) and
// inner-screen (700–800 px) widths under mobile emulation (device scale
// factor 3, touch), then the container tabs and the timeline at a desktop
// width, with the graph views, where the issue, item, project, and document views' scroll
// containers must reach the window's right edge. No short id is ever cut. In every view with a last row (Time bars, Overview, Artifacts groups,
// timeline lanes), that row must come into view by scrolling only containers a
// user can scroll. Prints one JSON line per (width, view) and exits non-zero
// on a failure.
//
// node responsive.mjs <page-url> <api-origin> [screenshot-dir]
import { launch, settle } from './browser.mjs';

const [page, api, shots] = process.argv.slice(2);
const SIZES = [
  [360, 780],
  [390, 880],
  [412, 900],
  [700, 760],
  [760, 840],
  [800, 800],
  [1440, 900, 'desktop'],
];
/** Views the desktop pass covers; it checks overflow and reach only. */
const DESKTOP_VIEWS = ['feed', 'feedReset', 'timeline', 'container', 'selectedTime', 'overview', 'artifacts', 'opened', 'issue', 'item', 'project', 'doc', 'graph', 'nested', 'nested11', 'nested14'];
/** Views below the phones' 12 px text floor, checked at the desktop width only. */
const DESKTOP_ONLY = ['nested11'];
/** Full-view scroll containers: each must reach the view's right edge, its scrollbar with it. */
const SCROLLERS = '.issue-page, .project, .docview, .feed';
/** The last row of each view whose rows can outgrow the window. */
const LAST_ROW = {
  timeline: '.lanes .lane',
  container: '.plot .bar-i',
  selectedTime: '.plot .bar-i',
  overview: '.main > .detail > *',
  artifacts: '.doclist .docgroup > summary, .doclist > .entry',
  opened: '.doclist .docgroup > summary, .doclist .docgroup > .entry',
  feed: '.feed .older, .feed .end',
};
const browser = await launch();
let failed = false;

for (const theme of /** @type {const} */ (['dark', 'light'])) for (const [width, height, desktop] of SIZES) {
  const tab = await browser.newPage({ colorScheme: theme, ...(desktop ? { viewport: { width, height } } : { viewport: { width, height }, deviceScaleFactor: 3, isMobile: true, hasTouch: true }) });
  await tab.goto(`${page}?view=timeline&api=${encodeURIComponent(api)}`);
  await settle(tab);
  // The container view shows the container with the most children; the
  // document view, the first markdown document.
  const { id, doc, json, open, item, math, documented, child, nested, openIds } = await tab.evaluate(async () => {
    const api = new URLSearchParams(location.search).get('api') ?? '';
    const graph = await fetch(`${api}/api/graph`).then((x) => x.json());
    const issues = await fetch(`${api}/api/issues`).then((x) => x.json());
    const counts = new Map();
    graph.nodes.forEach((n) => n.parent && counts.set(n.parent, (counts.get(n.parent) ?? 0) + 1));
    const withDoc = issues.find((i) => i.documents?.some((d) => d.path.endsWith('.md')));
    const withJson = issues.find((i) => i.documents?.some((d) => d.path.endsWith('.json')));
    const kinds = await fetch(`${api}/api/config/item-kinds`).then((x) => x.json());
    const kind = kinds.find((k) => k.scope === 'project') ?? kinds[0];
    const items = kind ? await fetch(`${api}/api/items?kind=${kind.name}`).then((x) => x.json()) : { items: [] };
    const open = graph.nodes.find((n) => ['ready', 'backlog', 'in_progress', 'gated'].includes(n.state));
    // The description with the most `$`, among those holding a TeX command.
    const dollars = (/** @type {string} */ d) => (d.match(/\$/g) ?? []).length;
    const math = issues.filter((i) => /\\[a-z]/.test(i.description ?? '')).sort((a, b) => dollars(b.description) - dollars(a.description))[0];
    const id = [...counts].sort((a, b) => b[1] - a[1])[0]?.[0] ?? '';
    // A nested expansion: the top-level container with the most children, and its child container with the most.
    const hierarchy = await fetch(`${api}/api/config/hierarchy`).then((x) => x.json());
    const top = Math.min(...Object.values(hierarchy.types));
    const most = (/** @type {any[]} */ ns) => ns.sort((a, b) => (counts.get(b.id) ?? 0) - (counts.get(a.id) ?? 0))[0];
    const isOpen = (/** @type {any} */ n) => ['ready', 'backlog', 'in_progress', 'gated'].includes(n.state);
    const openKids = new Map();
    graph.nodes.filter(isOpen).forEach((n) => n.parent && openKids.set(n.parent, (openKids.get(n.parent) ?? 0) + 1));
    const outer = most(graph.nodes.filter((n) => hierarchy.types[n.type] === top));
    const inner = outer && graph.nodes.filter((n) => n.parent === outer.id && openKids.get(n.id)).sort((a, b) => openKids.get(b.id) - openKids.get(a.id))[0];
    return {
      openIds: graph.nodes.filter(isOpen).map((n) => n.id),
      nested: outer ? { level: String(top), expand: [outer, inner].filter(Boolean).map((n) => `group:${n.id}`).join(',') } : null,
      child: graph.nodes.filter((n) => n.parent === id).at(-1)?.id ?? '',
      documented: issues.filter((i) => i.documents?.length).map((i) => i.short_id).join(','),
      math: math && dollars(math.description) ? math.id : '',
      open: open?.id ?? '',
      item: items.items[0]?.qualified_id ?? '',
      id,
      json: withJson ? { id: withJson.short_id, path: withJson.documents.find((d) => d.path.endsWith('.json')).path } : null,
      doc: withDoc ? { id: withDoc.short_id, path: withDoc.documents.find((d) => d.path.endsWith('.md')).path } : null,
    };
  });
  const VIEWS = {
    timeline: { view: 'timeline' },
    graph: { view: 'graph' },
    feed: { view: 'feed' },
    // A narrowed, deeper Feed, with Reset in the phone bar.
    feedReset: { view: 'feed', ehide: '', edepth: '400' },
    selected: { view: 'graph', sel: open },
    ...(nested ? { nested: { view: 'graph', threshold: '0', ...nested } } : {}),
    // The graph's smallest and largest supported title fonts.
    ...(nested ? { nested11: { view: 'graph', threshold: '0', font: '11', ...nested }, nested14: { view: 'graph', threshold: '0', font: '14', ...nested } } : {}),
    issue: { view: 'issue', id: open },
    ...(math ? { math: { view: 'issue', id: math } } : {}),
    container: { view: 'container', id, tab: 'time' },
    selectedTime: { view: 'container', id, tab: 'time', sel: child },
    overview: { view: 'container', id, tab: 'overview' },
    artifacts: { view: 'container', id, tab: 'artifacts' },
    added: { view: 'container', id, tab: 'artifacts', dsort: 'added' },
    opened: { view: 'container', id, tab: 'artifacts', dtoggle: documented },
    ...(doc ? { doc: { view: 'doc', ...doc } } : {}),
    ...(json ? { json: { view: 'doc', ...json }, file: { view: 'file', path: json.path } } : {}),
    project: { view: 'project' },
    hierarchy: { view: 'project', kind: 'hierarchy' },
    namespaces: { view: 'project', kind: 'namespaces' },
    ...(item ? { item: { view: 'item', id: item } } : {}),
  };
  for (const [view, query] of Object.entries(VIEWS).filter(([v]) => (desktop ? DESKTOP_VIEWS.includes(v) : !DESKTOP_ONLY.includes(v)))) {
    const seq = await tab.evaluate(() => Number(document.body.dataset.renderSeq));
    await tab.evaluate(
      ({ query, api }) => {
        history.pushState(null, '', `?${new URLSearchParams({ ...query, api })}`);
        dispatchEvent(new PopStateEvent('popstate'));
      },
      { query, api },
    );
    await settle(tab, seq);
    await tab.waitForFunction(
      () =>
        !document.querySelector('.docview')?.textContent?.includes('Loading…') &&
        !document.querySelector('.loading') &&
        !document.querySelector('.md .tex:not(.error)') &&
        (!document.querySelector('.feed') || Boolean(document.querySelector('.frow'))),
    );
    const result = await tab.evaluate(([rowSelector, scrollers, openIds]) => {
      const w = innerWidth;
      const inside = (/** @type {Element} */ el) => el.getBoundingClientRect().right <= w + 0.5;
      const fonts = [...document.querySelectorAll('[data-title], .lane .name .t, .nt, .blabel, .bar-i .lbl, .md p, .docrow, .itemrow, .ref td, .doc-tree .tl, .doc-tree summary, .doclist summary, .doclist .chip, .frow .title, .frow .fsub, .frow .mark')]
        .map((el) => parseFloat(getComputedStyle(el).fontSize));
      const main = document.querySelector('.split > .main');
      // Roll-ups of one level start at one x, each below its title (1 px tolerance).
      const rolls = (/** @type {string} */ row, /** @type {string} */ head) => {
        const rows = [...document.querySelectorAll(row)].filter((r) => r.getClientRects().length);
        const lefts = rows.map((r) => /** @type {Element} */ (r.querySelector(':scope > .roll')).getBoundingClientRect().left);
        const below = rows.every((r) => /** @type {Element} */ (r.querySelector(':scope > .roll')).getBoundingClientRect().top >= /** @type {Element} */ (r.querySelector(head)).getBoundingClientRect().bottom - 1);
        return rows.length ? { spread: Math.max(...lefts) - Math.min(...lefts), below } : null;
      };
      const groupRolls = rolls('.doclist .docgroup > summary', ':scope > .gh');
      const folderRolls = rolls('.doclist .docgroup > .entry.folder > summary', ':scope > .fh');
      // Each node lies wholly inside a frame or wholly outside it; a card's type is never cut.
      const boxes = [...document.querySelectorAll('.frame')].map((f) => f.getBoundingClientRect());
      const straddling = [...document.querySelectorAll('.node')].map((n) => n.getBoundingClientRect()).filter((n) => boxes.some((f) =>
        !(n.left >= f.left - 0.5 && n.right <= f.right + 0.5 && n.top >= f.top - 0.5 && n.bottom <= f.bottom + 0.5) &&
        !(n.right <= f.left + 0.5 || n.left >= f.right - 0.5 || n.bottom <= f.top + 0.5 || n.top >= f.bottom - 0.5))).length;
      const typesCut = [...document.querySelectorAll('.node .meta > .type')].filter((e) => e.scrollWidth > e.clientWidth + 0.5 || e.getBoundingClientRect().right > /** @type {Element} */ (e.parentElement).getBoundingClientRect().right + 0.5).length;
      // A group node holds an open member besides its container: "1 open" with an open container is a group of one.
      const open = new Set(openIds);
      const groupsOfOne = [...document.querySelectorAll('.node.group[data-key^="group:"]')].filter((n) =>
        /(^|· )1 open$/.test(n.querySelector('.meta > .count')?.textContent ?? '') && open.has(/** @type {string} */ (n.getAttribute('data-key')).slice(6))).length;
      // A group's "N open" is never cut; the state counts after it in the same text give way first.
      const countsCut = [...document.querySelectorAll('.node.group .meta > .count')].filter((e) => {
        const text = /** @type {Text} */ (e.firstChild);
        const range = document.createRange();
        range.setStart(text, 0);
        range.setEnd(text, (text.textContent ?? '').indexOf(' open') + 5);
        const ellipsis = e.scrollWidth > e.clientWidth + 0.5 ? parseFloat(getComputedStyle(e).fontSize) : 0;
        return range.getBoundingClientRect().right > e.getBoundingClientRect().right - ellipsis + 0.5;
      }).length;
      // A short id is never cut: not by its own box, nor by a clipping ancestor.
      const sidsCut = [...document.querySelectorAll('.sid')].filter((e) => e.getClientRects().length).filter((e) => {
        const r = e.getBoundingClientRect();
        if (e.scrollWidth > e.clientWidth + 0.5) return true;
        for (let a = e.parentElement; a && a !== document.body; a = a.parentElement) {
          if (getComputedStyle(a).overflowX === 'visible') continue;
          const b = a.getBoundingClientRect();
          return r.right > b.right + 0.5 && r.left < b.right;
        }
        return false;
      }).length;
      const graphMain = document.querySelector('.graph-main');
      const graphOverflowXPx = graphMain ? graphMain.scrollWidth - graphMain.clientWidth : null;
      // Each frame's ×, once its header is scrolled into view from the left, lies inside the graph's visible box.
      const closersOut = [...document.querySelectorAll('.frame')].filter((f) => {
        /** @type {Element} */ (f.querySelector('.fhead')).scrollIntoView({ block: 'nearest', inline: 'start' });
        const x = /** @type {Element} */ (f.querySelector('.fhead > .x')).getBoundingClientRect();
        const box = /** @type {Element} */ (graphMain).getBoundingClientRect();
        return x.left < box.left - 0.5 || x.right > Math.min(box.right, innerWidth) + 0.5 || x.top < box.top - 0.5 || x.bottom > Math.min(box.bottom, innerHeight) + 0.5;
      }).length;
      const taps = [...document.querySelectorAll('.bar button, .bar select, .tools button, .tabs a, .search input, .doc-tree summary, .doclist .chip, .doclist summary, .doclist select, .frame .x, .levels > summary, .feed .filters select, .feed .filters input, .feed .types > summary, .feed .older, .feed .fbar button, .feed .reset, .types-pop button, .menu > summary')].filter((el) => el.getClientRects().length).map((el) => el.getBoundingClientRect().height);
      return {
        pageOverflowPx: document.documentElement.scrollWidth - w,
        headerInside: [...document.querySelectorAll('.bar > *')].every(inside),
        mainWidthPx: main ? Math.round(main.getBoundingClientRect().width) : null,
        minTextPx: fonts.length ? Math.min(...fonts) : null,
        titleOverlaps: window.__poc.measure(0).overlaps,
        minTapPx: taps.length ? Math.min(...taps) : null,
        groupRolls,
        folderRolls,
        scrollerGapPx: scrollerGap(),
        // Each Feed row's detail line starts at its title's x (1 px tolerance).
        feedMisaligned: [...document.querySelectorAll('.frow')].filter((r) => r.querySelector('.fsub')?.textContent &&
          Math.abs(/** @type {Element} */ (r.querySelector('.title')).getBoundingClientRect().left - /** @type {Element} */ (r.querySelector('.fsub')).getBoundingClientRect().left) > 1 && innerWidth >= 900).length,
        barPx: Math.round(/** @type {Element} */ (document.querySelector('.bar')).getBoundingClientRect().height),
        feedResetShown: [...document.querySelectorAll('.feed .reset')].some((e) => e.getClientRects().length > 0),
        feedFiltersPx: document.querySelector('.feed .filters') ? Math.round(document.querySelector('.feed .filters').getBoundingClientRect().height) : null,
        frames: boxes.length,
        straddling,
        typesCut,
        groupsOfOne,
        sidsCut,
        countsCut,
        closersOut,
        graphOverflowXPx,
        reach: reach(rowSelector),
      };
      /**
       * Whether the last row of a view taller than the window comes into view
       * by scrolling only user-scrollable containers (`overflow` auto or
       * scroll), and is then the element hit at its centre; null without rows
       * or overflow. An `overflow: hidden` ancestor that clips it fails.
       * @param {string|undefined} selector
       */
      /** Space between the full-view scroll container's right edge and the window's; null without one. */
      function scrollerGap() {
        const el = document.querySelector(scrollers);
        return el ? Math.round(innerWidth - el.getBoundingClientRect().right) : null;
      }
      function reach(selector) {
        // Start from the top: an earlier view's scroll position carries over.
        for (const el of document.querySelectorAll('*')) if (el.scrollTop || el.scrollLeft) el.scrollTo(0, 0);
        scrollTo(0, 0);
        const row = selector && [...document.querySelectorAll(selector)].filter((e) => e.getClientRects().length).at(-1);
        if (!row || row.getBoundingClientRect().bottom <= innerHeight) return null;
        for (let a = row.parentElement; a; a = a.parentElement) {
          const s = getComputedStyle(a);
          const r = row.getBoundingClientRect();
          const box = a.getBoundingClientRect();
          if (/auto|scroll/.test(s.overflowY)) a.scrollTop += r.top + r.height / 2 - (box.top + a.clientHeight / 2);
          if (/auto|scroll/.test(s.overflowX)) a.scrollLeft += r.left + Math.min(r.width, 40) / 2 - (box.left + a.clientWidth / 2);
        }
        const r = row.getBoundingClientRect();
        scrollBy(0, r.top + r.height / 2 - innerHeight / 2);
        const end = row.getBoundingClientRect();
        const hit = document.elementFromPoint(end.left + Math.min(end.width, 40) / 2, end.top + end.height / 2);
        return Boolean(hit && (row === hit || row.contains(hit)));
      }
    }, [LAST_ROW[view], SCROLLERS, openIds]);
    if (view.startsWith('nested')) result.rankKept = await rankKept(tab, query);
    const scroller = result.scrollerGapPx === null || Math.abs(result.scrollerGapPx) <= 1;
    // The toolbar is one line: 52 px at most with its padding, chips and all.
    const ok = scroller && result.feedMisaligned === 0 && result.barPx <= 52 && (view !== 'feedReset' || result.feedResetShown) && (desktop
      ? result.pageOverflowPx <= 0 && result.reach !== false && result.sidsCut === 0 && result.closersOut === 0 &&
        result.groupsOfOne === 0 && result.countsCut === 0 && result.typesCut === 0 && result.straddling === 0 && result.rankKept !== false
      : result.reach !== false &&
      (result.feedFiltersPx === null || result.feedFiltersPx <= 52) &&
      result.straddling === 0 &&
      result.typesCut === 0 &&
      result.groupsOfOne === 0 &&
      result.sidsCut === 0 &&
      result.countsCut === 0 &&
      result.closersOut === 0 &&
      result.rankKept !== false &&
      (!view.startsWith('nested') || result.graphOverflowXPx <= 1) &&
      result.pageOverflowPx <= 0 &&
      result.headerInside &&
      (result.mainWidthPx === null || result.mainWidthPx >= width - 1) &&
      (result.minTextPx === null || result.minTextPx >= 12) &&
      result.titleOverlaps === 0 &&
      (result.minTapPx === null || result.minTapPx >= 36) &&
      [result.groupRolls, result.folderRolls].every((r) => r === null || (r.spread <= 1 && r.below)));
    failed ||= !ok;
    console.log(JSON.stringify({ theme, width, height, view, ok, ...result }));
    if (shots) await tab.screenshot({ path: `${shots}/${view}-${theme}-${width}x${height}.png` });
  }
  await tab.close();
}
await browser.close();
process.exit(failed ? 1 : 0);

/**
 * Whether the innermost frame of a nested view sits at its group node's rank
 * among its siblings: their reading order (columns, then down each) is the
 * same with that group collapsed. Null without a nested frame.
 * @param {import('playwright-core').Page} tab
 * @param {Record<string, string>} query
 */
async function rankKept(tab, query) {
  const keys = query.expand.split(',');
  if (keys.length < 2) return null;
  const order = () => tab.evaluate((holder) => {
    const lr = document.querySelector('.stage')?.getAttribute('data-orient') === 'lr';
    return [...document.querySelectorAll(`.stage > [data-frame="${holder}"]`)]
      .map((e) => ({ k: e.getAttribute('data-key') ?? e.querySelector('.sid')?.textContent, x: /** @type {HTMLElement} */ (e).offsetLeft, y: /** @type {HTMLElement} */ (e).offsetTop }))
      .sort((a, b) => (lr ? a.x - b.x || a.y - b.y : a.y - b.y || a.x - b.x)).map((e) => e.k);
  }, keys.at(-2));
  const open = await order();
  const seq = await tab.evaluate(() => Number(document.body.dataset.renderSeq));
  await tab.evaluate(({ q, api }) => {
    history.pushState(null, '', `?${new URLSearchParams({ ...q, api })}`);
    dispatchEvent(new PopStateEvent('popstate'));
  }, { q: { ...query, expand: keys.slice(0, -1).join(',') }, api });
  await settle(tab, seq);
  const shut = await order();
  return open.length > 0 && JSON.stringify(open) === JSON.stringify(shut);
}
