// @ts-check
// A HARBOUR QUARTER where a port's yard (or its light) stands on a shore apart from its town (world/portShore.js): a
// round plaza before its gate, a well at its heart, and round it and facing it the quarter's buildings - market,
// tavern, warehouse, chandlery, net sheds, smokehouse, fishermen's cottages - each on free shore ground (no building,
// field, road, camp, wall or water), never more than HARBOUR.rise over the land under it. Everything meets at the plaza:
// a paved path from each door, the anchor's gate and a port place near it runs straight to its rim. Lamps ring the
// plaza and line its way to the town; boats are drawn up on the beach. Laid on the shore's grid (portShore.js
// shoreGrid) in the location frame. Exact readings (sums, Math.sqrt): every client lays one quarter. Pure.
import { siteToLocation } from './portSites.js';
import { YARD_TURNS } from './merchantYards/merchantYardSites.js';
import { PORT_SHORE, rectGap } from './portShore.js';

/** In metres: how far from its town's blocks a yard or a light stands apart (and takes a quarter); the plaza's rim out
 *  from the anchor's gate, its radius and the less ones tried where it fits nowhere; a lane out from the rim at its longest and shortest and its clear half width;
 *  how far a door's path may run to the plaza or a lane; the clear ground round a building; the most a platform stands
 *  over the land; how far from the plaza a building is looked for and the search's step; the ground kept before a door;
 *  the way to the town kept clear either side; the lamps' step along it; the boats drawn up; how far a port place may
 *  stand from the plaza and take a path to it. */
export const HARBOUR = Object.freeze({
  apart: 30,
  plaza: Object.freeze({ out: 3, r: 7, less: Object.freeze([5.5, 4]) }),
  lane: Object.freeze({ long: 32, least: 8, half: 1.2 }),
  doorPath: 9,
  ring: 1.4,
  rise: 2.4,
  reach: 46,
  step: 1,
  doorYard: 3,
  way: 2.5,
  lampStep: 14,
  boats: 3,
  link: 60,
});
/** A yard's quarter and a lone light's: each building in the order it is laid, how far from the plaza's rim its front
 *  would stand (m), and how much it leans to the water (a metre of distance from the water costs this much). */
export const YARD_QUARTER = Object.freeze([
  ['market', 2, 0],
  ['tavern', 3, 0],
  ['warehouse', 6, 0.4],
  ['chandlery', 3, 0],
  ['netshed', 5, 0.6],
  ['netshed', 8, 0.6],
  ['smokehouse', 9, 0.5],
  ['cottage0', 13, 0],
  ['cottage1', 15, 0],
  ['cottage2', 17, 0],
  ['cottage0', 20, 0],
  ['cottage1', 23, 0],
]);
export const LIGHT_QUARTER = Object.freeze([
  ['netshed', 3, 0.6],
  ['smokehouse', 6, 0.5],
  ['cottage0', 8, 0],
  ['cottage2', 11, 0],
]);
/** The plaza's spots tried before the anchor's gate, in turn: [across, out] (m) from its first. */
const PLAZA_SPOTS = Object.freeze([0, 4, 8].flatMap((out) => [0, -3, 3, -6, 6, -10, 10].map((shift) => Object.freeze([shift, out]))));
/** Eight ways round the plaza, a unit each ([x, z]), for its lamps. */
const ROUND = Object.freeze(
  [
    [1, 0],
    [Math.SQRT1_2, Math.SQRT1_2],
    [0, 1],
    [-Math.SQRT1_2, Math.SQRT1_2],
    [-1, 0],
    [-Math.SQRT1_2, -Math.SQRT1_2],
    [0, -1],
    [Math.SQRT1_2, -Math.SQRT1_2],
  ].map((way) => Object.freeze(way)),
);
/** Each turn's front, [x, z] (YARD_TURNS: turn 0 fronts +z, 1 +x, 2 -z, 3 -x). */
const FRONTS = Object.freeze([
  [0, 1],
  [1, 0],
  [0, -1],
  [-1, 0],
]);

/** A place's half extents in the location frame at `turn`. @param {{ hx: number, hz: number }} foot @param {number} turn */
const extentsOf = (foot, turn) => (turn % 2 ? [foot.hz, foot.hx] : [foot.hx, foot.hz]);
/** The turn whose front looks most toward the point (dx, dz) away. */
const turnToward = (/** @type {number} */ dx, /** @type {number} */ dz) => (Math.abs(dz) >= Math.abs(dx) ? (dz >= 0 ? 0 : 2) : dx >= 0 ? 1 : 3);
/** A rect of a place's own frame, [x0, z0, x1, z1], in the location frame (a turn of YARD_TURNS keeps it square to the
 *  axes). @param {any} site @param {number[]} local */
function rectOf(site, local) {
  const [firstX, firstZ] = siteToLocation(site, local[0], local[1]),
    [lastX, lastZ] = siteToLocation(site, local[2], local[3]);
  return [Math.min(firstX, lastX), Math.min(firstZ, lastZ), Math.max(firstX, lastX), Math.max(firstZ, lastZ)];
}
/** The distance from a point to a rect (0 inside). */
const toRect = (/** @type {number} */ x, /** @type {number} */ z, /** @type {number[]} */ rect) => {
  const dx = Math.max(rect[0] - x, 0, x - rect[2]),
    dz = Math.max(rect[1] - z, 0, z - rect[3]);
  return Math.sqrt(dx * dx + dz * dz);
};
/** The distance from a point to a segment. */
function toSegment(/** @type {number} */ x, /** @type {number} */ z, /** @type {number[]} */ from, /** @type {number[]} */ to) {
  const runX = to[0] - from[0],
    runZ = to[1] - from[1],
    len2 = runX * runX + runZ * runZ,
    share = len2 > 0 ? Math.max(0, Math.min(1, ((x - from[0]) * runX + (z - from[1]) * runZ) / len2)) : 0,
    dx = x - from[0] - runX * share,
    dz = z - from[1] - runZ * share;
  return Math.sqrt(dx * dx + dz * dz);
}
/** Whether two segments cross. */
function crosses(/** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number[]} */ start, /** @type {number[]} */ end) {
  const side = (/** @type {number[]} */ origin, /** @type {number[]} */ toward, /** @type {number[]} */ point) => (toward[0] - origin[0]) * (point[1] - origin[1]) - (toward[1] - origin[1]) * (point[0] - origin[0]);
  return side(a, b, start) * side(a, b, end) < 0 && side(start, end, a) * side(start, end, b) < 0;
}
/** The least distance from a rect to a segment: none where the segment enters it. */
function segmentGap(/** @type {number[]} */ rect, /** @type {number[]} */ from, /** @type {number[]} */ to) {
  if (toRect(from[0], from[1], rect) === 0 || toRect(to[0], to[1], rect) === 0) return 0;
  const corners = [
    [rect[0], rect[1]],
    [rect[2], rect[1]],
    [rect[2], rect[3]],
    [rect[0], rect[3]],
  ];
  for (let k = 0; k < 4; k++) if (crosses(from, to, corners[k], corners[(k + 1) % 4])) return 0;
  return Math.min(toRect(from[0], from[1], rect), toRect(to[0], to[1], rect), ...corners.map(([x, z]) => toSegment(x, z, from, to)));
}
/** Each grid cell's distance to the nearest wet one (m), walked out four ways from every wet cell. */
function waterField(/** @type {any} */ grid) {
  const cell = PORT_SHORE.cell,
    cols = grid.W,
    rows = grid.H,
    dist = new Float32Array(cols * rows).fill(Infinity),
    queue = new Int32Array(cols * rows);
  let head = 0,
    tail = 0;
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < cols; i++)
      if (grid.isWet(grid.x0 + (i + 0.5) * cell, grid.z0 + (j + 0.5) * cell)) {
        dist[j * cols + i] = 0;
        queue[tail++] = j * cols + i;
      }
  while (head < tail) {
    const at = queue[head++],
      i = at % cols,
      j = (at - i) / cols;
    for (const [nextCol, nextRow] of [
      [i + 1, j],
      [i - 1, j],
      [i, j + 1],
      [i, j - 1],
    ]) {
      if (nextCol < 0 || nextRow < 0 || nextCol >= cols || nextRow >= rows || dist[nextRow * cols + nextCol] !== Infinity) continue;
      dist[nextRow * cols + nextCol] = dist[at] + cell;
      queue[tail++] = nextRow * cols + nextCol;
    }
  }
  return (/** @type {number} */ x, /** @type {number} */ z) => {
    const i = Math.floor((x - grid.x0) / cell),
      j = Math.floor((z - grid.z0) / cell);
    return i >= 0 && j >= 0 && i < cols && j < rows ? dist[j * cols + i] : Infinity;
  };
}

/** Whether a circle stands on free ground: its rows a metre apart, each its chord's width. */
function circleFree(/** @type {any} */ grid, /** @type {number[]} */ at, /** @type {number} */ radius) {
  for (let dz = -radius + 0.5; dz < radius; dz += 1) {
    const half = Math.sqrt(radius * radius - dz * dz);
    if (grid.badIn(at[0] - half, at[1] + dz - 0.5, at[0] + half, at[1] + dz + 0.5) !== 0) return false;
  }
  return true;
}

/**
 * The quarter round `anchor` (a moved yard or light: its kind, middle, turn and platform's rect): its plaza, lanes,
 * buildings, lamps, well, boats and paths, or null where nothing fits. `grid` the shore's (shoreGrid); `others` other
 * places' rects to keep off; `links` their gates, each a path to the plaza within HARBOUR.link; `town` its blocks' rect;
 * `gate` the anchor's gate in its frame (its stair's foot); `footOf(kind)` a building's half extents; `kinds` its list.
 * @param {{ grid: any, anchor: any, others: number[][], links?: number[][], town: number[], gate: number[], footOf: (kind: string) => ({ hx: number, hz: number }|undefined), kinds: ReadonlyArray<any> }} o
 */
export function planHarbour({ grid, anchor, others, links = [], town, gate, footOf, kinds }) {
  const plazaLaw = HARBOUR.plaza,
    laneLaw = HARBOUR.lane,
    places = [anchor.rect, ...others],
    // and the anchor's stair and the ground before its gate, which no building takes
    taken = [...places, rectOf(anchor, [gate[0] - 1.5, 0, gate[0] + 1.5, gate[1] + HARBOUR.doorYard])];
  // the plaza before the gate: shifted across, then out, where its first spot is not free; a less one where none fits
  /** @type {?{ at: number[], r: number }} */
  let plaza = null,
    radius = /** @type {number} */ (plazaLaw.r),
    focus = siteToLocation(anchor, gate[0], gate[1] + 4);
  for (const size of [plazaLaw.r, ...plazaLaw.less]) {
    for (const [shift, out] of PLAZA_SPOTS) {
      const at = siteToLocation(anchor, gate[0] + shift, gate[1] + plazaLaw.out + size + out);
      if (!circleFree(grid, at, size) || places.some((other) => toRect(at[0], at[1], other) < size + 0.5)) continue;
      plaza = { at, r: size };
      break;
    }
    if (plaza) break;
  }
  if (plaza) [focus, radius] = [plaza.at, plaza.r];
  const rim = plaza ? radius : 0;
  // the way to the town: from the plaza's heart to the town's nearest ground, kept clear
  const toTown = [Math.max(town[0], Math.min(town[2], focus[0])), Math.max(town[1], Math.min(town[3], focus[1]))];
  const townLen = Math.sqrt((toTown[0] - focus[0]) ** 2 + (toTown[1] - focus[1]) ** 2);
  // the lanes: out from the rim each of eight ways over free ground, as far as it runs clear - but toward the town,
  // whose way is the town's lane
  const lanes = [];
  if (plaza)
    for (const [wayX, wayZ] of ROUND) {
      if (townLen > 1 && (wayX * (toTown[0] - focus[0]) + wayZ * (toTown[1] - focus[1])) / townLen > 0.82) continue;
      let len = 0;
      for (let step = 1; step <= laneLaw.long; step += 1) {
        const x = focus[0] + wayX * (radius + step),
          z = focus[1] + wayZ * (radius + step);
        if (grid.badIn(x - laneLaw.half, z - laneLaw.half, x + laneLaw.half, z + laneLaw.half) !== 0 || places.some((rect) => toRect(x, z, rect) < laneLaw.half + 0.5)) break;
        len = step;
      }
      if (len >= laneLaw.least) lanes.push([focus[0] + wayX * radius, focus[1] + wayZ * radius, focus[0] + wayX * (radius + len), focus[1] + wayZ * (radius + len)]);
    }
  /** The nearest point to (x, z) on the plaza's rim or a lane, and how far it is. */
  const nearest = (/** @type {number} */ x, /** @type {number} */ z) => {
    const dx = x - focus[0],
      dz = z - focus[1],
      len = Math.sqrt(dx * dx + dz * dz);
    let best = len > rim ? { at: [focus[0] + (dx / len) * rim, focus[1] + (dz / len) * rim], far: len - rim } : { at: [x, z], far: 0 };
    for (const [startX, startZ, endX, endZ] of lanes) {
      const runX = endX - startX,
        runZ = endZ - startZ,
        share = Math.max(0, Math.min(1, ((x - startX) * runX + (z - startZ) * runZ) / (runX * runX + runZ * runZ))),
        at = [startX + runX * share, startZ + runZ * share],
        far = Math.sqrt((x - at[0]) ** 2 + (z - at[1]) ** 2);
      if (far < best.far) best = { at, far };
    }
    return best;
  };
  /** Whether a path's ground is dry all along it, a metre at a time. */
  const dryWay = (/** @type {number[]} */ from, /** @type {number[]} */ to) => {
    const len = Math.sqrt((to[0] - from[0]) ** 2 + (to[1] - from[1]) ** 2),
      steps = Math.max(1, Math.ceil(len));
    for (let k = 0; k <= steps; k++) if (grid.isWet(from[0] + ((to[0] - from[0]) * k) / steps, from[1] + ((to[1] - from[1]) * k) / steps)) return false;
    return true;
  };
  /** How far a rect stands off the plaza's rim and its lanes. */
  const offWays = (/** @type {number[]} */ rect) =>
    Math.min(plaza ? toRect(focus[0], focus[1], rect) - radius : Infinity, ...lanes.map(([startX, startZ, endX, endZ]) => segmentGap(rect, [startX, startZ], [endX, endZ])));
  const waterAt = waterField(grid);
  const buildings = [],
    doorPaths = [];
  kinds.forEach(([kind, want, lean], index) => {
    const foot = footOf(kind);
    if (!foot) return;
    let best = null,
      bestScore = Infinity;
    for (let z = focus[1] - HARBOUR.reach; z <= focus[1] + HARBOUR.reach; z += HARBOUR.step)
      for (let x = focus[0] - HARBOUR.reach; x <= focus[0] + HARBOUR.reach; x += HARBOUR.step) {
        // it faces the nearest of the plaza and its lanes
        const toward = nearest(x, z),
          turn = turnToward(toward.at[0] - x, toward.at[1] - z),
          front = [x + FRONTS[turn][0] * foot.hz, z + FRONTS[turn][1] * foot.hz], // its front edge's middle
          far = Math.sqrt((front[0] - focus[0]) ** 2 + (front[1] - focus[1]) ** 2);
        if (far > HARBOUR.reach || Math.abs(far - rim - want) >= bestScore) continue; // no nearer to its want than the best
        const [halfX, halfZ] = extentsOf(foot, turn),
          rect = [x - halfX, z - halfZ, x + halfX, z + halfZ],
          ring = HARBOUR.ring;
        if (grid.badIn(rect[0] - ring, rect[1] - ring, rect[2] + ring, rect[3] + ring) !== 0) continue;
        if (taken.some((other) => rectGap(rect, other) < ring) || offWays(rect) < laneLaw.half + 0.6) continue;
        if (segmentGap(rect, focus, toTown) < HARBOUR.way) continue;
        // its path: from its door to the nearest of the plaza and its lanes, short, past every building and place, and
        // across no path laid before it
        const door = [x + FRONTS[turn][0] * (foot.hz + 0.6), z + FRONTS[turn][1] * (foot.hz + 0.6)],
          end = nearest(door[0], door[1]);
        if (end.far > HARBOUR.doorPath || buildings.some((other) => segmentGap(other.rect, door, end.at) < 0.6) || places.some((other) => segmentGap(other, door, end.at) < 0.3) || !dryWay(door, end.at)) continue;
        if (doorPaths.some(([startX, startZ, endX, endZ]) => segmentGap(rect, [startX, startZ], [endX, endZ]) < 0.6)) continue;
        const [level, low] = grid.rangeIn(rect[0], rect[1], rect[2], rect[3]);
        if (!(level - low <= HARBOUR.rise)) continue;
        const score = Math.abs(far - rim - want) + 2 * (level - low) + lean * Math.min(waterAt(x, z), 60);
        if (score < bestScore) {
          bestScore = score;
          best = { kind, key: index, x, z, turn, yaw: YARD_TURNS[turn], rect, level, low, path: [door[0], door[1], end.at[0], end.at[1]] };
        }
      }
    if (!best) return;
    if (Math.sqrt((best.path[2] - best.path[0]) ** 2 + (best.path[3] - best.path[1]) ** 2) > 0.05) doorPaths.push(best.path);
    delete best.path;
    buildings.push(best);
    taken.push(best.rect);
    taken.push(rectOf(best, [-1.2, foot.hz + 0.01, 1.2, foot.hz + HARBOUR.doorYard])); // the ground before its door
  });
  if (!buildings.length) return null;
  const paths = [...lanes, ...doorPaths];
  // the anchor's gate and each place it links take a path to the plaza's rim too, where no building or other place
  // stands across it (its own, which the path leaves, aside)
  const link = (/** @type {number[]} */ from) => {
    const end = plaza ? nearest(from[0], from[1]).at : focus;
    if (Math.sqrt((end[0] - from[0]) ** 2 + (end[1] - from[1]) ** 2) < 0.5 || !dryWay(from, end)) return false;
    if (buildings.some((other) => segmentGap(other.rect, from, end) < 0.6)) return false;
    if (places.some((rect) => toRect(from[0], from[1], rect) > 0.5 && segmentGap(rect, from, end) < 0.3)) return false;
    paths.push([from[0], from[1], end[0], end[1]]);
    return true;
  };
  link(siteToLocation(anchor, gate[0], gate[1]));
  const linked = links.map((point) => Math.sqrt((point[0] - focus[0]) ** 2 + (point[1] - focus[1]) ** 2) <= HARBOUR.link && link(point));
  // lamps round the plaza's rim (none in a lane's or a path's mouth, nor the way to the town's) and along that way; its
  // well at its heart
  const lamps = [],
    mouths = townLen > rim + 1 ? [[focus[0] + ((toTown[0] - focus[0]) / townLen) * rim, focus[1] + ((toTown[1] - focus[1]) / townLen) * rim, focus[0], focus[1]]] : [];
  const free = (/** @type {number} */ x, /** @type {number} */ z, /** @type {number} */ half) =>
    grid.badIn(x - half, z - half, x + half, z + half) === 0 && !buildings.some((b) => toRect(x, z, b.rect) < half + 0.6);
  if (plaza)
    for (const [wayX, wayZ] of ROUND) {
      const x = focus[0] + wayX * (radius - 0.8),
        z = focus[1] + wayZ * (radius - 0.8);
      if ([...paths, ...mouths].some(([startX, startZ, endX, endZ]) => Math.min(Math.sqrt((endX - x) ** 2 + (endZ - z) ** 2), Math.sqrt((startX - x) ** 2 + (startZ - z) ** 2)) < 2)) continue;
      if (free(x, z, 0.4)) lamps.push([x, z]);
    }
  if (townLen > rim + 1) {
    const along = [(toTown[0] - focus[0]) / townLen, (toTown[1] - focus[1]) / townLen];
    for (let reach = rim + HARBOUR.lampStep; reach < townLen - 4 && lamps.length < 11; reach += HARBOUR.lampStep) {
      const x = focus[0] + along[0] * reach - along[1] * 1.8,
        z = focus[1] + along[1] * reach + along[0] * 1.8;
      if (free(x, z, 0.4)) lamps.push([x, z]);
    }
  }
  const well = plaza ? [focus[0], focus[1]] : null;
  // boats drawn up on the beach near the plaza: dry, a few metres from the water, apart; their bows to the water
  const boats = [];
  const boatFoot = footOf('boat');
  if (boatFoot)
    for (let k = 0; k < HARBOUR.boats; k++) {
      let best = null,
        bestFar = Infinity;
      for (let z = focus[1] - 36 - rim; z <= focus[1] + 36 + rim; z += 2)
        for (let x = focus[0] - 36 - rim; x <= focus[0] + 36 + rim; x += 2) {
          const wet = waterAt(x, z);
          if (wet < 1.6 || wet > 5) continue;
          const far = Math.sqrt((x - focus[0]) ** 2 + (z - focus[1]) ** 2);
          if (far >= bestFar || far > 36 + rim) continue;
          if (boats.some((boat) => Math.sqrt((boat.x - x) ** 2 + (boat.z - z) ** 2) < 6)) continue;
          // its bow toward the water: the way the distance to it falls fastest
          const fall = FRONTS.map(([frontX, frontZ]) => wet - waterAt(x + frontX * 2, z + frontZ * 2));
          const turn = fall.indexOf(Math.max(...fall)),
            [halfX, halfZ] = extentsOf(boatFoot, turn),
            rect = [x - halfX, z - halfZ, x + halfX, z + halfZ];
          if (grid.badIn(rect[0], rect[1], rect[2], rect[3]) !== 0 || taken.some((other) => rectGap(rect, other) < 0.5) || offWays(rect) < 0.5) continue;
          if (paths.some(([startX, startZ, endX, endZ]) => segmentGap(rect, [startX, startZ], [endX, endZ]) < 0.5)) continue; // never on a path
          bestFar = far;
          best = { x, z, turn, yaw: YARD_TURNS[turn], rect };
        }
      if (!best) break;
      boats.push(best);
      taken.push(best.rect);
    }
  return { plaza, focus, toTown, lanes, buildings, lamps, well, boats, paths, linked };
}
