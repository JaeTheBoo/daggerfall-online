// @ts-check
// GATE-ROADS (2026-10-28, the owner: "With cities, roads still do not like up properly with gates and pathways in the
// town. Gates can lead to a bunch of buildings and it just doesnt make any sense"; bible/03-World/Town-Shapes.md
// GATE-ROADS, a departure: Port-Ledger A). The road painter brings each road to a walled town's ground and rings it
// (roadPainter.js, Basic Roads' to the byte); the town's gates stand on its wall, its ground between - so no road reached
// a gate. Each gate's road is laid here, the terrain kernel's, after the painter: from the town's nearest street inside,
// through the gate, out to the nearest painted road - round every house, never over water or the wall. Pure and the
// worker's: the gates and what blocks them come from the main thread on the location's rect (world/townGates.js).
import { TILE, TRACK_TILES } from './roadPainter.js';
import { ROAD_RECORDS } from './roadEdge.js';
import { convertTile } from '../terrain/terrainSurface.js';
import { WATER_MASK_TABLE } from '../water/waterCorners.js';
import { laneTile } from '../terrain/townLanes.js';

/** The road's measures, in tiles: how far either side of a gate's middle its passage runs at the least (past the wall's
 *  half thickness - two tiles more to clear its towers), how far its floor runs either side (the wall's half thickness,
 *  4.8 m), the longest link it lays, and the longest for a gate no road comes near (round the town's outside to the
 *  nearest road), a tile's cost to cross under a model or a flat, along paving (the town's own street out of its gate
 *  is the way), and a turn's. */
export const GATE_ROAD = Object.freeze({
  through: 1.5,
  floor: 0.75,
  reach: 40,
  far: 120,
  flat: 6,
  paved: 0.25,
  turn: 0.4,
  hug: 4,
  clear: 6,
  ahead: 8,
  lane: 0.5,
});
/** A gate's road's blocks (world/townGates.js): a house's or the wall's tile, never crossed; a model's or a flat's. */
export const GATE_BLOCK = Object.freeze({ hard: 1, soft: 2 });

const D = 128,
  TD = 129;
const STEPS = Object.freeze([
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
  [1, 1],
  [1, -1],
  [-1, 1],
  [-1, -1],
]);

/** Whether tile `i` holds water: a painted or stamped tile of water (its raw byte's water corners), else a land tile with a
 *  corner of the sea (tileData's kind 0). */
function wet(tilemap, tileData, i) {
  const r = tilemap[i];
  if (r) return r === 0xff || WATER_MASK_TABLE[convertTile(r)] !== 0;
  const x = i % D,
    y = (i - x) / D,
    c = x + y * TD;
  return !tileData[c] || !tileData[c + 1] || !tileData[c + TD] || !tileData[c + TD + 1];
}

/** A small binary heap of [cost, state]. */
function heap() {
  const a = [];
  return {
    get size() {
      return a.length;
    },
    push(c, s) {
      a.push([c, s]);
      let i = a.length - 1;
      while (i) {
        const p = (i - 1) >> 1;
        if (a[p][0] <= a[i][0]) break;
        [a[p], a[i]] = [a[i], a[p]];
        i = p;
      }
    },
    pop() {
      const top = a[0],
        last = a.pop();
      if (a.length) {
        a[0] = last;
        let i = 0;
        for (;;) {
          const l = 2 * i + 1,
            r = l + 1;
          let m = i;
          if (l < a.length && a[l][0] < a[m][0]) m = l;
          if (r < a.length && a[r][0] < a[m][0]) m = r;
          if (m === i) break;
          [a[m], a[i]] = [a[i], a[m]];
          i = m;
        }
      }
      return top;
    },
  };
}

/** The search's tables, kept between calls on this thread (a search's entries are its stamp's, so none is cleared):
 *  each state's best cost and the state it came from, a tile's start mark. */
let tables = null;
const searchTables = () =>
  (tables ??= {
    best: new Float64Array(D * D * 9),
    back: new Int32Array(D * D * 9),
    seen: new Uint32Array(D * D * 9),
    start: new Uint32Array(D * D),
    stamp: 0,
  });

/** The cheapest way from tile `from` (or the cheapest from any of several, one search) to any tile `goal(i)` says,
 *  through tiles `open(i)` says (a cost, or Infinity), within `reach` (GATE_ROAD.reach): its tiles, its start's first and
 *  the goal's last - or null. A turn costs GATE_ROAD.turn, so a way runs straight. A start is never its own goal.
 *  @param {number | number[]} from @param {(i: number) => number} open @param {(i: number) => boolean} goal @param {number} [reach] */
export function gateWay(from, open, goal, reach = GATE_ROAD.reach) {
  const table = searchTables(),
    q = heap();
  table.stamp = (table.stamp + 1) >>> 0 || 1;
  const stamp = table.stamp,
    best = (state) => (table.seen[state] === stamp ? table.best[state] : Infinity);
  for (const one of typeof from === 'number' ? [from] : from) {
    if (table.start[one] === stamp) continue;
    table.start[one] = stamp;
    table.seen[one * 9 + 8] = stamp;
    table.best[one * 9 + 8] = 0;
    table.back[one * 9 + 8] = -1;
    q.push(0, one * 9 + 8);
  }
  while (q.size) {
    const [c, s] = q.pop();
    if (c > best(s)) continue;
    const i = (s / 9) | 0,
      dir = s % 9;
    if (table.start[i] !== stamp && goal(i)) {
      const out = [];
      for (let k = s; k >= 0; k = table.back[k]) out.push((k / 9) | 0);
      return out.reverse();
    }
    const x = i % D,
      y = (i - x) / D;
    for (let d = 0; d < 8; d++) {
      const nx = x + STEPS[d][0],
        ny = y + STEPS[d][1];
      if (nx < 0 || ny < 0 || nx >= D || ny >= D) continue;
      const j = nx + ny * D,
        w = open(j);
      if (!(w < Infinity)) continue;
      if (d >= 4 && !(open(nx + y * D) < Infinity && open(x + ny * D) < Infinity)) continue; // no corner cut past a house
      const nc = c + (d >= 4 ? Math.SQRT2 : 1) * w + (dir !== 8 && dir !== d ? GATE_ROAD.turn : 0);
      if (nc > reach || nc >= best(j * 9 + d)) continue;
      table.seen[j * 9 + d] = stamp;
      table.best[j * 9 + d] = nc;
      table.back[j * 9 + d] = s;
      q.push(nc, j * 9 + d);
    }
  }
  return null;
}

/** Tiles within `reach` of a town's ground (4-step distance), the ground's own among them. @param {Uint8Array} ground
 *  @param {number} reach @returns {Uint8Array} */
function nearGround(ground, reach) {
  const out = new Uint8Array(D * D);
  let front = [];
  for (let i = 0; i < D * D; i++)
    if (ground[i]) {
      out[i] = 1;
      front.push(i);
    }
  for (let step = 0; step < reach && front.length; step++) {
    const next = [];
    for (const i of front) {
      const x = i % D,
        y = (i - x) / D;
      for (const [dx, dy] of [
        [1, 0],
        [-1, 0],
        [0, 1],
        [0, -1],
      ]) {
        const nextX = x + dx,
          nextY = y + dy,
          j = nextX + nextY * D;
        if (nextX < 0 || nextY < 0 || nextX >= D || nextY >= D || out[j]) continue;
        out[j] = 1;
        next.push(j);
      }
    }
    front = next;
  }
  return out;
}

/**
 * GATE-ROADS: EACH GATE'S ROAD laid on a pixel's tilemap (raw bytes, x + y * 128, before the squares run) and the
 * painter's paths (GRASS-PATH1: the tiles a road holds) - `gates` each `{ x, y, ox, oy, half }` (its opening's middle
 * in the pixel's tiles, x east and y north, its outward normal and the opening's half width), `blocked` per tile
 * (GATE_BLOCK). A gate no painted road reaches within GATE_ROAD.reach lays none (with `far`, nor past it: its passage
 * and way in alone); a way in joins the town's paving. Answers the gates given a road. FB1028: with `town.inside` and
 * `ground` (its townGroundMask) the painter's arms taken up first and joined after (takeUpArms, joinArms).
 * @param {Uint8Array} tilemap @param {Uint8Array} paths @param {Uint8Array} tileData 129 x 129 corner kinds @param {{ gates: Array<{ x: number, y: number, ox: number, oy: number, half?: number }>, blocked: Uint8Array, inside?: Uint8Array }} town @param {?Uint8Array} [ground] */
export function layGateRoads(tilemap, paths, tileData, town, ground = null, { far = false } = {}) {
  const { gates, blocked } = town;
  const tileAt = (x, y) => (x >= 0 && y >= 0 && x < D && y < D ? Math.floor(x) + Math.floor(y) * D : -1);
  const paving = (i) => ROAD_RECORDS.includes(tilemap[i] & 0x3f) && tilemap[i] !== 0xff;
  const cut = town.inside && ground ? takeUpArms(tilemap, paths, town.inside, ground) : null;
  const ways = []; // FB1028: every tile a gate's road lays or keeps, the arms' joins' goal
  let laid = 0;
  /** A gate's road laid, out to a road within `reach` and in to the town's paving: whether it found one. */
  // a far road keeps off the town: a tile within GATE_ROAD.clear of its ground costs GATE_ROAD.hug times its own, but the
  // town's own ways on its ground (a street, a field's border, a farm track) are walked at GATE_ROAD.lane
  const near = ground ? nearGround(ground, GATE_ROAD.clear) : null;
  const townWay = (/** @type {number} */ i) => !!ground?.[i] && !paths[i] && laneTile(tilemap[i]);
  const layGate = (g, reach, outward = false, alone = false) => {
    const len = Math.hypot(g.ox, g.oy) || 1,
      ox = g.ox / len,
      oy = g.oy / len,
      T = GATE_ROAD.through,
      h = (g.half ?? 0) / 2;
    // the passage through the gate: each line across its opening (its middle's, and half its half width to either side -
    // an opening on a tile's edge opens onto both tiles), from the middle out to its first open tile past the wall's half
    // thickness, two tiles more at most - through the wall and its towers, never over water; its tiles the passage where
    // it comes through, the nearest line's open tile the way on. Every tile under the gate's floor is paved with it -
    // across the whole opening, its own towers' beside it too - so the road runs under the whole arch
    const passage = new Set();
    const through = (sg) => {
      let from = -1,
        at = Infinity;
      for (const j of [0, -h, h]) {
        const run = [];
        for (let t = 0; t <= T + 2; t += 0.25) {
          const i = tileAt(g.x + sg * ox * t - oy * j, g.y + sg * oy * t + ox * j);
          if (i < 0 || wet(tilemap, tileData, i)) break;
          if (t >= T && blocked[i] !== GATE_BLOCK.hard) {
            for (const k of run) if (k !== i) passage.add(k);
            if (t < at) {
              from = i;
              at = t;
            }
            break;
          }
          if (run[run.length - 1] !== i) run.push(i);
        }
      }
      for (const across of [0, -h, h, -2 * h, 2 * h])
        for (let depth = 0; depth <= GATE_ROAD.floor; depth += 0.25) {
          const tile = tileAt(g.x + sg * ox * depth - oy * across, g.y + sg * oy * depth + ox * across);
          if (tile < 0 || wet(tilemap, tileData, tile)) break;
          if (tile !== from) passage.add(tile);
        }
      return from;
    };
    const outer = through(1),
      inner = through(-1);
    const away = (i) =>
      passage.has(i) || blocked[i] === GATE_BLOCK.hard || wet(tilemap, tileData, i)
        ? Infinity
        : paving(i)
          ? GATE_ROAD.paved
          : blocked[i] === GATE_BLOCK.soft
            ? GATE_ROAD.flat
            : 1;
    // no way out of it at all (water, the pixel's edge): nothing to try again; with `far` its floor and its way in alone,
    // so its arch stands on paving
    if (outer < 0) {
      if (far)
        for (const i of [
          ...passage,
          ...(inner >= 0 ? (gateWay(inner, away, (j) => paving(j) && !paths[j]) ?? []).slice(0, -1) : []),
        ]) {
          ways.push(i);
          if (paving(i)) continue;
          tilemap[i] = TILE.road;
          paths[i] = 1;
        }
      return true;
    }
    // a far gate's road heads out the way it faces, off the town's skirts, to a road ahead of it: never round the wall
    const ahead = (/** @type {number} */ i) =>
      !outward || ((i % D) - g.x) * ox + (Math.floor(i / D) - g.y) * oy >= GATE_ROAD.ahead;
    const cost =
      outward && near
        ? (/** @type {number} */ i) => {
            const w = away(i);
            return w <= 1 && townWay(i) ? GATE_ROAD.lane : w * (near[i] ? GATE_ROAD.hug : 1);
          }
        : away;
    // a gate `alone` (no road reaches it) keeps its passage, its mouth and its way in, and lays no way out
    const out = alone
      ? []
      : gateWay(outer, cost, (i) => !!paths[i] && !passage.has(i) && !wet(tilemap, tileData, i) && ahead(i), reach);
    if (!out) return false;
    // on the town's ground the way is laid over its lanes in the kind of the road it meets, as a way in is: a road's
    // paved, a track's one dirt tile wide - the lane become the road, never a second one beside it
    const toTrack = outward && out.length > 0 && !paving(out[out.length - 1]);
    const track = (/** @type {number} */ i) => toTrack && !!ground?.[i];
    const into = inner >= 0 ? gateWay(inner, away, (i) => paving(i) && !paths[i]) : null;
    // the way out two tiles wide where there is room, as the painter lays a road: each laid step's right-hand neighbour,
    // and on a diagonal step the corner it cuts on that side, so the band is whole (a street it runs along is the
    // town's, its width its own)
    const beside = [];
    const widen = (x, y) => {
      const j = tileAt(x, y);
      if (j >= 0 && away(j) === 1 && !paving(j)) beside.push(j);
    };
    for (let k = 1; k < out.length - 1; k++) {
      if (paving(out[k]) || track(out[k])) continue;
      const ax = out[k - 1] % D,
        ay = (out[k - 1] - ax) / D,
        bx = out[k] % D,
        by = (out[k] - bx) / D,
        dx = bx - ax,
        dy = by - ay;
      if (dx && dy) widen(dx * dy > 0 ? ax + dx : ax, dx * dy > 0 ? ay : ay + dy);
      widen(bx + dy, by - dx);
    }
    const farm = new Set(out.filter(track));
    for (const i of [
      ...passage,
      ...(alone ? [outer] : out.slice(0, -1)),
      ...beside,
      ...(into ? into.slice(0, -1) : []),
    ]) {
      ways.push(i);
      if (paving(i)) continue; // a road there already - the town's own paving, or the painter's - kept as it lies
      tilemap[i] = farm.has(i) && !passage.has(i) ? TILE.dirt : TILE.road;
      paths[i] = 1;
    }
    if (!alone) laid++;
    return true;
  };
  let left = gates.filter((gate) => !layGate(gate, GATE_ROAD.reach, far));
  // with `far`, a gate no road comes near is laid on out the way it faces to the nearest road ahead of it (an arm
  // farther off, or another gate's road out), again while one more joins - one road a side, never round the wall; one no
  // road reaches keeps its passage, paved under its arch and in to the town's street
  while (far && left.length) {
    const still = left.filter((gate) => !layGate(gate, GATE_ROAD.far, true));
    if (still.length === left.length) break;
    left = still;
  }
  if (far) for (const gate of left) layGate(gate, 0, false, true);
  if (cut) joinArms(tilemap, paths, tileData, town, cut, ways);
  return laid;
}

/** FB1028 YARDS (the owner: every yard where #1184 stood it): the paths as #1184 laid them - the painter's, and the gates'
 *  roads of the wall it stood (`town.yard`, townGates.js), nothing taken up - for the yards' ground alone; null with no
 *  such wall. Run before layGateRoads, on copies. @param {Uint8Array} tilemap @param {?Uint8Array} paths
 *  @param {Uint8Array} tileData @param {any} town */
export function yardRoads(tilemap, paths, tileData, town) {
  if (!town?.yard || !paths) return null;
  const was = Uint8Array.from(paths);
  layGateRoads(Uint8Array.from(tilemap), was, tileData, town.yard);
  return was;
}

/** FB1028 ROADS: a painter's road or track tile - its record one of the two tables' (never a river's or a stream's, never
 *  water) - or a track's mark over dirt (written as nothing, VERGE1). @param {Uint8Array} tilemap @param {number} i */
const isArmTile = (tilemap, i) => tilemap[i] !== 0xff && (tilemap[i] === 0 || ARM_RECORDS.has(tilemap[i] & 0x3f));
const ARM_RECORDS = new Set([
  ...ROAD_RECORDS,
  ...TRACK_TILES.flatMap((t) => t ?? []).filter((r) => r > 0 && r !== TILE.NO_CHANGE),
]);

/**
 * FB1028 ROADS (the owner's staff, after #1184: "roads lead to nowhere"): A BAY WALL'S GROUND TAKES UP THE PAINTER'S ARMS.
 * GATE-ROADS slid each gate along the wall onto a street, and the arm it left ran on into blank wall. On the town's ground
 * (`ground`) every painter's tile outside the wall's inner face (`inside` 0) is taken up, and every one inside it joined
 * to those by painter's tiles (the arm's stub, between the wall and the town's blocks). A ring round the ground (the
 * yards' copies paint one) is off it and stays. Answers the tiles taken up.
 * @param {Uint8Array} tilemap @param {Uint8Array} paths @param {Uint8Array} inside @param {Uint8Array} ground
 */
export function takeUpArms(tilemap, paths, inside, ground) {
  const cut = new Uint8Array(D * D),
    stack = [];
  for (let i = 0; i < D * D; i++)
    if (paths[i] && ground[i] && !inside[i] && isArmTile(tilemap, i)) {
      cut[i] = 1;
      stack.push(i);
    }
  while (stack.length) {
    const i = /** @type {number} */ (stack.pop()),
      x = i % D,
      y = (i - x) / D;
    for (const [dx, dy] of STEPS) {
      const nx = x + dx,
        ny = y + dy,
        j = nx + ny * D;
      if (
        nx >= 0 &&
        ny >= 0 &&
        nx < D &&
        ny < D &&
        !cut[j] &&
        paths[j] &&
        ground[j] &&
        inside[j] &&
        isArmTile(tilemap, j)
      ) {
        cut[j] = 1;
        stack.push(j);
      }
    }
  }
  for (let i = 0; i < D * D; i++)
    if (cut[i]) {
      tilemap[i] = 0;
      paths[i] = 0;
    }
  return cut;
}

/**
 * FB1028 ROADS: EACH ARM CUT JOINED TO A GATE - an arm's end (a painter's tile beside one taken up) that no run of road
 * tiles joins to a gate's road has its way laid to the nearest gate's (gateWay, GATE_ROAD.reach), round houses and the
 * wall, never over water: a road's arm or a track's, as no ring round the town joins them (the yards' copies aside).
 * @param {Uint8Array} tilemap @param {Uint8Array} paths @param {Uint8Array} tileData @param {{ blocked: Uint8Array }} town
 * @param {Uint8Array} cut takeUpArms' @param {number[]} ways every gate's road's tiles
 */
function joinArms(tilemap, paths, tileData, town, cut, ways) {
  const road = (i) => !!paths[i] || (ROAD_RECORDS.includes(tilemap[i] & 0x3f) && tilemap[i] !== 0xff);
  const joined = new Uint8Array(D * D),
    stack = [];
  const reach = (from) => {
    for (const i of from)
      if (!joined[i]) {
        joined[i] = 1;
        stack.push(i);
      }
    while (stack.length) {
      const i = /** @type {number} */ (stack.pop()),
        x = i % D,
        y = (i - x) / D;
      for (const [dx, dy] of STEPS) {
        const nx = x + dx,
          ny = y + dy,
          j = nx + ny * D;
        if (nx >= 0 && ny >= 0 && nx < D && ny < D && !joined[j] && road(j)) {
          joined[j] = 1;
          stack.push(j);
        }
      }
    }
  };
  reach(ways);
  const goal = new Set(ways);
  for (let i = 0; i < D * D; i++) {
    if (!paths[i] || joined[i] || cut[i]) continue;
    const x = i % D,
      y = (i - x) / D;
    if (
      !STEPS.some(([dx, dy]) => {
        const nx = x + dx,
          ny = y + dy;
        return nx >= 0 && ny >= 0 && nx < D && ny < D && cut[nx + ny * D];
      })
    )
      continue;
    const away = (j) =>
      town.blocked[j] === GATE_BLOCK.hard || wet(tilemap, tileData, j)
        ? Infinity
        : town.blocked[j] === GATE_BLOCK.soft
          ? GATE_ROAD.flat
          : 1;
    const way = gateWay(i, away, (j) => goal.has(j));
    if (!way) continue;
    for (const j of way)
      if (!road(j)) {
        tilemap[j] = TILE.road;
        paths[j] = 1;
      }
    reach(way);
  }
}
