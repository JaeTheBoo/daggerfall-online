// @ts-check
// WG2 SETTLEMENT 2.0: WHAT A TOWN MUST BE before it is saved or
// published - every building whole (buildingRecord.js), every door within a step of a street, none floating over its
// ground or buried in it (its pads laid, its plinth, terrace or stilts accounted for) nor its door under the ground the
// stream draws, every street joined to the plaza, no building standing on another, on a way or in the water, and all of it within
// the one map pixel the streamed world stands. Answers the problems as words a designer can act on; none for a sound
// town.
import { buildingProblems, isTownOrdinal } from './buildingRecord.js';
import { townRectOf, overlaps, polyDist, wayGap, spanPoints, doorPoints, TERRACE_M, FLOAT_M, SILL_EPS } from './settlementGen.js';
import { TERRAIN_SIZE as PIXEL_M } from '../../terrain/terrainSampler.js';   // a world pixel's metres
import { groundOnPad, drawnAt } from '../padLaw.js';

/** The features a field is kept clear of, each a model at its anchor (`at`, world pixels). */
const FIELD_CLEAR = new Set(['well', 'stall', 'gate', 'dock']);
/** Whether a point (town metres) lies in an oriented rectangle (townRectOf's). */
const inRect = (/** @type {any} */ rect, /** @type {number[]} */ [x, y]) =>
  rect.axes.every((/** @type {number[]} */ axis, /** @type {number} */ k) => Math.abs((x - rect.c[0]) * axis[0] + (y - rect.c[1]) * axis[1]) <= rect.half[k]);

/** A problem's words: a way or a field through `what`, and `what` past the town's pixel. */
const runsThrough = (/** @type {string} */ what, /** @type {string} */ way) => `${what}: a ${way} runs through it`;
const leavesPixel = (/** @type {string} */ what) => `${what} leaves the town's pixel`;

/** How far a door may stand from a street's edge (m). */
export const DOOR_REACH = 6;

/** @param {import('../regionSampler.js').RegionSampler} sampler @param {ReturnType<typeof import('./settlementGen.js').generateBakedTown>} town
 *  @param {{ minted?: boolean }} [options] minted: the ids given (mintIds), so each building is checked whole */
export function settlementProblems(sampler, town, options = {}) {
  const out = [], centreX = town.centre.x, centreY = town.centre.y, pads = town.terrainOps.filter((operation) => operation.kind === 'pad');
  if (/** @type {any} */ (town).ordinal !== undefined && !isTownOrdinal(/** @type {any} */ (town).ordinal)) out.push(`ordinal ${/** @type {any} */ (town).ordinal}`);   // a town holds one from 1
  const heightAt = (x, y) => { let height = sampler.heightAt(x, y); for (const pad of pads) height = groundOnPad(pad, x, y, height); return height; };
  const toLocal = (x, y) => [(x - centreX) * PIXEL_M, (y - centreY) * PIXEL_M];
  const roads = town.roads.map((road) => ({ ...road, pts: road.pts.map(([x, y]) => toLocal(x, y)) }));
  // the streets join: each road meets the plaza or another road (one network)
  const parent = roads.map((_, i) => i), find = (i) => (parent[i] === i ? i : (parent[i] = find(parent[i])));
  const plazaR = town.plaza.r + 8;
  const hub = roads.findIndex((road) => road.pts.some(([x, y]) => Math.sqrt(x * x + y * y) <= plazaR));
  if (hub < 0 && roads.length) out.push('no road reaches the plaza');
  roads.forEach((road, i) => { if (road.pts.some(([x, y]) => Math.sqrt(x * x + y * y) <= plazaR) && hub >= 0) parent[find(i)] = find(hub); });
  for (let pass = 0; pass < 3; pass++) roads.forEach((a, i) => roads.forEach((b, j) => {
    if (i >= j || find(i) === find(j)) return;
    const [aStartX, aStartY] = a.pts[0], [bStartX, bStartY] = b.pts[0], aEnd = a.pts[a.pts.length - 1], bEnd = b.pts[b.pts.length - 1];
    const touch = polyDist(b.pts, aStartX, aStartY) <= a.width + b.width || polyDist(b.pts, ...aEnd) <= a.width + b.width || polyDist(a.pts, bStartX, bStartY) <= a.width + b.width || polyDist(a.pts, ...bEnd) <= a.width + b.width;
    if (touch) parent[find(i)] = find(j);
  }));
  roads.forEach((road, i) => { if (hub >= 0 && find(i) !== find(hub)) out.push(`road ${i} (${road.kind}) is cut off from the plaza`); });
  const rects = [], fields = town.features.filter((feature) => feature.kind === 'field').map((field) => townRectOf(toLocal(field.at[0], field.at[1]), field.dir ?? [1, 0], [field.size[1], field.size[0]], 0));
  for (const b of town.buildings) {
    const name = `${b.id ?? b.genKey} (${b.role})`;
    if (options.minted) for (const problem of buildingProblems(b)) out.push(`${name}: ${problem}`);
    const localCentre = toLocal(b.at.x, b.at.y), rect = townRectOf(localCentre, b.at.dir, b.footprint, -0.05), ground = townRectOf(localCentre, b.at.dir, b.footprint, 0);
    if (rects.some((standing) => overlaps(standing, rect))) out.push(`${name}: stands on another building`);
    rects.push(rect);
    const across = roads.find((way) => wayGap(way.pts, rect) < way.width / 2)?.kind ?? (fields.some((field) => overlaps(field, rect)) ? 'field' : null);
    if (across) out.push(runsThrough(name, across));
    // its ground: nowhere under the floor by more than its plinth may hide, nowhere over it (buried) past a step
    const heights = spanPoints(ground).map(([x, y]) => heightAt(centreX + x / PIXEL_M, centreY + y / PIXEL_M));
    const level = b.at.z, lo = Math.min(...heights), hi = Math.max(...heights), stilts = b.ground?.kind === 'stilts', terrace = b.ground?.kind === 'terrace';
    if (!stilts && !terrace && level - lo > FLOAT_M) out.push(`${name}: floats ${(level - lo).toFixed(1)} m over its ground`);
    if (!stilts && !terrace && hi - level > 0.3) out.push(`${name}: buried ${(hi - level).toFixed(1)} m`);
    if (terrace && (hi - lo > TERRACE_M * 1.6 + 0.01 || !town.terrainOps.some((operation) => operation.kind === 'pad' && operation.at[0] === b.at.x && operation.at[1] === b.at.y))) out.push(`${name}: a terrace without its pad`);
    if (!stilts && b.doors.length) for (const [x, y] of doorPoints(localCentre, b.at.dir, b.footprint)) {
      const over = drawnAt(heightAt, centreX + x / PIXEL_M, centreY + y / PIXEL_M) - level;
      if (over > SILL_EPS) { out.push(`${name}: its door is buried ${over.toFixed(2)} m in the drawn ground`); break; }
    }
    if (!stilts && rect.corners.some(([x, y]) => sampler.waterAt(centreX + x / PIXEL_M, centreY + y / PIXEL_M))) out.push(`${name}: stands in the water`);
    // its door: on the street side, within reach of a street
    for (const door of b.doors) {
      const [dx, dy] = toLocal(door.x, door.y), reach = Math.min(...roads.map((road) => polyDist(road.pts, dx, dy) - road.width / 2));
      if (!(reach <= DOOR_REACH)) out.push(`${name}: its door is ${reach.toFixed(1)} m from a street`);
    }
  }
  // the streamed world stands a town as one map pixel's location: every building and road inside the centre's pixel
  const px = Math.floor(centreX), py = Math.floor(centreY), inPixel = (x, y) => x >= px && y >= py && x < px + 1 && y < py + 1;
  for (const b of town.buildings) if (!townRectOf(toLocal(b.at.x, b.at.y), b.at.dir, b.footprint, 0).corners.every(([x, y]) => inPixel(centreX + x / PIXEL_M, centreY + y / PIXEL_M))) out.push(`${b.id ?? b.genKey}: outside the town's pixel`);
  for (const road of town.roads) if (!road.pts.every(([x, y]) => inPixel(x, y))) { out.push(leavesPixel(`a ${road.kind}`)); break; }
  // its fields too (a plant past the pixel is never drawn), each clear of every well, stall, gate and dock (a building's
  // checked with the ways above)
  for (const rect of fields) {
    if (!rect.corners.every(([x, y]) => inPixel(centreX + x / PIXEL_M, centreY + y / PIXEL_M))) out.push(leavesPixel('a field'));
    for (const feature of town.features) if (FIELD_CLEAR.has(feature.kind) && inRect(rect, toLocal(feature.at[0], feature.at[1]))) out.push(runsThrough(`the ${feature.kind}`, 'field'));
  }
  // its models stand on the region's ground alone, so the region holds the whole of its pixel: in the edge band the
  // streamed ground is eased into the world's and would stand off them
  const corners = [[px, py], [px + 1, py], [px, py + 1], [px + 1, py + 1]];
  if (corners.some(([x, y]) => !(sampler.owns(x, y) && sampler.weight(x, y) >= 1))) out.push("its pixel is in the region's blend band, where the ground is not the region's alone");
  const roles = new Set(town.buildings.map((b) => b.role));
  for (const feature of town.features) if (feature.kind === 'well') roles.add('well');
  for (const need of town.services ?? []) if (!roles.has(need === 'store' ? 'shop' : need)) out.push(`no ${need}`);
  if (town.docks?.length === 0 && ['port', 'riverTown', 'stiltVillage'].includes(town.type)) out.push('a water town with no dock');
  return out;
}
