// Everything the open-work graph view renders, as one pure function of the
// snapshot, the URL parameters, and the available area.

import { DETAIL_WIDTH } from './container.js';
import { fitColumns, geometryFor } from './layout.js';
import { chooseLevel, containerLevels, coverage, defaultLevel, hierarchyLevels, openWork, UNGROUPED_KEY } from './model.js';
import { NARROW } from './params.js';
import { buildScene, layoutScene } from './scene.js';
import { STATE_STYLES, styleOf } from './states.js';

/** Least height and width of a touch control, in px. */
const TAP = 36;

/** @typedef {import('./api.js').Snapshot} Snapshot */
/** @typedef {import('./params.js').Params} Params */

/**
 * The open-work graph: cards whenever they fit at the card title size `titlePx`
 * (the `--text-card` token),
 * else groups at the chosen level. When the default level's groups do not
 * fit either, the graph moves up to the next more strategic level whose
 * groups fit (to the most strategic level when none does) and says which
 * level it left; a level the URL chose stays.
 * @param {Snapshot} snapshot
 * @param {Params} params
 * @param {{width: number, height: number}} available
 * @param {number} titlePx
 */
export function prepareOpenWork(snapshot, params, available, titlePx) {
  const work = openWork(snapshot.graph);
  const levels = containerLevels(snapshot.hierarchy);
  const covered = coverage(work.issues, work.byId, snapshot.hierarchy);
  const fallback = defaultLevel(covered);
  const chosen = chooseLevel(levels, params.level, fallback);
  const narrow = available.width < NARROW;
  const sized = geometryFor(titlePx, narrow ? 'tb' : 'lr');
  // Never narrower than a short id beside the longest declared type chip; a
  // touch-sized frame header; on top-to-bottom phones, columns sized to fit at every frame depth.
  const least = Math.max(13 * titlePx, metaWidth(snapshot.hierarchy, titlePx));
  const font = { ...sized, width: Math.max(sized.width, least) };
  const base = narrow ? { ...font, frameHead: Math.max(font.frameHead, TAP) } : font;
  /** @param {'cards'|'groups'} mode @param {number|null} level @param {Set<string>} expanded */
  const draw = (mode, level, expanded) => {
    const scene = buildScene(work, snapshot.hierarchy, { level, mode, expanded });
    /** @type {(f: string|null) => number} */
    const depth = (f) => (f === null ? 0 : 1 + depth(scene.frames.find((x) => x.key === f)?.frame ?? null));
    const inset = 2 * base.framePad * Math.max(0, ...scene.frames.map((f) => depth(f.key)));
    const geometry = narrow ? fitColumns(base, available.width - inset, least) : base;
    return { scene, geometry, layout: layoutScene(scene, geometry, available) };
  };
  /** @param {{layout: {width: number, height: number}}} d */
  const fits = (d) => d.layout.width <= available.width && d.layout.height <= available.height;
  // Fit is judged collapsed, so expanding a group never moves the graph to another level.
  const cards = draw('cards', chosen, new Set());
  const upward = levels
    .filter((l) => chosen !== null && l.level <= chosen)
    .map((l) => l.level)
    .reverse();
  const tried = params.level !== null || fits(cards) ? [] : upward;
  const level = tried.find((l) => fits(draw('groups', l, new Set()))) ?? tried.at(-1) ?? chosen;
  const shown = fits(cards) ? cards : draw('groups', level, params.expanded);
  return {
    work,
    tones: levelTones(snapshot.hierarchy),
    /** The state style of each open issue, all of which the graph shows as cards or in groups. */
    styles: work.issues.map((n) => styleOf(n.state, n.blocked)),
    levels,
    level,
    /** The default level the graph moved up from, when its groups did not fit. */
    movedFrom: level !== chosen ? chosen : null,
    defaultLevel: fallback,
    coverage: covered,
    ...shown,
  };
}

/** @typedef {ReturnType<typeof prepareOpenWork>} OpenWorkView */

/**
 * The graph's drawing area in a canvas of `size`: the detail pane of a
 * selection takes its width on a wide screen and stacks below on a narrow one.
 * @param {{width: number, height: number}} size
 * @param {boolean} selected
 */
export const graphArea = (size, selected) => ({
  width: (selected && size.width >= NARROW ? size.width - DETAIL_WIDTH : size.width) - 32,
  height: size.height - 32,
});

/** Display name of a level: its declared type names. @param {import('./model.js').Level} level */
export const levelName = (level) => level.types.join(' / ');

/** A group's members counted per state style, in legend order. @param {import('./model.js').Group} group */
export function stateCounts(group) {
  return STATE_STYLES.map(({ key, label }) => ({
    style: key,
    label,
    count: group.members.filter((m) => styleOf(m.state, m.blocked) === key).length,
  })).filter((c) => c.count > 0);
}

/** Short label of an expanded group key. @param {string} key */
export const chipLabel = (key) => (key === UNGROUPED_KEY ? 'Ungrouped' : key.slice('group:'.length, 'group:'.length + 8));

/**
 * Keys a frame's collapse removes: its own and those of the frames it holds,
 * so reopening it starts from its next level.
 * @param {import('./scene.js').Scene} scene
 * @param {string} key
 */
export function frameKeys(scene, key) {
  const keys = new Set([key]);
  for (const f of scene.frames) if (f.frame !== null && keys.has(f.frame)) keys.add(f.key);
  return keys;
}

/**
 * The level treatment of each declared type, from the hierarchy alone: a tone
 * class by level rank (`lv-0` most strategic, `lv-leaf` the deepest level,
 * `lv-none` an undeclared type), the declared icon, and the legend rows.
 * @param {import('./model.js').Hierarchy} hierarchy
 */
export function levelTones(hierarchy) {
  const levels = hierarchyLevels(hierarchy).map((l) => l.level);
  const toneAt = (/** @type {number} */ r) => (r === levels.length - 1 ? 'lv-leaf' : `lv-${Math.min(r, 4)}`);
  const icon = (/** @type {string|null|undefined} */ type) => (type && hierarchy.icons?.[type]) || '';
  return {
    tone: (/** @type {string|null|undefined} */ type) =>
      type && type in hierarchy.types ? toneAt(levels.indexOf(hierarchy.types[type])) : 'lv-none',
    icon,
    legend: levels.map((level, r) => ({
      level,
      tone: toneAt(r),
      types: Object.keys(hierarchy.types)
        .filter((t) => hierarchy.types[t] === level)
        .sort()
        .map((name) => ({ name, icon: icon(name) })),
    })),
  };
}

/** @typedef {ReturnType<typeof levelTones>} LevelTones */

/**
 * Card width, in px, that holds a short id, the longest declared type chip
 * (with its icon), and a group's "NNN open" on one meta line at title font `font`. An upper estimate:
 * 0.6 em per monospace character, 0.62 em per proportional one.
 * @param {import('./model.js').Hierarchy} hierarchy
 * @param {number} font
 */
function metaWidth(hierarchy, font) {
  const meta = 0.92 * font;
  const chip = Math.max(0, ...Object.keys(hierarchy.types).map((t) => t.length * 0.62 * meta + (hierarchy.icons?.[t] ? 1.6 * meta : 0)));
  // Short id, gap, chip padding and border, gap, open count, card padding and borders.
  return 8 * 0.6 * meta + 6 + chip + 10 + 6 + 8 * 0.62 * meta + font + 6;
}
