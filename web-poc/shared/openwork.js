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
  const font = geometryFor(params.font, params.orientation ?? (narrow ? 'tb' : 'lr'));
  // A touch-sized frame header; on top-to-bottom phones, columns sized to fit at every frame depth.
  const base = narrow ? { ...font, frameHead: Math.max(font.frameHead, TAP) } : font;
  /** @type {(f: string|null) => number} */
  const depth = (f) => (f === null ? 0 : 1 + depth(scene.frames.find((x) => x.key === f)?.frame ?? null));
  const inset = 2 * base.framePad * Math.max(0, ...scene.frames.map((f) => depth(f.key)));
  const geometry = narrow && base.orientation === 'tb' ? fitColumns(base, available.width - inset, 13 * params.font) : base;
  const layout = layoutScene(scene, geometry, available);
  return {
    work,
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
