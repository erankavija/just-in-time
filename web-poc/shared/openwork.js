// Everything the open-work graph view renders, as one pure function of the
// snapshot, the URL parameters, and the available area.

import { UNGROUPED_KEY, chooseLevel, containerLevels, coverage, defaultLevel, openWork } from './model.js';
import { fitColumns, geometryFor } from './layout.js';
import { buildScene, layoutScene } from './scene.js';
import { NARROW } from './params.js';
import { DETAIL_WIDTH } from './container.js';

/** Least height and width of a touch control, in px. */
const TAP = 36;

/** @typedef {import('./api.js').Snapshot} Snapshot */
/** @typedef {import('./params.js').Params} Params */

/**
 * @param {Snapshot} snapshot
 * @param {Params} params
 * @param {{width: number, height: number}} available
 */
export function prepareOpenWork(snapshot, params, available) {
  const work = openWork(snapshot.graph, params.limit);
  const levels = containerLevels(snapshot.hierarchy);
  const covered = coverage(work.issues, work.byId, snapshot.hierarchy);
  const fallback = defaultLevel(covered);
  const level = chooseLevel(levels, params.level, fallback);
  const scene = buildScene(work, snapshot.hierarchy, {
    level,
    threshold: params.threshold,
    expanded: params.expanded,
  });
  const narrow = available.width < NARROW;
  const sized = geometryFor(params.font, params.orientation ?? (narrow ? 'tb' : 'lr'));
  // Never narrower than a short id beside the longest declared type chip; a
  // touch-sized frame header; on top-to-bottom phones, columns sized to fit at every frame depth.
  const least = Math.max(13 * params.font, metaWidth(snapshot.hierarchy, params.font));
  const font = { ...sized, width: Math.max(sized.width, least) };
  const base = narrow ? { ...font, frameHead: Math.max(font.frameHead, TAP) } : font;
  /** @type {(f: string|null) => number} */
  const depth = (f) => (f === null ? 0 : 1 + depth(scene.frames.find((x) => x.key === f)?.frame ?? null));
  const inset = 2 * base.framePad * Math.max(0, ...scene.frames.map((f) => depth(f.key)));
  const geometry = narrow && base.orientation === 'tb' ? fitColumns(base, available.width - inset, least) : base;
  const layout = layoutScene(scene, geometry, available);
  return {
    work,
    tones: levelTones(snapshot.hierarchy),
    levels,
    level,
    defaultLevel: fallback,
    coverage: covered,
    scene,
    geometry,
    layout,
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

/** Open-state counts of a group's members, in lifecycle order. @param {import('./model.js').Group} group */
export function stateCounts(group) {
  const order = ['in_progress', 'gated', 'ready', 'backlog'];
  return order
    .map((state) => ({ state, count: group.members.filter((m) => m.state === state).length }))
    .filter((c) => c.count > 0);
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
  const levels = [...new Set(Object.values(hierarchy.types))].sort((a, b) => a - b);
  const toneAt = (/** @type {number} */ r) => (r === levels.length - 1 ? 'lv-leaf' : `lv-${Math.min(r, 4)}`);
  const icon = (/** @type {string|null|undefined} */ type) => (type && hierarchy.icons?.[type]) || '';
  return {
    tone: (/** @type {string|null|undefined} */ type) => (type && type in hierarchy.types ? toneAt(levels.indexOf(hierarchy.types[type])) : 'lv-none'),
    icon,
    legend: levels.map((level, r) => ({
      level,
      tone: toneAt(r),
      types: Object.keys(hierarchy.types).filter((t) => hierarchy.types[t] === level).sort().map((name) => ({ name, icon: icon(name) })),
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
export function metaWidth(hierarchy, font) {
  const meta = 0.92 * font;
  const chip = Math.max(0, ...Object.keys(hierarchy.types).map((t) => t.length * 0.62 * meta + (hierarchy.icons?.[t] ? 1.6 * meta : 0)));
  // Short id, gap, chip padding and border, gap, open count, card padding and borders.
  return 8 * 0.6 * meta + 6 + chip + 10 + 6 + 8 * 0.62 * meta + font + 6;
}
