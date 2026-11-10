// @ts-check
// A ROAD RUNS ON INTO ITS TOWN, a departure from Basic Roads, whose PaintPath stops a road at the first tile a place
// stamped, most often a block's grass a few tiles short of its streets. Each road or track that reaches a place with
// stamped ground (a town, a manor, a temple, a tavern) is laid on from its tip, by the cheapest way round its houses, to
// a street of the place (never a lone tile of a block's dirt) or a road already joined to one; and the town's road parts
// the roads come into are joined, so a road through the pixel runs through the town. A place with no street (a farm's, a
// temple's grass) leads its roads to its main door (world/placeDoors.js). Run on the raw tilemap (x + y * 128, before the
// squares run), after the painters and the gates' roads. Pure and worker-safe.
import { gateWay, GATE_BLOCK, GATE_ROAD } from './gateRoads.js';
import { ROAD_RECORDS } from './roadEdge.js';
import { TILE } from './roadPainter.js';
import { WATER_MASK_TABLE } from '../water/waterCorners.js';
import { convertTile } from '../terrain/terrainSurface.js';

const SIDE = 128, CORNERS = 129;
/** A step's cost, a step on the town's stamped ground one: on the open ground round its outline thrice, and on its
 *  outline's unstamped ground twice, so a way crosses a few tiles of either to an opening near its end and never walks
 *  round the town when a way runs through it; how far a way reaches, past a village's trees; the least tiles a street's
 *  patch holds to end a way (a block's lone dirt tile is none); and how far a way joining two of the town's parts
 *  reaches - across a village whose roads in end on its two far sides, round its houses. */
export const WAY_IN = Object.freeze({ margin: 3, outline: 2, reach: 60, door: 60, street: 8, join: 120 });
/** How a door's front tile is found, in tiles: stepped along its outward normal from its middle, as far as `out` - past
 *  its house's lot (a big house's automap holds its own yard) and then at most `past` tiles of a flat or a model. */
export const WAY_DOOR = Object.freeze({ step: 0.25, out: 4, past: 1 });
const NO_DOOR = Object.freeze({ under: -1, front: -1 });

/** A door's tiles (`{ x, y, normalX, normalY }`, placeDoors.js), `blocked` its town's: the tile under it, just inside
 *  its face, and its front tile - the first open one past it, its house's tiles and at most WAY_DOOR.past of a flat's
 *  or a model's (its steps, its lamp), never past a house's tile after those; -1 for none.
 *  @param {{ x: number, y: number, normalX: number, normalY: number }} door @param {Uint8Array} blocked */
export function doorTiles(door, blocked) {
  const along = (/** @type {number} */ distance) => {
    const x = Math.floor(door.x + door.normalX * distance), y = Math.floor(door.y + door.normalY * distance);
    return x >= 0 && y >= 0 && x < SIDE && y < SIDE ? x + y * SIDE : -1;
  };
  const under = along(-WAY_DOOR.step);
  if (under < 0) return NO_DOOR;
  let passed = 0, last = under;
  for (let distance = WAY_DOOR.step; distance <= WAY_DOOR.out; distance += WAY_DOOR.step) {
    const j = along(distance);
    if (j < 0) break;
    if (j === last) continue;
    last = j;
    if (blocked[j] === GATE_BLOCK.hard) { if (passed) break; continue; }
    if (blocked[j]) { if (++passed > WAY_DOOR.past) break; continue; }
    return { under, front: j };
  }
  return { under, front: -1 };
}
const NEAR = Object.freeze([[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]);

/** Whether a laid tile is water or a river's: never a way's (an unlaid one, a track's mark, is the land's).
 *  @param {Uint8Array} tilemap @param {number} i */
const wet = (tilemap, i) => tilemap[i] !== 0 && (tilemap[i] === 0xff || !!WATER_MASK_TABLE[convertTile(tilemap[i])]);

/** Lay each road's and track's way into its pixel's town, in place, `blocked` the town's (townGates.js townWayBlocks: a
 * house or a wall never crossed): a painted run touching none of its streets is laid on from its tip, never over water
 * (`tileData`'s corners), to a street or a road already joined to one, else the nearest patch (or, with no street, the
 * door `rect.doors` names - placeDoors.js); then the town's road parts are joined, nearest first. A road in paving two
 * tiles wide on its arm's side, a track in dirt. Answers the ways.
 * @param {Uint8Array} tilemap @param {Uint8Array} paths @param {Uint8Array} blocked @param {Uint8Array} tileData 129 x 129
 * @param {{ xMin: number, xMax: number, yMin: number, yMax: number, mask?: ?Uint8Array, ring?: ?Uint8Array, doors?: ?Array<{ x: number, y: number, normalX: number, normalY: number }> }} rect
 */
export function layWaysIn(tilemap, paths, blocked, rect, tileData) {
  const inRect = (/** @type {number} */ i) => { const x = i % SIDE, y = (i - x) / SIDE; return x >= rect.xMin && x <= rect.xMax && y >= rect.yMin && y <= rect.yMax; };
  // the town's ground: its rect, its outline's ground (`mask`, which may run past the rect) and the band round it (`ring`)
  const within = (/** @type {number} */ i) => inRect(i) || !!rect.mask?.[i] || !!rect.ring?.[i];
  const paving = (/** @type {number} */ i) => ROAD_RECORDS.includes(tilemap[i] & 0x3f) && tilemap[i] !== 0xff;
  const town = (/** @type {number} */ i) => tilemap[i] !== 0 && !paths[i] && !wet(tilemap, i) && within(i);
  const arm = (/** @type {number} */ i) => !!paths[i] && !wet(tilemap, i);
  const bare = (/** @type {number} */ i) => { const x = i % SIDE, corner = x + ((i - x) / SIDE) * CORNERS; return tilemap[i] === 0 && !paths[i] && within(i) && !!tileData[corner] && !!tileData[corner + 1] && !!tileData[corner + CORNERS] && !!tileData[corner + CORNERS + 1]; };
  const around = (/** @type {number} */ i, /** @type {(x: number, y: number, j: number) => void} */ each) => {
    const x = i % SIDE, y = (i - x) / SIDE;
    for (const [dx, dy] of NEAR) if (x + dx >= 0 && y + dy >= 0 && x + dx < SIDE && y + dy < SIDE) each(x + dx, y + dy, x + dx + (y + dy) * SIDE);
  };
  const near = (/** @type {number} */ i, /** @type {(j: number) => boolean} */ test) => { let hit = false; around(i, (x, y, j) => { hit ||= test(j); }); return hit; };
  // the town's streets: each 8-connected patch of its stamped paving and dirt, numbered, and each patch's size
  const patch = new Int32Array(SIDE * SIDE).fill(-1), sizes = [];
  const streetTile = (/** @type {number} */ i) => town(i) && (paving(i) || (tilemap[i] & 0x3f) === TILE.dirt);
  for (let first = 0; first < SIDE * SIDE; first++) {
    if (patch[first] >= 0 || !streetTile(first)) continue;
    const tiles = [first];
    patch[first] = sizes.length;
    for (let k = 0; k < tiles.length; k++) around(tiles[k], (x, y, j) => { if (patch[j] < 0 && streetTile(j)) { patch[j] = sizes.length; tiles.push(j); } });
    sizes.push(tiles.length);
  }
  const street = (/** @type {number} */ i) => patch[i] >= 0 && !paths[i] && sizes[patch[i]] >= WAY_IN.street;
  const anyStreet = (/** @type {number} */ i) => patch[i] >= 0 && !paths[i];
  // the roads joined to the town's streets: a way may end on one, and cross none other
  const net = new Uint8Array(SIDE * SIDE);
  const open = (/** @type {number} */ i) => (blocked[i] === GATE_BLOCK.hard ? Infinity : net[i] ? GATE_ROAD.paved : bare(i) ? (rect.mask?.[i] ? WAY_IN.outline : WAY_IN.margin) : !town(i) ? Infinity : blocked[i] === GATE_BLOCK.soft ? GATE_ROAD.flat : paving(i) ? GATE_ROAD.paved : 1);
  // a place with no street: each door's front tile (doorTiles), on the place's ground; the tiles under doors never paved
  const fronts = new Set(), under = new Set();
  if (!sizes.some((size) => size >= WAY_IN.street))
    for (const door of rect.doors ?? []) {
      const { under: inside, front } = doorTiles(door, blocked);
      if (inside >= 0) under.add(inside);
      if (front >= 0 && (town(front) || bare(front) || arm(front))) fronts.add(front);
    }
  for (const i of under) fronts.delete(i);
  // the painted runs: each one's tiles, whether it is a road, and its tips (its tiles beside the town's stamped tiles) and
  // ends (beside them or the open margin), on the town's ground
  const runs = [], seen = new Uint8Array(SIDE * SIDE);
  for (let start = 0; start < SIDE * SIDE; start++) {
    if (seen[start] || !arm(start)) continue;
    const run = { tiles: [start], tips: /** @type {number[]} */ ([]), ends: /** @type {number[]} */ ([]), road: false, joined: false };
    seen[start] = 1;
    let roads = 0;
    for (let k = 0; k < run.tiles.length; k++) {
      const i = run.tiles[k];
      if (paving(i)) roads++;
      if (near(i, street)) run.joined = true;
      else if (within(i) && near(i, (j) => town(j) || bare(j))) { run.ends.push(i); if (near(i, town)) run.tips.push(i); }
      around(i, (x, y, j) => { if (!seen[j] && arm(j)) { seen[j] = 1; run.tiles.push(j); } });
    }
    run.road = roads * 2 >= run.tiles.length;
    if (run.joined) for (const i of run.tiles) net[i] = 1;
    if (run.joined || run.ends.length) runs.push(run);
  }
  let laid = 0;
  /** A way laid: its steps, and a road's second lane on the side its start's arm lies (so it runs on in the arm's line,
   *  not a tile across it), a diagonal step's corner on that side too, so the band is whole; never under a flat or model. */
  const lay = (/** @type {number[]} */ way, /** @type {boolean} */ road, toDoor = false) => {
    const put = (/** @type {number} */ i) => { tilemap[i] = road ? TILE.road : TILE.dirt; paths[i] = 1; net[i] = 1; };
    // a road met by a street of dirt runs on a tile into it, so its paving's line meets the street and stops short of none
    const end = way[way.length - 1], steps = way.slice(1, road && !net[end] && !paving(end) ? way.length : -1);
    if (toDoor && steps[steps.length - 1] !== end) steps.push(end);   // a door's front tile is its way's last
    if (!steps.length) return false;
    const x0 = way[0] % SIDE, y0 = (way[0] - x0) / SIDE, x1 = way[1] % SIDE, y1 = (way[1] - x1) / SIDE;
    const left = x0 - (y1 - y0) + (y0 + (x1 - x0)) * SIDE, right = x0 + (y1 - y0) + (y0 - (x1 - x0)) * SIDE, inside = (/** @type {number} */ j) => j >= 0 && j < SIDE * SIDE && !!paths[j];
    const side = inside(left) && !inside(right) ? -1 : 1;
    for (const i of steps) put(i);
    const widen = (/** @type {number} */ x, /** @type {number} */ y) => { const j = x + y * SIDE; if (x >= 0 && y >= 0 && x < SIDE && y < SIDE && open(j) < Infinity && blocked[j] !== GATE_BLOCK.soft && !net[j] && !paving(j) && !street(j) && !under.has(j)) put(j); };
    if (road) for (let k = 0; k + 1 < way.length - 1; k++) {
      const fromX = way[k] % SIDE, fromY = (way[k] - fromX) / SIDE, toX = way[k + 1] % SIDE, toY = (way[k + 1] - toX) / SIDE, dx = toX - fromX, dy = toY - fromY;
      if (dx && dy) widen((dx * dy > 0) === side > 0 ? fromX + dx : fromX, (dx * dy > 0) === side > 0 ? fromY : fromY + dy);
      widen(toX + side * dy, toY - side * dx);
    }
    laid++;
    return true;
  };
  /** A run's way to a goal: from its tips, else its ends (a flat or a model crossed at its cost: round it where that is
   *  the shorter, under it where a way round would leave the town). */
  const wayOf = (/** @type {any} */ run, /** @type {(i: number) => boolean} */ goal) => {
    for (const from of [run.tips, run.ends]) {
      if (!from.length) continue;
      const way = gateWay(from, open, goal, WAY_IN.reach);
      if (way) return way;
    }
    return null;
  };
  const joinRun = (/** @type {any} */ run, /** @type {(i: number) => boolean} */ goal) => {
    const way = wayOf(run, goal);
    if (!way) return false;
    lay(way, run.road);
    for (const i of run.tiles) net[i] = 1;
    run.joined = true;
    return true;
  };
  // each run on to a street or a joined road, again while one more joins (so the order of the runs decides nothing);
  // the rest to the nearest patch of the town's paving or dirt (a farm's yard: its road's end as ever, its door's way
  // from it or the nearer road after)
  for (let more = true; more; ) {
    more = false;
    for (const run of runs) if (!run.joined && joinRun(run, (i) => street(i) || !!net[i])) more = true;
  }
  for (const run of runs) if (!run.joined) joinRun(run, (i) => anyStreet(i) || !!net[i]);
  // the town's road parts the runs came into, joined nearest first, so a road through the pixel runs through the town
  const part = new Int32Array(SIDE * SIDE).fill(-1), parts = [];
  const joinable = (/** @type {number} */ i) => !!net[i] || street(i);
  for (const run of runs) {
    if (!run.joined || part[run.tiles[0]] >= 0) continue;
    const tiles = [run.tiles[0]], id = parts.length;
    part[tiles[0]] = id;
    for (let k = 0; k < tiles.length; k++) around(tiles[k], (x, y, j) => { if (part[j] < 0 && joinable(j)) { part[j] = id; tiles.push(j); } });
    parts.push({ tiles, road: runs.some((one) => one.road && part[one.tiles[0]] === id) });
  }
  // and each run no street is in reach of (a temple's or a farm's grass, a city's ring of farms) a part of its own, so a
  // road that comes by runs on past the place or into the town, never stopping at a yard's edge nor left in pieces
  for (const run of runs) {
    if (run.joined) continue;
    for (const i of run.tiles) { part[i] = parts.length; net[i] = 1; }   // a way may run along it
    parts.push({ tiles: run.tiles, road: run.road });
  }
  joinParts(parts, part);
  if (fronts.size && parts.length) toDoor();
  return laid;

  /** The roads come into a place with no street, joined, lead on to its door: from the nearest of them to the nearest
   *  door's front tile, round its houses and never across a flat or a model, in the kind of the road it leaves. */
  function toDoor() {
    const from = [];
    for (let i = 0; i < SIDE * SIDE; i++) {
      if (!net[i]) continue;
      if (fronts.has(i)) return;   // a road at the door already
      from.push(i);
    }
    const doorOpen = (/** @type {number} */ i) => (under.has(i) || blocked[i] === GATE_BLOCK.soft ? Infinity : open(i));
    const way = gateWay(from, doorOpen, (i) => fronts.has(i), WAY_IN.door);
    if (way) lay(way, paving(way[0]), true);
  }

  /** Parts (each its `tiles` and whether it is a `road`, `of[i]` a tile's part), joined nearest first within
   *  WAY_IN.join: from the first, then from each part none reached, so two that can meet always do. A road's way between
   *  two roads, else a track's. */
  function joinParts(/** @type {Array<{ tiles: number[], road: boolean }>} */ list, /** @type {Int32Array} */ of) {
    const held = new Set();
    const goal = (/** @type {number} */ i) => of[i] >= 0 && !held.has(of[i]);
    // never round the town's outside: the band past its outline is no join's (a gate's road keeps off it too)
    const joinOpen = (/** @type {number} */ i) => (rect.mask && bare(i) && !rect.mask[i] ? Infinity : open(i));
    const next = (/** @type {number[]} */ grown) => (held.size < list.length ? gateWay(grown, joinOpen, goal, WAY_IN.join) : null);
    for (let seed = 0; seed + 1 < list.length && held.size < list.length; seed++) {
      if (held.has(seed)) continue;
      held.add(seed);
      const grown = [...list[seed].tiles];
      let road = list[seed].road;
      for (let way = next(grown); way; way = next(grown)) {
        const to = of[way[way.length - 1]];
        lay(way, road && list[to].road);
        held.add(to);
        grown.push(...way, ...list[to].tiles);
        road ||= list[to].road;
      }
    }
  }
}
