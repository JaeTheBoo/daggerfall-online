// @ts-check
// WG2 A TOWN'S LAYOUT BY HAND (src/tools/layoutBuilder.js, layout.html): a designer's square, roads, buildings, walls,
// docks and fields as data - a settlement spec's `layout`, which the generator lays by its own laws (settle/settlementGen.js
// authoredLayout) and a World Editor document carries as any town (`settlement` op). Pure: every edit answers a new
// layout and leaves the old one as it was, so a history is a list of layouts. Points are the world's (map pixels), a
// building's `dir` the way its door faces, a unit vector.
import { RAYS, PREFABS, PLINTH_M, TERRACE_M, townRectOf, overlaps, wayGap } from '../settle/settlementGen.js';
import { DOOR_REACH } from '../settle/settlementValidate.js';
import { TERRAIN_SIZE as PIXEL_M } from '../../terrain/terrainSampler.js';
import { newDoc, addOp } from './editLayers.js';

/** The kinds of way a designer draws: a way in, a street, a lane. */
export const LAYOUT_WAYS = Object.freeze(['road', 'street', 'lane']);
/** The largest square, metres (the generator's own bound). */
export const PLAZA_MAX = 30;

/** An empty layout: a square of `r` metres at the town's centre and nothing else. */
export const emptyLayout = (radius = 12) => ({ plaza: { r: radius }, roads: [], buildings: [], walls: false, stalls: false, well: true, docks: [], fields: [] });

/** How far a way drawn from a generated one may stray from it, metres: its corners thinned to the few a hand would drag. */
export const THIN_M = 0.15;
/** A polyline's corners thinned to those that hold it within `tolerance` of itself (Douglas and Peucker's, its ends kept).
 *  @param {number[][]} pts @param {number} tolerance */
export function thinned(pts, tolerance) {
  if (pts.length < 3) return pts.map((point) => [point[0], point[1]]);
  const keep = new Set([0, pts.length - 1]), spans = [[0, pts.length - 1]];
  while (spans.length) {
    const [from, to] = /** @type {number[]} */ (spans.pop()), a = pts[from], b = pts[to], runX = b[0] - a[0], runY = b[1] - a[1], len = Math.sqrt(runX * runX + runY * runY);
    let far = -1, farGap = tolerance;
    for (let i = from + 1; i < to; i++) {
      const offX = pts[i][0] - a[0], offY = pts[i][1] - a[1], gap = len > 0 ? Math.abs(offX * runY - offY * runX) / len : Math.sqrt(offX * offX + offY * offY);
      if (gap > farGap) { farGap = gap; far = i; }
    }
    if (far >= 0) { keep.add(far); spans.push([from, far], [far, to]); }
  }
  return [...keep].sort((i, j) => i - j).map((i) => [pts[i][0], pts[i][1]]);
}

/** A generated town's layout, to start from: its square, its ways (thinned) but the tracks and stubs the laws add, its buildings
 *  as they stand, its walls, stalls, docks and fields. @param {any} town generateBakedTown's */
export function layoutOfTown(town) {
  const kindOf = (/** @type {string} */ kind) => (kind === 'main' ? 'road' : kind === 'lane' ? 'lane' : 'street');
  return {
    plaza: { r: town.plaza.r },
    roads: town.roads.filter((way) => way.from !== 'approach' && way.from !== 'gateway').map((way) => ({ kind: kindOf(way.kind), width: way.width, pts: thinned(way.pts, THIN_M / PIXEL_M) })),
    buildings: town.buildings.map((b, i) => ({ key: String(i + 1), role: b.role, prefab: b.prefab, at: [b.at.x, b.at.y], dir: [b.at.dir[0], b.at.dir[1]] })),
    walls: town.features.some((feature) => feature.kind === 'wall'),
    stalls: town.features.some((feature) => feature.kind === 'stall'),
    well: town.features.some((feature) => feature.kind === 'well'),
    docks: town.docks.map((dock) => ({ at: [dock.at[0], dock.at[1]], dir: [dock.dir[0], dock.dir[1]] })),
    fields: town.features.filter((feature) => feature.kind === 'field').map((field) => ({ at: [field.at[0], field.at[1]], size: [field.size[0], field.size[1]], dir: [field.dir[0], field.dir[1]] })),
  };
}

const unitOf = (/** @type {number[]} */ vec) => { const len = Math.sqrt(vec[0] * vec[0] + vec[1] * vec[1]); return /** @type {[number, number]} */ (len > 0 ? [vec[0] / len, vec[1] / len] : [0, 1]); };
/** The ray (settlementGen.js RAYS, 7.5 degrees apart) nearest a direction: a turn is so many of them, every one exact. */
export const rayOf = (/** @type {number[]} */ dir) => { let best = -Infinity, k = 0; RAYS.forEach((ray, i) => { const dot = ray[0] * dir[0] + ray[1] * dir[1]; if (dot > best) { best = dot; k = i; } }); return k; };
/** The next building's key: one past the highest, so a key once given names one building only. @param {any} layout */
export const nextKey = (layout) => String(1 + layout.buildings.reduce((most, b) => Math.max(most, Number(b.key) || 0), 0));

/** A building placed. @param {any} layout @param {{ role: string, prefab: string, at: number[], dir: number[], yard?: boolean }} b */
export function placeBuilding(layout, b) {
  const one = { key: nextKey(layout), role: b.role, prefab: b.prefab, at: [b.at[0], b.at[1]], dir: unitOf(b.dir), ...(b.yard === false ? { yard: false } : {}) };
  return { ...layout, buildings: [...layout.buildings, one] };
}
/** Buildings moved by (dx, dy), map pixels. @param {any} layout @param {string[]} keys */
export function moveBuildings(layout, keys, dx, dy) {
  return { ...layout, buildings: layout.buildings.map((b) => (keys.includes(b.key) ? { ...b, at: [b.at[0] + dx, b.at[1] + dy] } : b)) };
}
/** A building turned `steps` rays (7.5 degrees each, negative the other way), its door's way a ray's own. */
export function turnBuilding(/** @type {any} */ layout, /** @type {string} */ key, /** @type {number} */ steps) {
  return { ...layout, buildings: layout.buildings.map((b) => (b.key === key ? { ...b, dir: [...RAYS[(((rayOf(b.dir) + steps) % 48) + 48) % 48]] } : b)) };
}
/** Buildings taken away. @param {any} layout @param {string[]} keys */
export const removeBuildings = (layout, keys) => ({ ...layout, buildings: layout.buildings.filter((b) => !keys.includes(b.key)) });
/** A building's role, prefab or yard changed. @param {any} layout @param {string} key @param {any} patch */
export const changeBuilding = (layout, key, patch) => ({ ...layout, buildings: layout.buildings.map((b) => (b.key === key ? { ...b, ...patch } : b)) });
/** A way drawn, its kind one of LAYOUT_WAYS; fewer than two points draws none. @param {any} layout @param {string} kind @param {number[][]} pts */
export function addWay(layout, kind, pts) {
  if (!LAYOUT_WAYS.includes(kind) || pts.length < 2) return layout;
  return { ...layout, roads: [...layout.roads, { kind, pts: pts.map((point) => [point[0], point[1]]) }] };
}
/** A way taken away by its index. @param {any} layout @param {number} i */
export const removeWay = (layout, i) => ({ ...layout, roads: layout.roads.filter((_, j) => j !== i) });
/** A way's corner moved: way `i`, corner `j`, to `at`. @param {any} layout @param {number} i @param {number} j @param {number[]} at */
export const moveWayPoint = (layout, i, j, at) => ({ ...layout, roads: layout.roads.map((way, k) => (k === i ? { ...way, pts: way.pts.map((point, n) => (n === j ? [at[0], at[1]] : point)) } : way)) });
/** Buildings copied (dx, dy) map pixels on, each under a new key; answers the layout and the copies' keys.
 *  @param {any} layout @param {string[]} keys */
export function copyBuildings(layout, keys, dx, dy) {
  let next = layout;
  const made = [];
  for (const b of layout.buildings.filter((one) => keys.includes(one.key))) {
    next = placeBuilding(next, { role: b.role, prefab: b.prefab, at: [b.at[0] + dx, b.at[1] + dy], dir: b.dir, yard: b.yard });
    made.push(next.buildings[next.buildings.length - 1].key);
  }
  return { layout: next, keys: made };
}
/** A field or a dock taken away by its index. @param {any} layout @param {'fields'|'docks'} list @param {number} i */
export const removeFeature = (layout, list, i) => ({ ...layout, [list]: layout[list].filter((_, j) => j !== i) });
/** The square's size, metres, within its bound. @param {any} layout @param {number} radius */
export const setPlaza = (layout, radius) => ({ ...layout, plaza: { r: Math.max(0, Math.min(PLAZA_MAX, radius)) } });
/** One of the town's switches set: walls, stalls or the well. @param {any} layout @param {'walls'|'stalls'|'well'} name @param {boolean} on */
export const setSwitch = (layout, name, on) => ({ ...layout, [name]: !!on });
/** A field laid, `size` its width and depth in metres. @param {any} layout @param {number[]} at @param {number[]} size @param {number[]} dir */
export const addField = (layout, at, size, dir) => ({ ...layout, fields: [...layout.fields, { at: [at[0], at[1]], size: [size[0], size[1]], dir: unitOf(dir) }] });
/** A dock laid out from a shore. @param {any} layout @param {number[]} at @param {number[]} dir */
export const addDock = (layout, at, dir) => ({ ...layout, docks: [...layout.docks, { at: [at[0], at[1]], dir: unitOf(dir) }] });

/** The nearest point of a polyline to (x, y), how far, in its own units, and its run there, a unit vector. @param {number[][]} pts */
function nearestOn(pts, x, y) {
  let best = { at: pts[0], d: Infinity, run: [1, 0] };
  for (let i = 1; i < pts.length; i++) {
    const a = pts[i - 1], b = pts[i], runX = b[0] - a[0], runY = b[1] - a[1], len = runX * runX + runY * runY;
    const along = len > 0 ? Math.max(0, Math.min(1, ((x - a[0]) * runX + (y - a[1]) * runY) / len)) : 0;
    const at = [a[0] + runX * along, a[1] + runY * along], gap = Math.sqrt((at[0] - x) * (at[0] - x) + (at[1] - y) * (at[1] - y));
    if (gap < best.d) best = { at, d: gap, run: unitOf([runX, runY]) };
  }
  return best;
}
/** The way a door at `at` faces to meet the nearest way, or null with none drawn. @param {any} layout @param {number[]} at */
export function facingWay(layout, at) {
  let best = null;
  for (const way of layout.roads) { const near = nearestOn(way.pts, at[0], at[1]); if (!best || near.d < best.d) best = near; }
  return best && best.d > 0 ? unitOf([best.at[0] - at[0], best.at[1] - at[1]]) : null;
}
/** A point drawn onto a way within `reach` (map pixels) - its nearest corner first, so ways meet corner to corner, else
 *  the nearest point along it, so a way may join another's side - or as it is with none so near. @param {any} layout @param {number[]} at */
export function snapToWays(layout, at, reach) {
  let best = null, bestGap = reach;
  for (const way of layout.roads) for (const point of way.pts) { const gap = Math.sqrt((point[0] - at[0]) * (point[0] - at[0]) + (point[1] - at[1]) * (point[1] - at[1])); if (gap <= bestGap) { bestGap = gap; best = point; } }
  if (best) return [best[0], best[1]];
  for (const way of layout.roads) { const near = nearestOn(way.pts, at[0], at[1]); if (near.d <= bestGap) { bestGap = near.d; best = near.at; } }
  return best ? [best[0], best[1]] : [at[0], at[1]];
}
/** The way nearest a point within `reach` (map pixels), by index, or -1. @param {any} layout @param {number[]} at */
export function wayNear(layout, at, reach) {
  let best = -1, bestGap = reach;
  layout.roads.forEach((way, i) => { const near = nearestOn(way.pts, at[0], at[1]); if (near.d <= bestGap) { bestGap = near.d; best = i; } });
  return best;
}

/** A building drawn up to the way nearest `at`, as a strategy game's piece snaps to a road: its door turned to the way (a
 *  ray's own), its front `setback` metres off the way's edge, on the side `at` is. Null with no way within `reach` metres
 *  of its edge. @param {any} spec @param {any} layout @param {{ footprint: number[] }} prefab @param {number[]} at */
export function streetSnap(spec, layout, prefab, at, setback, reach) {
  const local = (/** @type {number[]} */ point) => [(point[0] - spec.x) * PIXEL_M, (point[1] - spec.y) * PIXEL_M], mid = local(at);
  let best = null;
  for (const way of layout.roads) {
    const near = nearestOn(way.pts.map(local), mid[0], mid[1]), edge = near.d - (way.width ?? 4) / 2;
    if (edge <= reach && (!best || edge < best.edge)) best = { ...near, edge, half: (way.width ?? 4) / 2 };
  }
  if (!best) return null;
  const toward = best.d > 0.01 ? [best.at[0] - mid[0], best.at[1] - mid[1]] : [-best.run[1], best.run[0]], dir = RAYS[rayOf(unitOf(toward))];
  const back = best.half + setback + prefab.footprint[1] / 2, stand = [best.at[0] - dir[0] * back, best.at[1] - dir[1] * back];
  return { at: [spec.x + stand[0] / PIXEL_M, spec.y + stand[1] / PIXEL_M], dir: [dir[0], dir[1]] };
}

/** What a building at its spot meets before the laws lay it - the ghost's colour; the generator and the validator have the
 *  last word. Codes: `outside` (past the town's pixel), `water`, `steep` (its ground falls more than a terrace takes),
 *  `overlap` (another building), `way` (a way runs through it), `street` (its door farther than a door may stand from a
 *  way), `prefab` (no such).
 *  @param {any} sampler the region's @param {any} spec the town's @param {any} layout @param {any} b @param {string[]} [skip] keys not to meet */
export function ghostProblems(sampler, spec, layout, b, skip = []) {
  const prefab = PREFABS.find((one) => one.id === b.prefab);
  if (!prefab) return ['prefab'];
  const out = [], local = (/** @type {number[]} */ point) => /** @type {[number, number]} */ ([(point[0] - spec.x) * PIXEL_M, (point[1] - spec.y) * PIXEL_M]), mid = local(b.at), dir = unitOf(b.dir);
  const size = /** @type {[number, number]} */ (prefab.footprint), rect = townRectOf(mid, dir, size, 0), world = rect.corners.map(([x, y]) => [spec.x + x / PIXEL_M, spec.y + y / PIXEL_M]);
  const px = Math.floor(spec.x), py = Math.floor(spec.y);
  if (!world.every(([x, y]) => x >= px && y >= py && x < px + 1 && y < py + 1)) out.push('outside');
  if ([...world, b.at].some(([x, y]) => sampler.waterAt(x, y))) out.push('water');
  const heights = [...world, b.at].map(([x, y]) => sampler.heightAt(x, y)), fall = Math.max(...heights) - Math.min(...heights);
  if (fall > Math.max(PLINTH_M, TERRACE_M)) out.push('steep');
  const mine = townRectOf(mid, dir, size, -0.05);
  for (const other of layout.buildings) {
    if (other.key === b.key || skip.includes(other.key)) continue;
    const theirs = PREFABS.find((one) => one.id === other.prefab);
    if (theirs && overlaps(mine, townRectOf(local(other.at), unitOf(other.dir), /** @type {[number, number]} */ (theirs.footprint), -0.05))) { out.push('overlap'); break; }
  }
  if (layout.roads.some((way) => wayGap(way.pts.map(local), mine) < (way.width ?? 4) / 2)) out.push('way');
  const door = [mid[0] + (dir[0] * prefab.footprint[1]) / 2, mid[1] + (dir[1] * prefab.footprint[1]) / 2];
  const reach = Math.min(Infinity, ...layout.roads.map((way) => nearestOn(way.pts.map(local), door[0], door[1]).d - (way.width ?? 4) / 2));
  if (!(reach <= DOOR_REACH)) out.push('street');
  return out;
}

/** The spec a layout makes: the town's own, its layout the designer's. @param {any} spec @param {any} layout */
export const layoutSpec = (spec, layout) => ({ ...spec, layout });

/** A World Editor document holding towns as laid out - a package of it opens in the World Editor (packages), and the
 *  bake stands each in place of the prototype of its id, or as a new town (tools/wg2Bake.mjs --doc).
 *  @param {string} region @param {string} base the bake's print @param {any[]} specs */
export function layoutDocument(region, base, specs) {
  return specs.reduce((doc, spec) => addOp(doc, 0, { kind: 'settlement', spec }), newDoc(region, base));
}
