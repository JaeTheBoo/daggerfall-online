// WG2 SETTLEMENT 2.0: A TOWN MADE FROM ITS GROUND, in the stages the
// specification names - A the site and its footprint, B its entrances, plaza and main roads, C its districts, D its
// streets, E its plots, F its buildings, G the wells, markets, walls, docks, fields and gardens - each reading the
// land through a region's sampler (regionSampler.js). The culture's style (data/styles.json) changes the geometry, not
// only the look: a courtyard town's short lanes, a terraced town's contour streets, a stilt village's boardwalks. Every
// building stands on its ground: levelled, terraced with a wall, or raised on stilts - recorded as terrain operations,
// so the same seed makes the same town and the same ground. No RMB block is read.
import STYLES_JSON from '../data/styles.json' with { type: 'json' };
import TYPES_JSON from '../data/settlementTypes.json' with { type: 'json' };
import PREFABS_JSON from '../data/prefabs.json' with { type: 'json' };
import { rand01, seedOf, noise2, smoothExact } from '../exact.js';
import { CellHeap } from '../gridOps.js';
import { WATER_KIND } from '../hydrology.js';
import { BUILDING_ROLES } from './buildingRecord.js';
import { TERRAIN_SIZE as PIXEL_M } from '../../terrain/terrainSampler.js';   // a world pixel's metres
import { pointInRing } from '../../settlement/settlementGeometry.js';   // even-odd, [x, y] points
import { worldPixelKey } from '../../worldWide/worldGrid.js';
import { groundOnPad, padReach, drawnAt, DRAWN_NODES, PAD_MARGIN_M, STAIR_M } from '../padLaw.js';

export const STYLES = Object.freeze(STYLES_JSON.styles);
export const SETTLEMENT_KINDS = Object.freeze(TYPES_JSON.types);
export const PREFABS = Object.freeze(PREFABS_JSON.prefabs);
export const PREFAB_BUDGETS = Object.freeze(PREFABS_JSON.budgets);
export const townStyleOf = (k) => STYLES.find((style) => style.key === k) ?? null;
export const typeOf = (k) => SETTLEMENT_KINDS.find((settlementKind) => settlementKind.key === k) ?? null;

/** The farthest a door stands from its street's edge where its plot lets its building forward (m): within the
 *  validator's reach (settlementValidate.js DOOR_REACH) with a stair's room to spare. */
export const DOOR_STREET_M = 4.5;
/** The least a stair's tread is drawn in to, where its street stands near its door (m). */
export const STAIR_TREAD_LEAST_M = 0.22;
/** How many of a service's best plots are tried, grown to its own building, before a house stands for it. */
export const SERVICE_TRIES = 8;
/** How near water a field on barren ground must lie, metres. */
export const FIELD_WATER_M = 160;
/** A market stall's ground, [across, along its facing] metres, its middle STALL_BACK behind its anchor: the counter, its
 *  posts and its awning (settle2Features.js), shut to the walkers in the streamed town (settle2Blocks.js featureClosed). */
export const STALL_FOOT = Object.freeze([2.8, 2.4]), STALL_BACK = 0.4;
/** How far a town's wall stands out from what it holds, and the length of each of its pieces, metres. */
export const WALL_MARGIN = 8, WALL_PIECE = 24;
/** Each point grown `margin` round, eight ways out: an octagon's corners each. */
function grownOctagons(points, margin) {
  const grown = [];
  for (const [x, y] of points) for (let k = 0; k < 48; k += 6) grown.push([x + RAYS[k][0] * margin, y + RAYS[k][1] * margin]);
  return grown;
}
/** The convex hull of points each grown `margin` round (eight ways out), in turn round it: cross products alone. */
export function wallHull(points, margin) {
  const pts = grownOctagons(points, margin).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const cross = (origin, a, b) => (a[0] - origin[0]) * (b[1] - origin[1]) - (a[1] - origin[1]) * (b[0] - origin[0]);
  const lower = [], upper = [];
  for (const point of pts) { while (lower.length >= 2 && cross(lower[lower.length - 2], lower[lower.length - 1], point) <= 0) lower.pop(); lower.push(point); }
  for (let i = pts.length - 1; i >= 0; i--) { const point = pts[i]; while (upper.length >= 2 && cross(upper[upper.length - 2], upper[upper.length - 1], point) <= 0) upper.pop(); upper.push(point); }
  return [...lower.slice(0, -1), ...upper.slice(0, -1)];
}
/** A wall's dig: an edge longer than `least` metres is cut in to the nearest grown point within its length over `ratio`
 *  of it, and a notch of less than `fill` square metres is filled again. The cosine of a sixteenth turn: how near a grown
 *  octagon's edge comes to the point it grew from. */
export const WALL_DIG = Object.freeze({ least: 24, ratio: 2, fill: 600 });
const OCTAGON_IN = 0.9238795325112867;
const cross2 = (/** @type {number[]} */ origin, /** @type {number[]} */ a, /** @type {number[]} */ b) => (a[0] - origin[0]) * (b[1] - origin[1]) - (a[1] - origin[1]) * (b[0] - origin[0]);
/** The squared distance from a point to a segment. */
function pointSeg2(/** @type {number[]} */ point, /** @type {number[]} */ a, /** @type {number[]} */ b) {
  const runX = b[0] - a[0], runY = b[1] - a[1], len2 = runX * runX + runY * runY;
  const share = len2 > 0 ? Math.max(0, Math.min(1, ((point[0] - a[0]) * runX + (point[1] - a[1]) * runY) / len2)) : 0;
  const offX = point[0] - a[0] - runX * share, offY = point[1] - a[1] - runY * share;
  return offX * offX + offY * offY;
}
/** Whether two segments cross at a point inside both. */
const segsCross = (/** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number[]} */ start, /** @type {number[]} */ end) => cross2(a, b, start) * cross2(a, b, end) < 0 && cross2(start, end, a) * cross2(start, end, b) < 0;
/** The squared distance between two segments: none where they cross. */
const segSeg2 = (/** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number[]} */ start, /** @type {number[]} */ end) =>
  segsCross(a, b, start, end) ? 0 : Math.min(pointSeg2(a, start, end), pointSeg2(b, start, end), pointSeg2(start, a, b), pointSeg2(end, a, b));
/**
 * A WALL'S RING: the hull of `points` grown `margin` round (wallHull), dug in where it spans empty ground, so a bent
 * town's wall follows its bend. Each edge longer than WALL_DIG.least is cut in to the nearest grown point inside the ring
 * whose foot falls on the edge, within the edge's length over WALL_DIG.ratio, where the two new edges cross no other,
 * keep the grown octagon's clearance from every segment of `keep` (what is built: [a, b], a point as [p, p]) and cut
 * nothing of it off. In turn round it, as the hull is; the same ring for the same points (ties to the lowest index).
 * @param {number[][]} points @param {number[][][]} keep @param {number} margin
 */
export function wallRing(points, keep, margin) {
  const ring = wallHull(points, margin), grown = grownOctagons(points, margin), clear = margin * OCTAGON_IN - 0.001, clear2 = clear * clear;   // a millimetre for the rounding of an octagon's own edge
  const used = new Set(ring.map((point) => `${point[0]},${point[1]}`));
  const crossesRing = (/** @type {number[]} */ from, /** @type {number[]} */ to) => ring.some((point, i) => segsCross(from, to, point, ring[(i + 1) % ring.length]));
  const cutsOff = (/** @type {number[]} */ a, /** @type {number[]} */ dug, /** @type {number[]} */ b) =>
    keep.some((segment) => segment.some((end) => cross2(a, dug, end) < 0 && cross2(dug, b, end) < 0 && cross2(b, a, end) < 0));
  for (let i = 0, guard = 0; i < ring.length && guard < 4 * grown.length; guard++) {
    const a = ring[i], b = ring[(i + 1) % ring.length], runX = b[0] - a[0], runY = b[1] - a[1], len2 = runX * runX + runY * runY;
    const reach2 = len2 / (WALL_DIG.ratio * WALL_DIG.ratio);
    const found = [];
    if (len2 > WALL_DIG.least * WALL_DIG.least)
      grown.forEach((candidate, k) => {
        const along = (candidate[0] - a[0]) * runX + (candidate[1] - a[1]) * runY, side = cross2(a, b, candidate);
        if (along <= 0 || along >= len2 || side <= 0 || (side * side) / len2 >= reach2 || used.has(`${candidate[0]},${candidate[1]}`)) return;
        found.push([(side * side) / len2, k]);
      });
    found.sort((one, other) => one[0] - other[0] || one[1] - other[1]);
    const dig = found.map(([, k]) => grown[k]).find((candidate) => pointInRing(candidate, ring) && !crossesRing(a, candidate) && !crossesRing(candidate, b) && !cutsOff(a, candidate, b)
      && keep.every(([from, to]) => segSeg2(a, candidate, from, to) >= clear2 && segSeg2(candidate, b, from, to) >= clear2));
    if (!dig) { i++; continue; }
    ring.splice(i + 1, 0, dig);
    used.add(`${dig[0]},${dig[1]}`);
  }
  // then each notch of less than WALL_DIG.fill square metres filled again, the least first: the wall runs past the gaps
  // between its houses and follows only a bend. A notch is outside the ring, so filling it keeps all inside and every
  // clearance.
  for (;;) {
    let best = -1, least = 2 * WALL_DIG.fill;
    for (let i = 0; i < ring.length && ring.length > 3; i++) {
      const before = ring[(i + ring.length - 1) % ring.length], at = ring[i], after = ring[(i + 1) % ring.length], turn = cross2(before, at, after);
      if (turn < 0 && -turn < least && !crossesRing(before, after)) { best = i; least = -turn; }   // a notch turns right
    }
    if (best < 0) return ring;
    ring.splice(best, 1);
  }
}
/** Whether a point lies in a convex hull (wallHull's turn). */
export function inHull(hull, x, y) {
  for (let i = 0; i < hull.length; i++) {
    const a = hull[i], b = hull[(i + 1) % hull.length];
    if ((b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) < 0) return false;
  }
  return true;
}
/** How far out along a unit ray from the origin a convex hull (wallHull's) reaches: its farthest crossing, 0 for none.
 *  Cross products alone. */
export function hullRayReach(hull, ray) {
  let best = 0;
  for (let i = 0; i < hull.length; i++) {
    const a = hull[i], b = hull[(i + 1) % hull.length], edgeX = b[0] - a[0], edgeY = b[1] - a[1], den = ray[0] * edgeY - ray[1] * edgeX;
    if (den === 0) continue;
    const out = (a[0] * edgeY - a[1] * edgeX) / den, across = (a[0] * ray[1] - a[1] * ray[0]) / den;
    if (out > best && across >= 0 && across <= 1) best = out;
  }
  return best;
}
/** A house's yard: the least room its plot leaves round it for one, its wall's height, the gap at its door, its longest
 *  piece (so a wall on a slope steps with it), and a path's width and least length, metres. */
export const YARD = Object.freeze({ room: 1.5, height: 1.1, gap: 3, piece: 4, path: 1.4, least: 1 });
/** A spine's footprint: its reach along its axis and across it, of the type's radius. */
export const SPINE_PLAN = Object.freeze({ long: 1.3, wide: 0.55 });
/** The rays a footprint is cast along: 48 unit vectors, made by turning one by 7.5 degrees (its cosine and sine as
 *  literals: exact). */
export const RAYS = (() => {
  const cosine = 0.9914448613738104, sine = 0.13052619222005157, out = [];
  let x = 1, y = 0;
  for (let k = 0; k < 48; k++) { out.push([x, y]); [x, y] = [x * cosine - y * sine, x * sine + y * cosine]; }
  return out;
})();
/** Steps and limits, metres. */
export const RAY_STEP = 6;
export const GRID_M = 6;
export const STREET_STEP = 8;
/** The steepest ground a street climbs and a plot stands on unterraced; a terraced style's (rise over run). */
export const STREET_SLOPE = 0.22;
export const TERRACED_SLOPE = 0.38;
/** The most a plot's corners may differ and be levelled on a plinth, and terraced with a retaining wall (m). */
export const PLINTH_M = 1.2;
export const TERRACE_M = 5;
export const STILTS_M = 2.5;
/** How far a plinth may stand over its lowest corner (m). */
export const FLOAT_M = PLINTH_M + 0.4;
/** A door's sill is read across its width (half of it, m) just outside it, and may stand that much under the drawn ground. */
export const DOOR_HALF_M = 1, DOOR_OUT_M = 0.3, SILL_EPS = 0.02;

/** @typedef {{ id: string, name: string, type: string, style: string, x: number, y: number, seed: number, mapId?: number,
 *   regenerate?: string[], keep?: any, variant?: number }} SettlementSpec x, y: the centre, world pixels */

/**
 * Make a settlement: footprint, plaza, entrances, roads, districts, plots, buildings (ids unminted: mintIds gives them),
 * features and terrain operations. `keep` and `regenerate` make again only those districts, on the seed's own shape,
 * roads and districts, so the streets kept round them still meet them; `variant` draws their plots and buildings.
 * @param {import('../regionSampler.js').RegionSampler} sampler @param {SettlementSpec} spec
 */
export function generateBakedTown(sampler, spec) {
  const type = typeOf(spec.type), style = townStyleOf(spec.style);
  if (!type || !style) throw new Error(`settlement ${spec.id}: type ${spec.type} or style ${spec.style} unknown`);
  const seed = seedOf(spec.seed, spec.id), centreX = spec.x, centreY = spec.y;
  const draw = spec.keep && spec.regenerate?.length && spec.variant ? seedOf(spec.seed, `${spec.id}#${spec.variant}`) : seed;
  const toWorld = (localX, localY) => [centreX + localX / PIXEL_M, centreY + localY / PIXEL_M];
  // the ground with every pad laid so far: a later building stands on what the earlier ones left (padLaw.js)
  const pads = [];
  const groundW = (x, y) => { let height = sampler.heightAt(x, y); for (const pad of pads) height = groundOnPad(pad, x, y, height); return height; };
  const ground = (localX, localY) => groundW(...toWorld(localX, localY));
  // each door's sill (doorSillLevel): no later pad may raise the drawn ground over one
  /** @type {{ pts: number[][], level: number }[]} */
  const sills = [];
  const wetAt = (localX, localY) => { const e = /** @type {any} */ (sampler.env(...toWorld(localX, localY))); return !!(e.water & WATER_KIND.wetland); };
  const waterAt = (localX, localY) => !!sampler.waterAt(...toWorld(localX, localY));
  /** Water, or a channel's bank (a ray's step must not jump a narrow river). */
  const shoreAt = (localX, localY) => { if (waterAt(localX, localY)) return true; const course = sampler.channel(...toWorld(localX, localY)); return !!course && course.d < course.half + RAY_STEP / 2; };
  const slopeAt = (localX, localY) => sampler.slopeAt(...toWorld(localX, localY));
  const maxSlope = style.layout === 'terraced' ? TERRACED_SLOPE : STREET_SLOPE;
  const overWater = style.raised;
  const townRadius = type.radius * (0.85 + 0.3 * rand01(seed, 1));
  // A DESIGNER'S LAYOUT (spec.layout, scenes/townLayoutEditor.js): its square, its roads, its buildings, its walls, docks
  // and fields placed by hand, every other law the generator's own - the footing, the terraces, the sills, the stairs,
  // the yards, the paths, the wall's ring and its gates. Its pieces in the world's frame, its square at the town's centre.
  const authored = spec.layout ?? null;
  const built = authored ? authoredLayout(authored) : null;

  // ── THE PLAN (data/settlementTypes.json `plan`): a ring round its plaza; a spine along the land's contour, long and
  // narrow, its way through it end to end; a waterfront along its shore, its quay the spine (a spine where no shore is
  // near). The spine's ends are where its ways in stand.
  let axis = null;
  if (!authored && type.plan === 'waterfront' && !overWater) {
    let shoreRay = -1, near = Infinity;
    for (let k = 0; k < 48; k++) for (let out = RAY_STEP; out <= townRadius && out < near; out += RAY_STEP) if (shoreAt(RAYS[k][0] * out, RAYS[k][1] * out)) { near = out; shoreRay = k; }
    if (shoreRay >= 0) axis = [-RAYS[shoreRay][1], RAYS[shoreRay][0]];
  }
  if (!authored && !axis && (type.plan === 'spine' || type.plan === 'waterfront')) {
    const eastward = ground(8, 0) - ground(-8, 0), northward = ground(0, 8) - ground(0, -8), fall = Math.sqrt(eastward * eastward + northward * northward);
    axis = fall > 0.2 ? [-northward / fall, eastward / fall] : RAYS[Math.floor(rand01(seed, 5) * 48)];
  }
  /** How far a ray reaches of the plan's own: 1 on a ring; on a spine, an ellipse long along its axis. */
  const shapeOf = (ray) => {
    if (!axis) return 1;
    const along = ray[0] * axis[0] + ray[1] * axis[1], along2 = along * along;
    return 1 / Math.sqrt(along2 / (SPINE_PLAN.long * SPINE_PLAN.long) + (1 - along2) / (SPINE_PLAN.wide * SPINE_PLAN.wide));
  };

  // ── A: THE FOOTPRINT - each ray out until water (a raised style's boardwalks go on over it), too steep, or its reach
  const reach = built ? built.reach : RAYS.map((ray, k) => {
    const lim = townRadius * (0.8 + 0.4 * (0.5 + 0.5 * noise2(seed, k * 0.37, 1.7))) * shapeOf(ray);
    let reached = 0, stop = 'reach', shore = 0;
    for (let distance = RAY_STEP; distance <= lim; distance += RAY_STEP) {
      const localX = ray[0] * distance, localY = ray[1] * distance;
      if (!sampler.owns(...toWorld(localX, localY))) { stop = 'edge'; break; }
      if (!shore && shoreAt(localX, localY)) shore = distance;
      if (shore && !overWater) { stop = 'water'; break; }
      if (slopeAt(localX, localY) > maxSlope * 1.6) { stop = 'steep'; break; }
      reached = distance;
    }
    return { r: reached, stop, shore };
  });
  const radii = built ? reach.map((one) => one.r) : reach.map((_, k) => Math.max(RAY_STEP * 2, (reach[(k + 47) % 48].r + 2 * reach[k].r + reach[(k + 1) % 48].r) / 4));
  const footprint = RAYS.map((ray, k) => toWorld(ray[0] * radii[k], ray[1] * radii[k]));
  const rayOf = (localX, localY) => {   // the ray nearest a direction: the largest dot product (no angle)
    let best = 0, bestRay = 0;
    const length = Math.sqrt(localX * localX + localY * localY) || 1;
    for (let k = 0; k < 48; k++) { const dot = (RAYS[k][0] * localX + RAYS[k][1] * localY) / length; if (dot > best) { best = dot; bestRay = k; } }
    return bestRay;
  };
  const inside = (localX, localY, margin = 0) => { const k = rayOf(localX, localY); return Math.sqrt(localX * localX + localY * localY) <= radii[k] + margin; };

  // ── B: THE PLAZA, THE ENTRANCES, THE MAIN ROADS
  const plaza = { r: built ? built.plazaR : Math.min(30, 10 + type.radius / 14), level: ground(0, 0) };
  const docks = built ? built.docks : [], entrances = built ? built.entrances : [];
  if (!built && type.docks) {
    let dockRay = -1;
    for (let k = 0; k < 48; k++) if (reach[k].shore && (dockRay < 0 || reach[k].shore < reach[dockRay].shore)) dockRay = k;
    if (dockRay >= 0) docks.push({ k: dockRay, at: [RAYS[dockRay][0] * reach[dockRay].shore, RAYS[dockRay][1] * reach[dockRay].shore], dir: RAYS[dockRay] });
  }
  const endOf = (k) => { if (!axis) return 0; const a = RAYS[k][0] * axis[0] + RAYS[k][1] * axis[1]; return a * a * a * a; };   // a spine's ways in at its ends
  const scoreRay = (k) => radii[k] / townRadius - slopeAt(RAYS[k][0] * radii[k], RAYS[k][1] * radii[k]) * 2 + 0.3 * rand01(seed, 2, k) - (reach[k].stop === 'water' ? 1 : 0) + 2 * endOf(k);
  const order = [...Array(48).keys()].sort((a, b) => scoreRay(b) - scoreRay(a) || a - b);
  const sep = Math.floor(48 / (type.entrances + 1));
  for (const k of built ? [] : order) {
    if (entrances.length >= type.entrances) break;
    if (reach[k].stop === 'water' || entrances.some((e) => Math.min(Math.abs(e.k - k), 48 - Math.abs(e.k - k)) < sep) || docks.some((dock) => dock.k === k)) continue;   // never a way in off the shore
    entrances.push({ k, at: [RAYS[k][0] * radii[k], RAYS[k][1] * radii[k]], dir: RAYS[k] });
  }
  const grid = costGrid(townRadius + 40, (localX, localY) => {
    if (waterAt(localX, localY)) return overWater ? 4 : 60;
    const slope = slopeAt(localX, localY);
    return 1 + 40 * slope * slope + (slope > maxSlope ? 30 : 0) + (wetAt(localX, localY) && !overWater ? 3 : 0);
  });
  const roads = built ? built.roads : [];
  for (const e of built ? [] : [...entrances, ...docks]) {
    const path = aStar(grid, e.at, [0, 0], plaza.r);
    if (path.length > 1) roads.push({ kind: 'main', width: style.street, pts: smooth(path), from: e === docks[0] ? 'dock' : 'gate' });
  }

  // ── C: THE DISTRICTS - each kind's seeds where its rule says, the ground to the nearest seed
  const lattice = [];
  for (let localY = -townRadius; localY <= townRadius; localY += 20) for (let localX = -townRadius; localX <= townRadius; localX += 20) if (inside(localX, localY, -4) && !waterAt(localX, localY)) lattice.push([localX, localY]);
  const nearRoad = (localX, localY) => { let nearest = Infinity; for (const road of roads) nearest = Math.min(nearest, polyDist(road.pts, localX, localY)); return nearest; };
  const rule = {
    commercial: (point) => -Math.sqrt(point[0] * point[0] + point[1] * point[1]) / townRadius - nearRoad(...point) / 60,
    religious: (point) => (ground(...point) - plaza.level) / 40 - Math.sqrt(point[0] * point[0] + point[1] * point[1]) / townRadius,
    military: (point) => (ground(...point) - plaza.level) / 30 - Math.min(...entrances.map((e) => Math.sqrt(square(e.at[0] - point[0]) + square(e.at[1] - point[1]))), townRadius) / townRadius,
    industrial: (point) => Math.sqrt(point[0] * point[0] + point[1] * point[1]) / townRadius - (sampler.waterNear(...toWorld(...point), 160) < 160 ? -0.6 : 0),
    agricultural: (point) => Math.sqrt(point[0] * point[0] + point[1] * point[1]) / townRadius + /** @type {any} */ (sampler.env(...toWorld(...point))).fertility,
    residential: (point) => rand01(seed, 9, Math.round(point[0]), Math.round(point[1])),
  };
  const districts = [];
  const districtScale = Math.max(3, Math.round(townRadius / 40));
  for (const kind of built ? [] : Object.keys(type.districts).sort()) {
    const n = Math.max(1, Math.round(type.districts[kind] * districtScale));
    const ranked = lattice.map((point, i) => ({ p: point, v: rule[kind] ? rule[kind](point) : 0, i })).sort((a, b) => b.v - a.v || a.i - b.i);
    let placed = 0;
    for (const candidate of ranked) {
      if (placed >= n) break;
      if (districts.some((district) => square(district.at[0] - candidate.p[0]) + square(district.at[1] - candidate.p[1]) < square(townRadius / 3))) continue;
      districts.push({ key: `${kind}-${placed}`, kind, at: candidate.p });
      placed++;
    }
  }
  if (!districts.length) districts.push({ key: 'residential-0', kind: 'residential', at: [0, 0] });
  const districtOf = (localX, localY) => {
    const warpedX = localX + 12 * noise2(seed + 3, localX / 60, localY / 60), warpedY = localY + 12 * noise2(seed + 4, localX / 60, localY / 60);
    let best = Infinity, nearest = districts[0];
    for (const district of districts) { const distanceSquared = square(district.at[0] - warpedX) + square(district.at[1] - warpedY); if (distanceSquared < best) { best = distanceSquared; nearest = district; } }
    return nearest;
  };

  // ── D: THE STREETS - from the main roads every `spacing`, turned toward the contour by the style's bend, until the
  // footprint, water, a steep or another street stops them; a radial town's rings; a grid town's cross streets
  const regen = new Set(spec.regenerate ?? []), keep = spec.keep && regen.size ? spec.keep : null;
  const keptStreets = keep ? keep.roads.filter((road) => road.kind !== 'main' && !regen.has(road.district)) : [];
  const streets = built ? built.streets : [...keptStreets.map((road) => ({ ...road, pts: road.pts.map(([x, y]) => toLocal(x, y)) }))];
  const allRoads = () => [...roads, ...streets];
  const near = (localX, localY, gap, except) => allRoads().some((road) => road !== except && polyDist(road.pts, localX, localY) < gap);
  const laneW = style.layout === 'courtyard' ? style.lane : (style.street + style.lane) / 2;
  const maxLen = style.layout === 'courtyard' ? style.spacing * 1.4 : townRadius;
  const march = (start, dir, parent, district) => {
    const pts = [start];
    let [x, y] = start, [dx, dy] = dir;
    for (let len = 0; len < maxLen; len += STREET_STEP) {
      const slopeVector = gradient(ground, x, y), steepness = Math.sqrt(slopeVector[0] * slopeVector[0] + slopeVector[1] * slopeVector[1]);
      if (steepness > 1e-6 && style.bend > 0) {
        let contourX = -slopeVector[1] / steepness, contourY = slopeVector[0] / steepness;
        if (contourX * dx + contourY * dy < 0) { contourX = -contourX; contourY = -contourY; }
        const b = style.bend * smoothExact(0.02, 0.12, steepness);
        dx += (contourX - dx) * b; dy += (contourY - dy) * b;
        const length = Math.sqrt(dx * dx + dy * dy); dx /= length; dy /= length;
      }
      const nextX = x + dx * STREET_STEP, nextY = y + dy * STREET_STEP;
      if (!inside(nextX, nextY, -3) || (waterAt(nextX, nextY) && !overWater) || slopeAt(nextX, nextY) > maxSlope) break;
      if (len > STREET_STEP && near(nextX, nextY, style.spacing * 0.45, parent)) break;
      if (Math.sqrt(nextX * nextX + nextY * nextY) < plaza.r) break;
      if (districtOf(nextX, nextY).key !== district) break;
      x = nextX; y = nextY; pts.push([x, y]);
    }
    return pts;
  };
  for (const road of built ? [] : roads) {
    const along = resample(road.pts, style.spacing);
    along.forEach((sample, i) => {
      if (i === 0 || Math.sqrt(sample.x * sample.x + sample.y * sample.y) < plaza.r + style.spacing * 0.5) return;
      for (const side of [1, -1]) {
        const start = [sample.x + side * -sample.ty * (road.width / 2 + 1), sample.y + side * sample.tx * (road.width / 2 + 1)], district = districtOf(...start);
        if (keep && !regen.has(district.key)) continue;
        const pts = march(start, [side * -sample.ty, side * sample.tx], road, district.key);
        if (pts.length > 2) streets.push({ kind: overWater && pts.some(([x, y]) => waterAt(x, y) || wetAt(x, y)) ? 'boardwalk' : style.layout === 'courtyard' ? 'lane' : 'street', width: laneW, pts, district: district.key });
      }
    });
  }
  if (!built && (style.layout === 'radial' || style.layout === 'grid')) {
    for (const street of [...streets]) {
      if (street.pts.length < 4) continue;
      for (const sample of resample(street.pts, style.spacing).slice(1)) {
        for (const side of [1, -1]) {
          const start = [sample.x + side * -sample.ty * (street.width / 2 + 1), sample.y + side * sample.tx * (street.width / 2 + 1)], district = districtOf(...start);
          if (keep && !regen.has(district.key)) continue;
          const pts = march(start, [side * -sample.ty, side * sample.tx], street, district.key);
          if (pts.length > 2) streets.push({ kind: 'street', width: laneW, pts, district: district.key });
        }
      }
    }
  }

  // ── E, F: THE PLOTS AND THEIR BUILDINGS - along every road and street, both sides, each plot standing on its ground
  const placed = keep ? keep.buildings.filter((b) => !regen.has(b.district)).map((b) => ({ ...b, rect: townRectOf(toLocal(b.at.x, b.at.y), b.at.dir, b.footprint, 0) })) : [];
  const features = keep ? keep.features.filter((feature) => !regen.has(feature.district)) : [];
  const ops = keep ? keep.terrainOps.filter((operation) => !regen.has(operation.district)) : [];
  pads.push(...ops.filter((operation) => operation.kind === 'pad'));
  for (const b of placed) if (b.doors.length && b.ground?.kind !== 'stilts') sills.push({ pts: doorPoints(b.rect.c, b.at.dir, b.footprint).map((point) => toWorld(...point)), level: b.at.z });
  const made = [];
  const plotOk = (rect) => !placed.some((b) => overlaps(b.rect, rect)) && !made.some((b) => overlaps(b.rect, rect));
  const [pw0, pw1] = style.plot[0], [pd0, pd1] = style.plot[1];
  if (built) made.push(...built.plots(standOn, districts[0]));
  (built ? [] : allRoads()).forEach((road, roadIndex) => {
    const along = resample(road.pts, (pw0 + pw1) / 2 + 2);
    along.forEach((sample, i) => {
      for (const side of [1, -1]) {
        const widthDraw = rand01(draw, 11, roadIndex, i, side + 2), w = pw0 + (pw1 - pw0) * widthDraw, depth = pd0 + (pd1 - pd0) * rand01(draw, 12, roadIndex, i, side + 2);
        const normalX = side * -sample.ty, normalY = side * sample.tx, off = road.width / 2 + style.setback + depth / 2;
        const centre = [sample.x + normalX * off, sample.y + normalY * off], dir = /** @type {[number, number]} */ ([-normalX, -normalY]);
        const dist = districtOf(...centre);
        if (keep && !regen.has(dist.key)) continue;
        if (Math.sqrt(centre[0] * centre[0] + centre[1] * centre[1]) < plaza.r + depth / 2 || !inside(...centre, -2)) continue;
        const rect = townRectOf(centre, dir, [w, depth], 1), bare = townRectOf(centre, dir, [w, depth], 0);
        if (!plotOk(rect)) continue;
        if (allRoads().some((way) => wayGap(way.pts, bare) < way.width / 2 + 0.2)) continue;   // no way through it, nor beside it
        if (!standOn(bare)) continue;   // a plot that cannot stand any building
        made.push({ c: centre, dir, w, d: depth, rect, stand: standOn(bare), district: dist, genKey: `${dist.key}:${roadIndex}:${i}:${side}` });
      }
    });
  });
  /** How a plot stands: on a plinth, terraced, or raised; null where it cannot. */
  function standOn(rect) {
    const pts = spanPoints(rect), heights = pts.map(([x, y]) => ground(x, y)), lo = Math.min(...heights), hi = Math.max(...heights);
    const wet = pts.some(([x, y]) => waterAt(x, y) || wetAt(x, y));
    if (overWater && wet) {
      let top = hi;
      for (const [x, y] of pts) { const w = sampler.waterAt(...toWorld(x, y)); if (w) top = Math.max(top, w.surface); }
      return { kind: 'stilts', level: top + STILTS_M, lo };
    }
    if (pts.some(([x, y]) => waterAt(x, y))) return null;
    if (hi - lo <= PLINTH_M) return { kind: 'plinth', level: hi + 0.2, lo };
    if (hi - lo <= (style.layout === 'terraced' ? TERRACE_M * 1.6 : TERRACE_M)) return { kind: 'terrace', level: (hi + lo) / 2, lo, hi };
    return null;
  }

  // the roles: the type's services first, each on the best plot for it; the rest by district
  // a service a kept district's building holds is that building's: a district made again never stands it twice
  const want = type.services.filter((svc) => !placed.some((b) => b.role === (svc === 'store' ? 'shop' : svc)));
  const roleScore = {
    tavern: (plot) => -dist0(plot.c) - (plot.district.kind === 'commercial' ? -40 : 0),
    store: (plot) => -dist0(plot.c) + (plot.district.kind === 'commercial' ? 60 : 0),
    temple: (plot) => (plot.stand.level - plaza.level) * 3 - dist0(plot.c) * 0.5 + (plot.district.kind === 'religious' ? 80 : 0),
    smith: (plot) => (plot.district.kind === 'industrial' ? 80 : 0) - dist0(plot.c) * 0.3,
    guild: (plot) => -dist0(plot.c) + (plot.district.kind === 'commercial' ? 30 : 0),
    bank: (plot) => -dist0(plot.c) + (plot.district.kind === 'commercial' ? 40 : 0),
    barracks: (plot) => (plot.district.kind === 'military' ? 80 : 0) - Math.min(...entrances.map((e) => Math.sqrt(square(e.at[0] - plot.c[0]) + square(e.at[1] - plot.c[1]))), 999) * 0.3,
    warehouse: (plot) => -(docks.length ? Math.sqrt(square(docks[0].at[0] - plot.c[0]) + square(docks[0].at[1] - plot.c[1])) : dist0(plot.c)),
    harbour: (plot) => -(docks.length ? Math.sqrt(square(docks[0].at[0] - plot.c[0]) + square(docks[0].at[1] - plot.c[1])) : dist0(plot.c)),
    mine: (plot) => (plot.stand.level - plaza.level) + (plot.district.kind === 'industrial' ? 60 : 0),
  };
  const roleOf = new Map();
  // a service's own building, never a house standing for it: the best plot its prefab fits, else the best of the next
  // few grown to its prefab - its front kept on its street, its back over the plots behind it, which give way
  const ownPrefab = (role) => PREFABS.filter((one) => one.role === role && (one.styles.includes('*') || one.styles.includes(style.key))).sort((a, b) => a.footprint[0] * a.footprint[1] - b.footprint[0] * b.footprint[1])[0] ?? null;
  const fitsOwn = (plot, role) => choosePrefab(role, style.key, plot.w, plot.d, 0)?.role === role;
  function grownFor(plot, role) {
    const prefab = ownPrefab(role);
    if (!prefab) return null;
    const wide = Math.max(plot.w, prefab.footprint[0] + 2), deep = Math.max(plot.d, prefab.footprint[1] + 2), back = (deep - plot.d) / 2;
    const mid = [plot.c[0] - plot.dir[0] * back, plot.c[1] - plot.dir[1] * back], rect = townRectOf(mid, plot.dir, [wide, deep], 1), bare = townRectOf(mid, plot.dir, [wide, deep], 0);
    const under = made.filter((other) => other !== plot && !other.gone && overlaps(other.rect, rect));
    if (!inside(...mid, -2) || under.some((other) => roleOf.has(other)) || placed.some((b) => overlaps(b.rect, rect))) return null;
    if (allRoads().some((way) => wayGap(way.pts, bare) < way.width / 2 + 0.2)) return null;
    const stand = standOn(bare);
    if (!stand) return null;
    for (const other of under) other.gone = true;
    return Object.assign(plot, { c: mid, w: wide, d: deep, rect, stand });
  }
  for (const svc of built ? [] : want) {
    if (svc === 'well') continue;
    const role = svc === 'store' ? 'shop' : svc;
    if (!BUILDING_ROLES[role]) continue;
    const score = roleScore[svc] ?? roleScore.tavern, free = made.filter((plot) => !roleOf.has(plot) && !plot.gone);
    const best = (pool) => pool.reduce((top, plot) => (!top || score(plot) > score(top) ? plot : top), null);
    const fit = best(free.filter((plot) => fitsOwn(plot, role))), ranked = fit ? [] : [...free].sort((a, b) => score(b) - score(a));
    const chosen = fit ?? ranked.slice(0, SERVICE_TRIES).reduce((got, plot) => got ?? grownFor(plot, role), null) ?? ranked[0] ?? null;
    if (chosen) roleOf.set(chosen, role);
  }
  const byDistrict = { residential: 'house', commercial: 'shop', industrial: 'smith', agricultural: 'barn', religious: 'house', military: 'barracks' };
  const buildings = [...placed.map(({ rect, ...b }) => b)], doorsOut = [], yards = [];
  made.forEach((plot, i) => {
    if (plot.gone) return;   // its ground a service's
    let role = plot.role ?? roleOf.get(plot) ?? byDistrict[plot.district.kind] ?? 'house';
    if (!plot.role && !roleOf.has(plot) && role !== 'house' && rand01(draw, 21, i) < 0.55) role = 'house';
    // a district's own trade, which the town does not need, stands in its own building alone: where none fits, a house
    if (!plot.role && !roleOf.has(plot) && role !== 'house' && !fitsOwn(plot, role)) role = 'house';
    const prefab = plot.prefab ?? choosePrefab(role, style.key, plot.w, plot.d, rand01(draw, 22, i)) ?? choosePrefab('house', style.key, plot.w, plot.d, rand01(draw, 22, i));
    if (!prefab) return;
    const prefabFootprint = /** @type {[number, number]} */ ([prefab.footprint[0], prefab.footprint[1]]);
    // the building drawn forward in its plot as far as its door needs to stand within DOOR_STREET_M of its street (never
    // past the plot's front: its setback is its stair's room); what it leaves behind is its yard
    const slack = (plot.d - prefabFootprint[1]) / 2, pull = plot.pull ?? Math.max(0, Math.min(slack, slack + style.setback - DOOR_STREET_M));
    const mid = [plot.c[0] + plot.dir[0] * pull, plot.c[1] + plot.dir[1] * pull];
    // the building stands on its own ground, sampled as the validator samples it (spanPoints)
    const found = standOn(townRectOf(mid, plot.dir, prefabFootprint, 0));
    if (!found) return;
    const [x, y] = toWorld(...mid), front = [mid[0] + plot.dir[0] * prefabFootprint[1] / 2, mid[1] + plot.dir[1] * prefabFootprint[1] / 2], [doorX, doorY] = toWorld(...front);
    const pts = prefab.doors.length && found.kind !== 'stilts' ? doorPoints(mid, plot.dir, prefabFootprint).map((point) => toWorld(...point)) : [];
    const sized = { kind: 'pad', district: plot.district.key, at: [x, y], dir: plot.dir, size: [prefabFootprint[0] + 2 * PAD_MARGIN_M, prefabFootprint[1] + 2 * PAD_MARGIN_M] };
    const stand = { ...found, level: doorSillLevel(groundW, pts, found.kind === 'terrace' ? sized : null, found.level) };
    if (stand.kind === 'plinth' && stand.level - stand.lo > FLOAT_M) return;
    if (stand.kind === 'terrace' && stand.level - stand.lo > TERRACE_M * 1.6) return;
    if (stand.kind === 'terrace' && padBuriesSill({ ...sized, level: stand.level }, sills, groundW)) return;
    plot.stand = stand;
    const level = stand.level;
    buildings.push({
      settlement: spec.id, district: plot.district.key, genKey: plot.genKey, role: prefab.role === 'house' && role !== 'house' ? role : prefab.role,
      type: BUILDING_ROLES[role].type, prefab: prefab.id, at: { x, y, z: level, dir: plot.dir }, footprint: prefabFootprint,
      storeys: Math.max(style.storeys[0], Math.min(style.storeys[1], prefab.storeys || 1)),
      doors: prefab.doors.length ? [{ x: doorX, y: doorY, z: level, dir: plot.dir }] : [], services: BUILDING_ROLES[role].services, access: BUILDING_ROLES[role].access,
      interior: { kind: role === 'well' ? 'none' : 'generated', ref: { prefab: prefab.id, seed: rand01(draw, 23, i) } },
      ground: { kind: plot.stand.kind, level },
    });
    if (pts.length) sills.push({ pts, level });
    const pad = plot.stand.kind === 'terrace' ? { ...sized, level } : null;
    const ring = pad && level - plot.stand.lo > PLINTH_M ? { kind: 'retaining', district: plot.district.key, at: [x, y], dir: plot.dir, height: level - plot.stand.lo } : null;
    if (pad) { ops.push(pad); pads.push(pad); }
    if (ring) features.push(ring);
    if (plot.stand.kind === 'stilts') features.push({ kind: 'platform', district: plot.district.key, at: [x, y], size: prefabFootprint, level, stilts: level - plot.stand.lo });
    if (plot.stand.kind !== 'stilts' && pts.length) doorsOut.push({ district: plot.district.key, at: [doorX, doorY], dir: plot.dir, front, level, street: plot.street ?? slack - pull + style.setback, pad, ring });
    if (role === 'house' && prefab.role === 'house' && plot.stand.kind !== 'stilts' && pts.length && (plot.w - prefabFootprint[0]) / 2 >= YARD.room && slack + pull >= YARD.room) yards.push({ ...plot, frontage: slack - pull >= YARD.room ? null : pull + prefabFootprint[1] / 2 });
  });
  // a door meets its ground, every pad laid: a stair from its sill wherever the ground where the stair would land - past
  // the pad's margin, a tread a step - stands more than a step off, so no door opens onto a drop and no ring gapes
  for (const door of doorsOut) {
    const landing = (out) => drawnAt(groundW, ...toWorld(...door.front.map((at, k) => at + door.dir[k] * out)));
    // a stair starts at its sill, or past its terrace's pad; its treads drawn in where its street stands near, so its foot
    // ends short of the way, never under STAIR_TREAD_LEAST_M
    const stepsFrom = (/** @type {number} */ start) => {
      const run = (treads) => Math.max(STAIR_TREAD_LEAST_M, Math.min(STAIR_M.tread, (door.street - 0.1 - start) / treads));
      let rise = door.level - landing(start + STAIR_M.tread);
      for (let k = 0; k < 2 && Math.abs(rise) > STAIR_M.rise; k++) { const treads = Math.ceil(Math.abs(rise) / STAIR_M.rise); rise = door.level - landing(start + treads * run(treads)); }
      const sill = door.level - landing(STAIR_M.tread);   // a plinth's own face: the ground at the sill's foot
      if (Math.abs(sill) > Math.abs(rise)) rise = sill;
      const treads = Math.ceil(Math.abs(rise) / STAIR_M.rise);
      return { start, rise, treads, tread: run(treads), stair: Math.abs(rise) > STAIR_M.rise };
    };
    let steps = stepsFrom(door.pad ? PAD_MARGIN_M : 0);
    // a terrace door too near its street for a stair past its pad: the pad drawn back flush with the building's face, its
    // ring open there, and the stair from the sill - a stoop onto the street
    if (door.pad && steps.stair && steps.start + steps.treads * steps.tread > door.street - 0.1) {
      door.pad.flush = true;
      if (door.ring) door.ring.flush = true;
      steps = stepsFrom(0);
    }
    const { start, rise, treads, tread, stair } = steps;
    if (stair) features.push({ kind: 'stairs', district: door.district, at: door.at, dir: door.dir, rise, treads, start, tread });
    // its path on out from the stair's foot (else its sill) to its street's edge, from its level there to the street's
    const from = stair ? start + treads * tread : start, to = door.street + 0.3;
    if (to - from >= YARD.least) {
      const start = door.front.map((at, k) => at + door.dir[k] * from), level = stair ? door.level - rise : door.level;
      features.push({ kind: 'path', district: door.district, at: toWorld(...start), dir: door.dir, length: to - from, level, rise: landing(to) - level });
    }
  }
  // a house's yard: its plot walled low on its sides and back and along its front but for a gap at its door, in short
  // pieces that step with the land, none on the water
  for (const plot of yards) {
    const n = plot.dir, across = [-n[1], n[0]], halfW = plot.w / 2, halfD = plot.d / 2;
    const corner = (a, e) => [plot.c[0] + across[0] * a + n[0] * e, plot.c[1] + across[1] * a + n[1] * e];
    // a building at its plot's front walls its back yard alone, from its front line round the sides and back
    const turns = plot.frontage === null ? [corner(-YARD.gap / 2, halfD), corner(-halfW, halfD), corner(-halfW, -halfD), corner(halfW, -halfD), corner(halfW, halfD), corner(YARD.gap / 2, halfD)]
      : [corner(-halfW, plot.frontage), corner(-halfW, -halfD), corner(halfW, -halfD), corner(halfW, plot.frontage)], pts = [turns[0]];
    for (let i = 1; i < turns.length; i++) {
      const a = turns[i - 1], b = turns[i], parts = Math.ceil(Math.sqrt(square(b[0] - a[0]) + square(b[1] - a[1])) / YARD.piece);
      for (let j = 1; j <= parts; j++) pts.push([a[0] + ((b[0] - a[0]) * j) / parts, a[1] + ((b[1] - a[1]) * j) / parts]);
    }
    const along = pts.slice(1).flatMap((b, i) => { const a = pts[i]; return [0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 1].map((k) => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]); });
    if ([pts[0], ...along].some(([x, y]) => shoreAt(x, y) || allRoads().some((way) => polyDist(way.pts, x, y) < way.width / 2 + 0.3))) continue;
    features.push({ kind: 'yard', district: plot.district.key, pts: pts.map((point) => toWorld(...point)), height: YARD.height, closed: false });
  }

  // ── G: THE PLAZA'S WELL AND MARKET, THE WALLS AND GATES, THE DOCKS, THE FIELDS, THE BRIDGES
  const [px, py] = toWorld(0, 0), approaches = [], gateways = [];
  if (!keep) {
    if (!built || (plaza.r > 0 && authored.well !== false)) features.push({ kind: 'well', district: 'plaza', at: [px, py], level: plaza.level });
    if (built ? authored.stalls && plaza.r > 0 : type.districts.commercial) for (let k = 0; k < 48; k += 6) {
      // a stall on the ring, facing the well - never in a way: its ground kept clear of each as a plot's is
      const at = [RAYS[k][0] * plaza.r * 0.7, RAYS[k][1] * plaza.r * 0.7], dir = [-RAYS[k][0], -RAYS[k][1]];
      const ground = townRectOf([at[0] - dir[0] * STALL_BACK, at[1] - dir[1] * STALL_BACK], dir, STALL_FOOT, 0);
      if (allRoads().some((way) => wayGap(way.pts, ground) < way.width / 2 + 0.2)) continue;
      features.push({ kind: 'stall', district: 'plaza', at: toWorld(...at), dir });
    }
    if (built ? authored.walls : type.walls || (style.walls && ['town', 'port', 'riverTown'].includes(type.key))) {
      // the wall round what is built - its houses, their yards, its streets and its plaza, WALL_MARGIN out - never round empty ground;
      // open where it would stand on the water or its shore; a gate where each way in crosses it
      // what it holds, each a run of points: its houses' outlines, its streets inside the footprint, its yards and its plaza
      const held = [
        ...buildings.map((b) => {
          const mid = toLocal(b.at.x, b.at.y), n = b.at.dir, across = [-n[1], n[0]], [width, depth] = b.footprint;
          const corners = [[1, 1], [1, -1], [-1, -1], [-1, 1]].map(([a, e]) => [mid[0] + across[0] * a * width / 2 + n[0] * e * depth / 2, mid[1] + across[1] * a * width / 2 + n[1] * e * depth / 2]);
          return [...corners, corners[0]];
        }),
        ...streets.map((street) => street.pts.filter(([x, y]) => inside(x, y))),
        ...features.filter((feature) => feature.kind === 'yard').map((yard) => yard.pts.map((point) => toLocal(point[0], point[1]))),   // its yards inside it too
        RAYS.filter((_, k) => k % 6 === 0).map((ray) => [ray[0] * plaza.r, ray[1] * plaza.r]),
      ];
      // and its ways in, kept clear too: a dig across one would stand the wall on it away from its gate
      const keep = [...held, ...roads.map((road) => road.pts)].flatMap((run) => (run.length > 1 ? run.slice(1).map((point, k) => [run[k], point]) : run.map((point) => [point, point])));
      const ring = wallRing(held.flatMap((run, k) => (k < buildings.length ? run.slice(0, -1) : run)), keep, WALL_MARGIN);
      // open where it would stand on the water, or face it within a quay's breadth (its waterfront open to its docks)
      const dry = (point, out = [0, 0]) => [0, 15, 30].every((metres) => !shoreAt(point[0] + out[0] * metres, point[1] + out[1] * metres));
      // its line a step at a time; a piece every WALL_PIECE of it (each stands at its ground, so the wall steps with the
      // land), the ring's own corners kept so no chord cuts inside it, broken where it would stand by the water
      const line = [];
      for (let i = 0; i < ring.length; i++) {
        const a = ring[i], b = ring[(i + 1) % ring.length], len = Math.sqrt(square(b[0] - a[0]) + square(b[1] - a[1])), n = Math.max(1, Math.ceil(len / RAY_STEP));
        const out = [(b[1] - a[1]) / (len || 1), -(b[0] - a[0]) / (len || 1)];   // the ring turns left: its outside on the right
        for (let j = 0; j < n; j++) { const point = [a[0] + ((b[0] - a[0]) * j) / n, a[1] + ((b[1] - a[1]) * j) / n]; line.push({ point, dry: dry(point, out), corner: j === 0 }); }
      }
      const every = Math.max(1, Math.round(WALL_PIECE / RAY_STEP)), runs = [], kept = (steps, last) => steps.filter((step, k) => k % every === 0 || step.corner || k === last).map((step) => step.point);
      const runLength = (steps) => steps.slice(1).reduce((sum, step, k) => sum + Math.sqrt(square(step.point[0] - steps[k].point[0]) + square(step.point[1] - steps[k].point[1])), 0);
      if (line.every((step) => step.dry)) runs.push({ pts: kept(line, -1), closed: true });   // whole: a ring
      else {
        const from = line.findIndex((step) => !step.dry);   // a run begins after a wet step, so none is cut at the line's start
        let run = [];
        for (let i = 1; i <= line.length; i++) {
          const step = line[(from + i) % line.length];
          if (step.dry) run.push(step);
          if ((!step.dry || i === line.length) && run.length > 1) {
            if (runLength(run) >= WALL_PIECE) runs.push({ pts: kept(run, run.length - 1), closed: false });   // no stub alone between two openings
            run = [];
          }
          else if (!step.dry) run = [];
        }
      }
      for (const piece of runs) features.push({ kind: 'wall', district: 'walls', pts: piece.pts.map((point) => toWorld(...point)), height: 6, ...(piece.closed ? {} : { closed: false }) });
      // each way in crosses the wall at its gate: where the road meets the wall as it stands, the gate square to the wall
      // there (its towers flush with the wall either side); a road begun inside it runs straight on out to its gate
      const meet = (a, b) => {   // the first crossing of a segment with the wall as built: the point, along a to b, and the wall's run
        let got = null;
        for (const piece of runs) for (let i = 0; i < piece.pts.length - (piece.closed ? 0 : 1); i++) {
          const from = piece.pts[i], to = piece.pts[(i + 1) % piece.pts.length], runX = b[0] - a[0], runY = b[1] - a[1], wallX = to[0] - from[0], wallY = to[1] - from[1], den = runX * wallY - runY * wallX;
          if (Math.abs(den) < 1e-9) continue;
          const along = ((from[0] - a[0]) * wallY - (from[1] - a[1]) * wallX) / den, onWall = ((from[0] - a[0]) * runY - (from[1] - a[1]) * runX) / den, wallLen = Math.sqrt(wallX * wallX + wallY * wallY) || 1;
          if (along >= 0 && along <= 1 && onWall >= 0 && onWall <= 1 && (!got || along < got.along)) got = { along, at: [a[0] + runX * along, a[1] + runY * along], run: [wallX / wallLen, wallY / wallLen] };
        }
        return got;
      };
      for (const road of roads.filter((way) => way.from === 'gate')) {
        const crossing = road.pts.findIndex((point) => pointInRing(point, ring));
        if (crossing < 0) continue;
        let hit = null, outward;
        if (crossing > 0) {
          for (let i = 0; i + 1 < road.pts.length && !hit; i++) hit = meet(road.pts[i], road.pts[i + 1]);
          outward = [road.pts[0][0] - road.pts[1][0], road.pts[0][1] - road.pts[1][1]];
        } else {
          const a = road.pts[0], b = road.pts[1], len = Math.sqrt(square(a[0] - b[0]) + square(a[1] - b[1])) || 1;
          outward = [(a[0] - b[0]) / len, (a[1] - b[1]) / len];
          hit = meet(a, [a[0] + outward[0] * 120, a[1] + outward[1] * 120]);
          if (hit) approaches.push({ kind: 'street', width: road.width, pts: [hit.at, a], from: 'gateway', district: 'walls' });   // its road on out to its gate
        }
        if (!hit) continue;   // the wall stands open there (the water's side)
        const normal = [hit.run[1], -hit.run[0]], sign = normal[0] * outward[0] + normal[1] * outward[1] >= 0 ? 1 : -1, dir = [normal[0] * sign, normal[1] * sign];
        gateways.push({ from: road.pts[0], at: hit.at, dir });
        features.push({ kind: 'gate', district: 'walls', at: toWorld(...hit.at), dir });
      }
    }
    for (const dock of docks) features.push({ kind: 'dock', district: 'docks', at: toWorld(...dock.at), dir: dock.dir, length: 24 });
    // each way in leads out as a track, its fields strips along it either side - on land flat, dry and fertile (in a
    // dry land, near water), on the town's own map pixel (the streamed world stands one) and clear of the town and of
    // one another
    for (const field of built ? built.fields : []) features.push({ kind: 'field', district: 'fields', ...field });
    if (!built && type.fields) {
      const sown = [], offPixel = (point) => toWorld(...point).some((at, k) => Math.floor(at) !== Math.floor(k ? centreY : centreX));
      entrances.forEach((e, way) => {
        // a walled town's track leaves by its gate, square to the wall, never through it
        const gate = gateways.find((one) => square(one.from[0] - e.at[0]) + square(one.from[1] - e.at[1]) < 1), start = gate ? gate.at : e.at;
        const [dx, dy] = gate ? gate.dir : e.dir, acrossX = -dy, acrossY = dx, reachOut = townRadius * 0.7 + 8, pts = [start];
        for (let out = 8; out <= reachOut; out += 8) {
          const point = [start[0] + dx * out, start[1] + dy * out];
          if (offPixel(point) || !sampler.owns(...toWorld(...point)) || waterAt(...point) || slopeAt(...point) > 0.25) break;
          pts.push(point);
        }
        if (pts.length < 3) return;
        approaches.push({ kind: 'lane', width: style.lane, pts, from: 'approach', district: 'approaches' });
        const far = (pts.length - 1) * 8;
        for (let out = 10, i = 0; out < far - 8; i++) {
          const width = 22 + 14 * rand01(seed, 31, way, i), gap = 3 + 3 * rand01(seed, 32, way, i);
          for (const side of [1, -1]) {
            const depth = 36 + 24 * rand01(seed, 33, way, i, side + 2), off = style.lane / 2 + 3 + depth / 2, along = out + width / 2;
            const mid = [start[0] + dx * along + acrossX * side * off, start[1] + dy * along + acrossY * side * off];
            const corners = [[1, 1], [1, -1], [-1, -1], [-1, 1]].map(([a, b]) => [mid[0] + (dx * a * width + acrossX * b * depth) / 2, mid[1] + (dy * a * width + acrossY * b * depth) / 2]);
            if ([mid, ...corners].some((point) => inside(point[0], point[1], 6) || offPixel(point) || !sampler.owns(...toWorld(...point)) || waterAt(...point) || slopeAt(...point) > 0.08)) continue;
            if (/** @type {any} */ (sampler.env(...toWorld(...mid))).fertility < 0.15 && !(sampler.waterNear(...toWorld(...mid), FIELD_WATER_M) < FIELD_WATER_M)) continue;   // waterNear answers Infinity past its reach
            if (sown.some((other) => square(other[0] - mid[0]) + square(other[1] - mid[1]) < square((width + depth) / 2 + 4))) continue;
            sown.push(mid);
            features.push({ kind: 'field', district: 'fields', at: toWorld(...mid), size: [width, depth], dir: [dx, dy] });
          }
          out += width + gap;
        }
      });
    }
    for (const road of roads) {
      let run = null;
      road.pts.forEach(([x, y], i) => {
        const wet = waterAt(x, y);
        if (wet && !run) run = { from: i };
        if ((!wet || i === road.pts.length - 1) && run) { features.push({ kind: 'bridge', district: 'roads', from: toWorld(...road.pts[Math.max(0, run.from - 1)]), to: toWorld(x, y) }); run = null; }
      });
    }
  }
  const world = (road) => ({ ...road, pts: road.pts.map(([x, y]) => [...toWorld(x, y), ground(x, y)]) });
  return {
    id: spec.id, name: spec.name, type: type.key, style: style.key, services: type.services, mapId: spec.mapId ?? null, seed: spec.seed, centre: { x: centreX, y: centreY, key: worldPixelKey(Math.floor(centreX), Math.floor(centreY)) },
    radius: townRadius, footprint, plaza: { x: px, y: py, r: plaza.r, level: plaza.level },
    entrances: entrances.map((e) => ({ at: toWorld(...e.at), dir: e.dir })), docks: docks.map((dock) => ({ at: toWorld(...dock.at), dir: dock.dir })),
    roads: [...roads.map(world), ...streets.map(world), ...approaches.map(world)], districts: districts.map((district) => ({ key: district.key, kind: district.kind, at: toWorld(...district.at) })),
    buildings, features, terrainOps: ops,
  };
  function toLocal(x, y) { return [(x - centreX) * PIXEL_M, (y - centreY) * PIXEL_M]; }
  /** A designer's layout in the generator's frame: the footprint's rays out to the hull of all it holds, its square, its
   *  roads (a `road` a way in, else a street or a lane), its ways in where its roads end farthest out, its docks and
   *  fields, and each building a plot of its own prefab, its street as far out before its door as the nearest way. */
  function authoredLayout(lay) {
    const local = (/** @type {number[]} */ point) => toLocal(point[0], point[1]);
    const unitOf = (/** @type {number[]} */ vec) => { const len = Math.sqrt(vec[0] * vec[0] + vec[1] * vec[1]) || 1; return [vec[0] / len, vec[1] / len]; };
    const nearestRay = (/** @type {number[]} */ toward) => { let bestK = 0, best = -Infinity; for (let k = 0; k < 48; k++) { const dot = RAYS[k][0] * toward[0] + RAYS[k][1] * toward[1]; if (dot > best) { best = dot; bestK = k; } } return bestK; };
    const laneWidth = style.layout === 'courtyard' ? style.lane : (style.street + style.lane) / 2;
    const ways = (lay.roads ?? []).filter((way) => (way.pts ?? []).length >= 2).map((way) => {
      const kind = way.kind === 'road' ? 'main' : way.kind === 'lane' ? 'lane' : 'street';
      const width = way.width > 0 ? way.width : kind === 'main' ? style.street : kind === 'lane' ? style.lane : laneWidth;
      return { kind, width, pts: way.pts.map(local), ...(kind === 'main' ? { from: 'gate' } : { district: 'residential-0' }) };
    });
    const homes = (lay.buildings ?? []).map((b) => ({ ...b, dir: unitOf(b.dir ?? [0, 1]), prefab: PREFABS.find((one) => one.id === b.prefab) ?? null, mid: local(b.at) })).filter((b) => b.prefab);
    const corners = homes.flatMap((b) => {
      const n = b.dir, across = [-n[1], n[0]], [width, depth] = b.prefab.footprint;
      return [[1, 1], [1, -1], [-1, -1], [-1, 1]].map(([a, e]) => [b.mid[0] + (across[0] * a * width + n[0] * e * depth) / 2, b.mid[1] + (across[1] * a * width + n[1] * e * depth) / 2]);
    });
    const plazaR = Math.max(0, Math.min(30, lay.plaza?.r ?? 0)), heart = Math.max(plazaR, RAY_STEP);
    const hull = wallHull([...corners, ...ways.flatMap((way) => way.pts), ...RAYS.filter((_, k) => k % 6 === 0).map((ray) => [ray[0] * heart, ray[1] * heart])], WALL_MARGIN);
    const entrances = ways.filter((way) => way.kind === 'main').map((way) => {
      const a = way.pts[0], b = way.pts[way.pts.length - 1], far = square(a[0]) + square(a[1]) >= square(b[0]) + square(b[1]) ? a : b;
      return { k: nearestRay(far), at: far, dir: unitOf(far) };
    });
    const docks = (lay.docks ?? []).map((dock) => { const at = local(dock.at); return { k: nearestRay(at), at, dir: unitOf(dock.dir ?? at) }; });
    const fields = (lay.fields ?? []).map((field) => ({ at: field.at, size: [field.size?.[0] ?? 30, field.size?.[1] ?? 45], dir: unitOf(field.dir ?? [1, 0]) }));
    const streetBefore = (/** @type {number[]} */ front, /** @type {number[]} */ dir) => {   // metres out from a door to the nearest way's edge
      for (let out = 0; out <= 15; out += 0.25) if (ways.some((way) => polyDist(way.pts, front[0] + dir[0] * out, front[1] + dir[1] * out) <= way.width / 2)) return out;
      return 0;
    };
    return {
      reach: RAYS.map((ray) => ({ r: Math.max(RAY_STEP * 2, hullRayReach(hull, ray)), stop: 'reach', shore: 0 })),
      plazaR, entrances, docks, fields,
      roads: ways.filter((way) => way.kind === 'main'), streets: ways.filter((way) => way.kind !== 'main'),
      plots: (stand, district) => homes.map((b) => {
        const [width, depth] = b.prefab.footprint, room = b.yard === false ? 0.4 : YARD.room + 0.5, plotW = width + 2 * room, plotD = depth + 2 * room;
        const front = [b.mid[0] + (b.dir[0] * depth) / 2, b.mid[1] + (b.dir[1] * depth) / 2];
        return { c: b.mid, dir: /** @type {[number, number]} */ (b.dir), w: plotW, d: plotD, rect: townRectOf(b.mid, b.dir, [plotW, plotD], 1), stand: stand(townRectOf(b.mid, b.dir, b.prefab.footprint, 0)),
          district, genKey: `built:${b.key}`, role: BUILDING_ROLES[b.role] ? b.role : 'house', prefab: b.prefab, street: streetBefore(front, b.dir), pull: 0 };
      }),
    };
  }
}

const dist0 = (point) => Math.sqrt(point[0] * point[0] + point[1] * point[1]);
const square = (value) => value * value;
function gradient(ground, x, y) { return [(ground(x + 3, y) - ground(x - 3, y)) / 6, (ground(x, y + 3) - ground(x, y - 3)) / 6]; }

/** The prefab for a role that fits a plot (its footprint inside w x d), the style's own or every style's; the largest that
 *  fits, ties by `u`. */
export function choosePrefab(role, style, w, depth, uniform) {
  const fits = PREFABS.filter((prefab) => prefab.role === role && (prefab.styles.includes('*') || prefab.styles.includes(style)) && prefab.footprint[0] <= w + 0.01 && prefab.footprint[1] <= depth + 0.01);
  if (!fits.length) return null;
  const own = fits.filter((prefab) => prefab.styles.includes(style)), pool = own.length && uniform < 0.7 ? own : fits;
  pool.sort((a, b) => b.footprint[0] * b.footprint[1] - a.footprint[0] * a.footprint[1] || (a.id < b.id ? -1 : 1));
  return pool[Math.min(pool.length - 1, Math.floor(uniform * Math.min(2, pool.length)))];
}

/** An oriented rectangle (local metres): its centre, its door's facing, [width, depth], grown by `pad`. */
export function townRectOf(centre, dir, [w, depth], pad) {
  const acrossAxis = [-dir[1], dir[0]], halfWidth = w / 2 + pad, halfDepth = depth / 2 + pad;
  const corners = [[1, 1], [1, -1], [-1, -1], [-1, 1]].map(([a, b]) => [centre[0] + acrossAxis[0] * halfWidth * a + dir[0] * halfDepth * b, centre[1] + acrossAxis[1] * halfWidth * a + dir[1] * halfDepth * b]);
  return { c: centre, axes: [acrossAxis, dir], half: [halfWidth, halfDepth], corners };
}
/** The points a building's ground is read at: a 5 x 5 lattice over its rectangle, corners and edges included - the
 *  generator stands it and the validator checks it on the same points. */
export function spanPoints(rect) {
  const out = [], [acrossAxis, alongAxis] = rect.axes, [halfWidth, halfDepth] = rect.half;
  for (let j = 0; j <= 4; j++) for (let i = 0; i <= 4; i++) {
    const across = (i / 2 - 1) * halfWidth, along = (j / 2 - 1) * halfDepth;
    out.push([rect.c[0] + acrossAxis[0] * across + alongAxis[0] * along, rect.c[1] + acrossAxis[1] * across + alongAxis[1] * along]);
  }
  return out;
}
/** THE LOWEST FLOOR at or over `level` whose door sill (`pts`, world pixels) no ground the stream draws buries (padLaw.js
 *  drawnAt): a plinth's (no `pad`) the drawn ground there; a terrace's drawn sill is affine in its pad's level (the nodes
 *  on the pad are it), so its fixed point is exact. @param {(x: number, y: number) => number} groundAt before the pad
 *  @param {number[][]} pts @param {any} pad @param {number} level */
export function doorSillLevel(groundAt, pts, pad, level) {
  for (const [x, y] of pts) {
    if (!pad) { level = Math.max(level, drawnAt(groundAt, x, y)); continue; }
    const drawnSill = (padLevel) => drawnAt((sampleX, sampleY) => groundOnPad({ ...pad, level: padLevel }, sampleX, sampleY, groundAt(sampleX, sampleY)), x, y), b = drawnSill(0), a = drawnSill(1) - b;
    if (a < 1 - 1e-6) level = Math.max(level, b / (1 - a));
  }
  return level;
}
/** Does a pad laid on `groundAt` raise the drawn ground over any sill (its points and its floor)?
 *  @param {any} pad @param {{ pts: number[][], level: number }[]} sills @param {(x: number, y: number) => number} groundAt */
export function padBuriesSill(pad, sills, groundAt) {
  const reach = padReach(pad) + 2 / DRAWN_NODES, on = (x, y) => groundOnPad(pad, x, y, groundAt(x, y));
  return sills.some((sill) => sill.pts.some(([x, y]) => Math.abs(x - pad.at[0]) <= reach && Math.abs(y - pad.at[1]) <= reach && drawnAt(on, x, y) > sill.level + SILL_EPS));
}
/** A door's sill points, town-local metres: across its width just outside its building's front. */
export function doorPoints(centre, dir, footprint) {
  const across = [-dir[1], dir[0]], forward = footprint[1] / 2 + DOOR_OUT_M;
  return [-1, 0, 1].map((side) => [centre[0] + dir[0] * forward + across[0] * side * DOOR_HALF_M, centre[1] + dir[1] * forward + across[1] * side * DOOR_HALF_M]);
}
/** Do two oriented rectangles overlap (the separating axis test)? */
export function overlaps(a, b) {
  for (const rect of [a, b]) for (const axis of rect.axes) {
    const proj = (shape) => shape.corners.map(([x, y]) => x * axis[0] + y * axis[1]);
    const projectedA = proj(a), projectedB = proj(b);
    if (Math.max(...projectedA) <= Math.min(...projectedB) || Math.max(...projectedB) <= Math.min(...projectedA)) return false;
  }
  return true;
}
/** How near a polyline comes to an oriented rectangle (townRectOf's): 0 where it enters or crosses it, else the least of
 *  its corners' distances to the rectangle and the rectangle's corners' to it - two convex shapes meet nearest at a corner
 *  of one. A way that passes between the points a rectangle is sampled at still meets it here. */
export function wayGap(pts, rect) {
  const offsets = ([x, y]) => { const offX = x - rect.c[0], offY = y - rect.c[1]; return [Math.abs(offX * rect.axes[0][0] + offY * rect.axes[0][1]) - rect.half[0], Math.abs(offX * rect.axes[1][0] + offY * rect.axes[1][1]) - rect.half[1]]; };
  const inside = (point) => offsets(point).every((past) => past <= 0);
  const toRect = (point) => { const [across, along] = offsets(point).map((past) => Math.max(0, past)); return Math.sqrt(across * across + along * along); };
  const side = (a, b, to) => (b[0] - a[0]) * (to[1] - a[1]) - (b[1] - a[1]) * (to[0] - a[0]);
  const crosses = (a, b, from, to) => side(a, b, from) * side(a, b, to) < 0 && side(from, to, a) * side(from, to, b) < 0;
  if (pts.some(inside)) return 0;
  for (let i = 0; i + 1 < pts.length; i++) for (let k = 0; k < 4; k++) if (crosses(pts[i], pts[i + 1], rect.corners[k], rect.corners[(k + 1) % 4])) return 0;
  return Math.min(...pts.map(toRect), ...rect.corners.map(([x, y]) => polyDist(pts, x, y)));
}
/** A point's distance to a polyline. */
export function polyDist(pts, x, y) {
  let best = Infinity;
  for (let i = 0; i + 1 < pts.length; i++) {
    const [startX, startY] = pts[i], [endX, endY] = pts[i + 1], spanX = endX - startX, spanY = endY - startY, lengthSquared = spanX * spanX + spanY * spanY;
    let along = lengthSquared > 0 ? ((x - startX) * spanX + (y - startY) * spanY) / lengthSquared : 0;
    if (along < 0) along = 0; else if (along > 1) along = 1;
    const dx = x - startX - spanX * along, dy = y - startY - spanY * along, distance = Math.sqrt(dx * dx + dy * dy);
    if (distance < best) best = distance;
  }
  if (pts.length === 1) best = Math.sqrt(square(x - pts[0][0]) + square(y - pts[0][1]));
  return best;
}
/** Points every `step` metres along a polyline, each with its unit tangent. */
export function resample(pts, step) {
  const out = [];
  let carry = 0;
  for (let i = 0; i + 1 < pts.length; i++) {
    const [startX, startY] = pts[i], [endX, endY] = pts[i + 1], length = Math.sqrt(square(endX - startX) + square(endY - startY));
    if (length === 0) continue;
    const tangentX = (endX - startX) / length, tangentY = (endY - startY) / length;
    for (let distance = carry; distance < length; distance += step) out.push({ x: startX + tangentX * distance, y: startY + tangentY * distance, tx: tangentX, ty: tangentY });
    carry = (carry - length) % step;
    if (carry < 0) carry += step;
  }
  return out;
}
/** Chaikin twice, ends kept. */
function smooth(pts) {
  let current = pts;
  for (let n = 0; n < 2; n++) {
    if (current.length < 3) break;
    const out = [current[0]];
    for (let i = 0; i + 1 < current.length; i++) { const [startX, startY] = current[i], [endX, endY] = current[i + 1]; out.push([startX * 0.75 + endX * 0.25, startY * 0.75 + endY * 0.25], [startX * 0.25 + endX * 0.75, startY * 0.25 + endY * 0.75]); }
    out.push(current[current.length - 1]);
    current = out;
  }
  return current;
}

/** A square grid of the cost of crossing each GRID_M cell, `half` metres each way of the centre. */
function costGrid(half, cost) {
  const n = 2 * Math.ceil(half / GRID_M) + 1, offset = (n - 1) / 2, data = new Float64Array(n * n);
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) data[j * n + i] = cost((i - offset) * GRID_M, (j - offset) * GRID_M);
  return { n, o: offset, data };
}
/** The cheapest way across the grid from a point to within `stop` metres of another (A*, eight ways, ties by index):
 *  its cells' centres, local metres. */
function aStar(grid, from, to, stop) {
  const { n, o: offset, data } = grid, idx = ([x, y]) => clampI(Math.round(y / GRID_M) + offset, n) * n + clampI(Math.round(x / GRID_M) + offset, n);
  const start = idx(from), cost = new Float64Array(n * n).fill(Infinity), prev = new Int32Array(n * n).fill(-1), heap = new CellHeap(n * n * 8);
  const at = (k) => [((k % n) - offset) * GRID_M, (((k / n) | 0) - offset) * GRID_M];
  const heuristic = (k) => { const [x, y] = at(k); return Math.sqrt(square(x - to[0]) + square(y - to[1])) / GRID_M; };
  cost[start] = 0; heap.push(start, heuristic(start));
  let end = -1;
  while (heap.size) {
    const k = heap.pop(), [x, y] = at(k);
    if (Math.sqrt(square(x - to[0]) + square(y - to[1])) <= stop) { end = k; break; }
    const i = k % n, j = (k / n) | 0;
    for (let direction = 0; direction < 8; direction++) {
      const a = i + [1, 1, 0, -1, -1, -1, 0, 1][direction], b = j + [0, 1, 1, 1, 0, -1, -1, -1][direction];
      if (a < 0 || b < 0 || a >= n || b >= n) continue;
      const neighbour = b * n + a, step = (direction & 1 ? Math.SQRT2 : 1) * (data[k] + data[neighbour]) / 2, tentative = cost[k] + step;
      if (tentative < cost[neighbour]) { cost[neighbour] = tentative; prev[neighbour] = k; heap.push(neighbour, tentative + heuristic(neighbour)); }
    }
  }
  if (end < 0) return [];
  const path = [];
  for (let k = end; k >= 0; k = prev[k]) path.push(at(k));
  path.reverse();
  path[0] = from;
  return path;
}
const clampI = (value, n) => (value < 0 ? 0 : value >= n ? n - 1 : value);
