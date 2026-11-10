// @ts-check
// A PORT TOWN'S PLACES AT THE WATER, AT ITS PIXEL'S BUILD (world/portShore.js places them, world/portPlatform.js stands
// them): the land read off the pixel's own ground - its height, its water tiles, the sea's top - with every place nothing
// may stand on (the painter's roads, a camp, a grown town's ground, a walled town's wall, the town's held ground), and
// what a moved place asks of the pixel: its platform's ground, a lane from its gate to the town's roads, its footprint
// stamped into the ground's lines (no blade grows through its floor), its trees kept off it and its footprint kept from
// the harbour's berths (systems/naval/harbourKeep.js). Not a DFU member: Daggerfall has no ports of its own.
import { shorePortSites, shoreGrid, rectGap, PORT_SHORE } from '../world/portShore.js';
import { planHarbour, HARBOUR, YARD_QUARTER, LIGHT_QUARTER } from '../world/harbourQuarter.js';
import { platformGround, PORT_GATES, PORT_PLATFORM, stairRun, placeFoot, gateOf, buildHarbourPaving, HARBOUR_PAVING } from '../world/portPlatform.js';
import { PORT_FOOT, siteToLocation } from '../world/portSites.js';
import { walkGroundAt } from '../world/terrain/terrainSurface.js';
import { tileWaters } from '../world/settlement/settlementStand.js';
import { NAV_CELL, NAV_CELLS_PER_BLOCK } from '../world/city/cityNavigation.js';
import { TERRAIN_SIZE } from '../world/terrain/terrainSampler.js';
import { gateWay } from '../world/road/gateRoads.js';
import { ROAD_RECORDS } from '../world/road/roadEdge.js';
import { TILE } from '../world/road/roadPainter.js';
import { WAY_IN } from '../world/road/waysIn.js';
import { stampWays } from '../world/road/roadLine.js';
import { registerPortKeep } from '../systems/naval/harbourKeep.js';
import { PORT_HAMLET } from '../world/portHamlet.js';

/** In metres and tiles: the tile's side, a lane's half width, the margin a platform's footprint is stamped and its trees
 *  kept off, the most a lane is searched for (a tile's cost each), and a lane's cost a metre of a tile's steepness. */
export const PORT_LANE = Object.freeze({ tile: 6.4, half: 1.1, margin: 1.5, reach: 60, climb: 0.6 });
/**
 * @typedef {{ sites: any[], ground?: ?{ width: number, height: number, blocked: Uint8Array, road: Uint8Array },
 *   dfLocation: any, locOrigin: number[], samples: any, tilemap: Uint8Array, paths: ?Uint8Array, roadLine: ?Uint32Array,
 *   seaY: number, rects?: number[][], keep?: ?((x: number, z: number) => boolean), pinned?: boolean,
 *   toward?: ?number[], file?: boolean }} ShoreStand
 */
const DIM = 128;
/** A town's street's tiles: its paving and its dirt. */
const STREET_RECORDS = Object.freeze([...ROAD_RECORDS, TILE.dirt]);
/** Whether a tile is one of the town's streets: a patch of its paving and dirt (8-way) of WAY_IN.street tiles or more,
 *  as a way in ends on - never a lone tile of a yard's dirt. `inTown(i)` a tile of its blocks. */
function streetsOf(/** @type {Uint8Array} */ tilemap, /** @type {(i: number) => boolean} */ inTown) {
  const patch = new Int32Array(DIM * DIM).fill(-1),
    sizes = [];
  const on = (/** @type {number} */ i) => inTown(i) && STREET_RECORDS.includes(tilemap[i] & 0x3f);
  for (let first = 0; first < DIM * DIM; first++) {
    if (patch[first] >= 0 || !on(first)) continue;
    const tiles = [first];
    patch[first] = sizes.length;
    for (let k = 0; k < tiles.length; k++) {
      const col = tiles[k] % DIM,
        row = (tiles[k] - col) / DIM;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const nextCol = col + dx,
            nextRow = row + dy,
            next = nextCol + nextRow * DIM;
          if (nextCol >= 0 && nextRow >= 0 && nextCol < DIM && nextRow < DIM && patch[next] < 0 && on(next)) {
            patch[next] = sizes.length;
            tiles.push(next);
          }
        }
    }
    sizes.push(tiles.length);
  }
  return (/** @type {number} */ i) => patch[i] >= 0 && sizes[patch[i]] >= WAY_IN.street;
}
/** Which side of a rect [x0, z0, x1, z1] a place's front is on, by its turn (YARD_TURNS: 0 fronts +z, 1 +x, 2 -z, 3 -x). */
const FRONT_SIDE = Object.freeze([3, 2, 1, 0]);

/** The town's ground left (world/merchantYards/merchantYardSites.js townGroundSteps': its navgrid's cells, its buildings,
 *  fields, roads, yards and port places closed on it): whether a point of the location frame is held - off it, closed or
 *  a road. */
const townHeld = (/** @type {{ width: number, height: number, blocked: Uint8Array, road: Uint8Array }} */ grid) => (/** @type {number} */ x, /** @type {number} */ z) => {
  const i = Math.floor(x / NAV_CELL),
    j = Math.floor(z / NAV_CELL);
  return i < 0 || j < 0 || i >= grid.width || j >= grid.height || !!grid.blocked[j * grid.width + i] || !!grid.road[j * grid.width + i];
};

/**
 * The port's places moved to the water, and what that asks of the pixel: `sites` the town ground's, `ground` what is
 * left of it, `samples`, `tilemap`, `paths` its ground, tiles and roads, `rects` a camp's or grown town's, `keep(x, z)`
 * its wall's, `pinned` a row's town; `toward` a hamlet's seam (location frame), where its lanes and its quarter's way to
 * the town run in place of the town's roads (scenes/portHamletStand.js); `file` false answers the keep's rects in place of
 * filing them. Answers `{ sites, clear, lanes, starts, ends, harbour, townward, dry, keep }`: `clear(x, z)` a point kept
 * clear, `lanes` the stretches stamped, `starts` and `ends` each lane's start, tiles and what its last is on (`road`,
 * `street`, `seam`, else `town`), `harbour` the quarter's places, `townward` where the plaza's lane begins, `dry` the
 * port's places where no shore here takes its yard (none of them stands here), `keep` the rects unfiled.
 * @param {ShoreStand} o
 */
export function standPortsOnShore({ sites, ground = null, dfLocation, locOrigin, samples, tilemap, paths, roadLine, seaY, rects = [], keep = null, pinned = false, toward = null, file = true }) {
  const exterior = dfLocation?.exterior?.exteriorData,
    block = NAV_CELL * NAV_CELLS_PER_BLOCK;
  if (!sites?.length || !exterior || !locOrigin) return { sites, clear: null, lanes: 0 };
  const [originX, , originZ] = locOrigin,
    waters = tileWaters(tilemap);
  const tileOf = (/** @type {number} */ localX, /** @type {number} */ localZ) => {
    const col = Math.floor(localX / PORT_LANE.tile),
      row = Math.floor(localZ / PORT_LANE.tile);
    return col >= 0 && row >= 0 && col < DIM && row < DIM ? row * DIM + col : -1;
  };
  const inRects = (/** @type {number} */ localX, /** @type {number} */ localZ) => {
    const col = localX / PORT_LANE.tile,
      row = localZ / PORT_LANE.tile;
    return rects.some((rect) => col >= rect[0] && col < rect[2] && row >= rect[1] && row < rect[3]);
  };
  const town = [0, 0, exterior.width * block, exterior.height * block],
    reach = toward ? PORT_HAMLET.reach : PORT_SHORE.reach; // a hamlet's shore as far as its harbour reaches
  const land = {
    height: (/** @type {number} */ x, /** @type {number} */ z) => {
      const localX = originX + x,
        localZ = originZ + z;
      return localX < 0 || localZ < 0 || localX > TERRAIN_SIZE || localZ > TERRAIN_SIZE ? NaN : walkGroundAt(samples, localX, localZ);
    },
    wet: (/** @type {number} */ x, /** @type {number} */ z) => waters(originX + x, originZ + z),
    sea: seaY,
    closed: (/** @type {number} */ x, /** @type {number} */ z) => {
      const localX = originX + x,
        localZ = originZ + z,
        tile = tileOf(localX, localZ);
      return (tile >= 0 && !!paths?.[tile]) || inRects(localX, localZ) || !!keep?.(x, z);
    },
    town,
    held: ground ? townHeld(ground) : null,
    bounds: [Math.max(-originX + 2, town[0] - reach), Math.max(-originZ + 2, town[1] - reach), Math.min(TERRAIN_SIZE - originX - 2, town[2] + reach), Math.min(TERRAIN_SIZE - originZ - 2, town[3] + reach)],
  };
  const grid = shoreGrid(land),
    found = shorePortSites(sites, land, pinned, grid);
  // a place no shore here takes stands nowhere on this ground; a yard's is a hamlet's to look for, with the port's
  // quarter (portHamletStand.js), and a hamlet whose yard none takes stands nothing
  const dry = found.some((site) => site.kind === 'shipyard' && site.dry) ? sites.filter((_, i) => found[i].dry) : null;
  if (dry && toward) return { sites: [], clear: null, lanes: 0, harbour: null, dry };
  const placed = found.filter((site) => !site.dry);
  const moved = placed.filter((site) => site.shore);
  for (const site of moved) standOnPlatform(site, land.height, site.shore.level, seaY);
  if (!moved.length) return { sites: placed, clear: null, lanes: 0, harbour: null, dry };
  // a port standing apart from its town: its harbour quarter round it
  const harbour = dry ? null : harbourOf({ grid, land, placed, moved, town, seaY, dfLocation, toward });
  const standing = [...moved, ...(harbour?.buildings ?? [])],
    plaza = harbour?.plan.plaza ?? null;
  const keepRects = [
    ...standing.map((site) => site.shore.rect),
    ...moved.filter((site) => site.kind === 'shipyard').map(waysRect),
    ...(plaza ? [[plaza.at[0] - plaza.r, plaza.at[1] - plaza.r, plaza.at[0] + plaza.r, plaza.at[1] + plaza.r]] : []),
  ];
  if (file) registerPortKeep((dfLocation.mapTableData?.mapId ?? 0) >>> 0, keepRects, keepPart(toward));
  // each place's ground, its trees kept off, stamped into the lines; a lane from each port place's gate to the town's roads
  const margin = PORT_LANE.margin,
    feet = [
      ...standing.map((site) => {
        // its rect and margin, and its stair down from the gate before its front
        const rect = site.shore.rect.map((edge, i) => edge + (i < 2 ? -margin : margin)),
          front = FRONT_SIDE[site.turn ?? 0];
        rect[front] += (front < 2 ? -1 : 1) * stairRun(site.shore.ground.gate ?? 0);
        return rect;
      }),
      ...(harbour ? harbour.plan.boats.map((boat) => boat.rect) : []),
    ].map((rect) => rect.map((edge, i) => edge + (i % 2 ? originZ : originX)));
  // the plaza's disc and its margin, pixel-local
  const onPlaza = (/** @type {number} */ localX, /** @type {number} */ localZ) =>
    !!plaza && (localX - originX - plaza.at[0]) ** 2 + (localZ - originZ - plaza.at[1]) ** 2 <= (plaza.r + margin) ** 2;
  const clear = (/** @type {number} */ localX, /** @type {number} */ localZ) => onPlaza(localX, localZ) || feet.some((rect) => localX >= rect[0] && localX <= rect[2] && localZ >= rect[1] && localZ <= rect[3]);
  let lanes = 0;
  const starts = [], ends = [];
  if (roadLine) {
    const tileM = PORT_LANE.tile,
      fields = feet.map((rect) => [rect[0] / tileM, rect[1] / tileM, rect[2] / tileM, rect[1] / tileM, rect[2] / tileM, rect[3] / tileM, rect[0] / tileM, rect[3] / tileM]),
      lanesOut = [];
    const { inTown, street, built, steep } = laneGround({ tilemap, samples, ground, originX, originZ, town });
    // a hamlet's lanes run to the tile its seam crosses, on its own side
    const towardTile = toward ? clampedTile(originX + toward[0], originZ + toward[1]) : -1;
    // the quarter's paths under its cobbles, so no blade grows through them
    for (const [startX, startZ, endX, endZ] of harbour?.plan.paths ?? []) lanesOut.push([(originX + startX) / tileM, (originZ + startZ) / tileM, (originX + endX) / tileM, (originZ + endZ) / tileM, HARBOUR_PAVING.half / tileM]);
    for (const site of moved) {
      if (harbour?.linked.includes(site)) continue; // its path to the plaza is its way to the town
      const foot = PORT_FOOT[site.kind],
        // the quarter's anchor leaves for the town from its plaza's rim; any other place from before its gate
        [gateX, gateZ] = harbour?.anchor === site && harbour.townward ? harbour.townward : siteToLocation(site, PORT_GATES[site.kind].x, foot.hz + 2 + stairRun(site.shore.ground.gate ?? 0));
      const from = tileOf(originX + gateX, originZ + gateZ);
      if (from < 0) continue;
      starts.push([gateX, gateZ]);
      const open = (/** @type {number} */ i) => {
        const localX = (i % DIM) * tileM + tileM / 2,
          localZ = Math.floor(i / DIM) * tileM + tileM / 2;
        if (waters(localX, localZ) || inRects(localX, localZ) || clear(localX, localZ) || built(i)) return Infinity;
        return 1 + PORT_LANE.climb * steep(i);
      };
      // on to the hamlet's seam; else on to a road or one of the town's streets; else, as far as the town's blocks
      const way = toward ? gateWay(from, open, (i) => i === towardTile, PORT_HAMLET.laneReach) : gateWay(from, open, (i) => !!paths?.[i] || street(i), PORT_LANE.reach) ?? gateWay(from, open, (i) => !!paths?.[i] || inTown(i), PORT_LANE.reach);
      if (!way || way.length < 2) continue;
      const to = way[way.length - 1];
      ends.push({ from, to, on: toward ? 'seam' : paths?.[to] ? 'road' : street(to) ? 'street' : 'town', tiles: way });
      lanesOut.push(...laneAlong(way, [gateX + originX, gateZ + originZ], toward ? [toward[0] + originX, toward[1] + originZ] : null));
    }
    lanes = lanesOut.length;
    stampWays(roadLine, { lanes: lanesOut, fields, squares: plaza ? [[(originX + plaza.at[0]) / tileM, (originZ + plaza.at[1]) / tileM, plaza.r / tileM, 0]] : [] });
  }
  return { sites: placed, clear, lanes, starts, ends, harbour: harbour?.sites ?? null, townward: harbour?.townward ?? null, dry, keep: file ? null : keepRects };
}

/** The harbour keep's part a stand files its places under: a hamlet's apart from its town's own shore's. */
export const keepPart = (/** @type {?number[]} */ toward) => (toward ? 'hamlet' : 'town');
/** The tile holding a pixel-local point, held to the pixel: a seam's point lies on its edge. */
const clampedTile = (/** @type {number} */ localX, /** @type {number} */ localZ) =>
  Math.max(0, Math.min(DIM - 1, Math.floor(localZ / PORT_LANE.tile))) * DIM + Math.max(0, Math.min(DIM - 1, Math.floor(localX / PORT_LANE.tile)));

/**
 * The ground a lane is laid over, by its tiles (`row * 128 + col`): `inTown` a tile of the town's blocks (`town` in the
 * location frame, its origin at `originX`, `originZ` in the pixel), `street` one of its streets (streetsOf), `built` one
 * its buildings, fields or yards hold (the ground's cell under the tile's middle, its streets' cells open) - a lane goes
 * round it - and `steep` how much a tile's ground differs from a neighbour's at most (m): a lane climbs the gentlest way.
 * @param {{ tilemap: Uint8Array, samples: any, ground: ?{ width: number, height: number, blocked: Uint8Array, road: Uint8Array }, originX: number, originZ: number, town: number[] }} o
 */
function laneGround({ tilemap, samples, ground, originX, originZ, town }) {
  const tileM = PORT_LANE.tile;
  const inTown = (/** @type {number} */ i) => {
    const x = (i % DIM) * tileM + tileM / 2 - originX,
      z = Math.floor(i / DIM) * tileM + tileM / 2 - originZ;
    return x >= town[0] && x <= town[2] && z >= town[1] && z <= town[3];
  };
  const street = streetsOf(tilemap, inTown);
  const built = (/** @type {number} */ i) => {
    if (!ground || !inTown(i)) return false;
    const col = Math.floor(((i % DIM) * tileM + tileM / 2 - originX) / NAV_CELL),
      row = Math.floor((Math.floor(i / DIM) * tileM + tileM / 2 - originZ) / NAV_CELL);
    if (col < 0 || row < 0 || col >= ground.width || row >= ground.height) return false;
    return !!ground.blocked[row * ground.width + col] && !ground.road[row * ground.width + col];
  };
  const tileH = (/** @type {number} */ i) => walkGroundAt(samples, (i % DIM) * tileM + tileM / 2, Math.floor(i / DIM) * tileM + tileM / 2);
  const steep = (/** @type {number} */ i) => {
    const x = i % DIM,
      y = Math.floor(i / DIM),
      height = tileH(i);
    let most = 0;
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
      const nextCol = x + dx,
        nextRow = y + dy;
      if (nextCol >= 0 && nextRow >= 0 && nextCol < DIM && nextRow < DIM) most = Math.max(most, Math.abs(tileH(nextRow * DIM + nextCol) - height));
    }
    return most;
  };
  return { inTown, street, built, steep };
}

/** A lane's stretches for the ground's lines (tiles, roadLine.js stampWays' `lanes`): tile middle to tile middle along
 *  `way`, from its first tile's middle to `start` (pixel-local metres, the gate itself), and from its last tile's middle
 *  to `end` where one is named (a seam's point). @param {number[]} way @param {number[]} start @param {?number[]} end */
function laneAlong(way, start, end) {
  const tileM = PORT_LANE.tile,
    half = PORT_LANE.half / tileM,
    out = [];
  for (let k = 1; k < way.length; k++) {
    const a = way[k - 1],
      b = way[k];
    out.push([(a % DIM) + 0.5, Math.floor(a / DIM) + 0.5, (b % DIM) + 0.5, Math.floor(b / DIM) + 0.5, half]);
  }
  // and the last stretch from the tile's middle to the gate itself
  out.push([(way[0] % DIM) + 0.5, Math.floor(way[0] / DIM) + 0.5, start[0] / tileM, start[1] / tileM, half]);
  const last = way[way.length - 1];
  if (end) out.push([(last % DIM) + 0.5, Math.floor(last / DIM) + 0.5, end[0] / tileM, end[1] / tileM, half]);
  return out;
}

/** A town's street tiles (`row * 128 + col`, streetsOf's patches of its paving and dirt in its blocks), in order:
 *  `locOrigin` its origin in its pixel, `town` its blocks in the location frame.
 *  @param {{ tilemap: Uint8Array, locOrigin: number[], town: number[] }} o */
export function townStreetTiles({ tilemap, locOrigin, town }) {
  const { street } = laneGround({ tilemap, samples: null, ground: null, originX: locOrigin[0], originZ: locOrigin[2], town });
  const out = [];
  for (let i = 0; i < DIM * DIM; i++) if (street(i)) out.push(i);
  return out;
}

/**
 * THE TOWN'S HALF OF A HAMLET'S ROAD (scenes/portHamletStand.js): from its seam's point (`seam`, pixel-local metres, on
 * the pixel's edge) on to one of the town's roads or streets, round what its buildings hold, by a port lane's own law -
 * its stretches for the ground's lines, or null where no way runs within PORT_LANE.reach. `locOrigin` the town's origin in
 * its pixel, `town` its blocks in the location frame, `ground` what is left of its ground, `rects` a camp's or a grown
 * town's (tiles).
 * @param {{ tilemap: Uint8Array, paths: ?Uint8Array, samples: any, ground?: ?{ width: number, height: number, blocked: Uint8Array, road: Uint8Array }, locOrigin: number[], town: number[], seam: number[], rects?: number[][] }} o
 */
export function townLaneFrom({ tilemap, paths, samples, ground = null, locOrigin, town, seam, rects = [] }) {
  const [originX, , originZ] = locOrigin,
    waters = tileWaters(tilemap),
    tileM = PORT_LANE.tile;
  const { street, built, steep } = laneGround({ tilemap, samples, ground, originX, originZ, town });
  const inRects = (/** @type {number} */ col, /** @type {number} */ row) => rects.some((rect) => col >= rect[0] && col < rect[2] && row >= rect[1] && row < rect[3]);
  const open = (/** @type {number} */ i) => {
    const col = i % DIM,
      row = Math.floor(i / DIM);
    if (waters(col * tileM + tileM / 2, row * tileM + tileM / 2) || inRects(col + 0.5, row + 0.5) || built(i)) return Infinity;
    return 1 + PORT_LANE.climb * steep(i);
  };
  const from = clampedTile(seam[0], seam[1]);
  if (!(open(from) < Infinity)) return null;
  const way = gateWay(from, open, (i) => !!paths?.[i] || street(i), PORT_LANE.reach);
  if (!way) return null;
  const to = way[way.length - 1];
  return { lanes: laneAlong(way, seam, null), to, on: paths?.[to] ? 'road' : 'street', tiles: way };
}

/** A moved yard's ways in the location frame, [x0, z0, x1, z1]: their stretch of its back, out as far as a slipway runs
 *  past its platform (portPlatform.js), so no berth's quay lands on them. */
function waysRect(/** @type {any} */ site) {
  const [from, to] = /** @type {number[]} */ (PORT_GATES.shipyard.ways),
    halfZ = /** @type {{ hz: number }} */ (placeFoot('shipyard')).hz;
  const [firstX, firstZ] = siteToLocation(site, from, -halfZ - PORT_PLATFORM.slipMost),
    [lastX, lastZ] = siteToLocation(site, to, -halfZ);
  return [Math.min(firstX, lastX), Math.min(firstZ, lastZ), Math.max(firstX, lastX), Math.max(firstZ, lastZ)];
}
/** A place's platform on the land: its floor's lift over the ground at its middle and the ground round its edges. */
function standOnPlatform(/** @type {any} */ site, /** @type {(x: number, z: number) => number} */ height, /** @type {number} */ level, /** @type {number} */ seaY) {
  site.shore.lift = level - height(site.x, site.z);
  site.shore.ground = platformGround(site, height, level, seaY);
}

/**
 * THE HARBOUR QUARTER of a port standing apart from its town (world/harbourQuarter.js): laid round its yard where the
 * yard stands HARBOUR.apart from the town's blocks, else round its light - its buildings on their platforms, its lamps,
 * well and boats on the ground, and its paving - each a place the port's host stands (`sites`), keyed off the town's map
 * id; null where it stands by its town or nothing fits. `toward` a hamlet's seam, its way to the town.
 * @param {{ grid: any, land: any, placed: any[], moved: any[], town: number[], seaY: number, dfLocation: any, toward?: ?number[] }} o
 */
function harbourOf({ grid, land, placed, moved, town, seaY, dfLocation, toward = null }) {
  const apart = (/** @type {any} */ site) => rectGap(site.shore.rect, town) >= HARBOUR.apart;
  const anchor = moved.find((site) => site.kind === 'shipyard' && apart(site)) ?? moved.find((site) => site.kind === 'lighthouse' && apart(site));
  if (!anchor) return null;
  const others = placed
    .filter((site) => site !== anchor && placeFoot(site.kind))
    .map((site) => site.shore?.rect ?? rectOfPlace(site));
  const foot = /** @type {{ hx: number, hz: number }} */ (placeFoot(anchor.kind));
  // the other place moved to the shore (the light by a yard's quarter): its gate a path to the plaza
  const near = moved.filter((site) => site !== anchor),
    links = near.map((site) => siteToLocation(site, gateOf(site.kind).x, /** @type {{ hz: number }} */ (placeFoot(site.kind)).hz + stairRun(site.shore.ground.gate ?? 0)));
  const plan = planHarbour({
    grid,
    anchor: { ...anchor, rect: anchor.shore.rect },
    others,
    links,
    town: toward ? [toward[0], toward[1], toward[0], toward[1]] : town,
    gate: [gateOf(anchor.kind).x, foot.hz + stairRun(anchor.shore.ground.gate ?? 0)],
    footOf: placeFoot,
    kinds: anchor.kind === 'shipyard' ? YARD_QUARTER : LIGHT_QUARTER,
  });
  if (!plan) return null;
  const mapId = (dfLocation.mapTableData?.mapId ?? 0) >>> 0,
    owner = { mapId, regionIndex: anchor.regionIndex, race: anchor.race, townName: anchor.townName },
    sites = [],
    buildings = [];
  plan.buildings.forEach((b, i) => {
    const site = { ...owner, kind: b.kind, key: `${mapId}:harbour:${b.kind}:${i}`, x: b.x, z: b.z, turn: b.turn, yaw: b.yaw, shore: { level: b.level, low: b.low, rect: b.rect } };
    standOnPlatform(site, land.height, b.level, seaY);
    buildings.push(site);
    sites.push(site);
  });
  plan.lamps.forEach(([x, z], i) => sites.push({ ...owner, kind: 'lamp', key: `${mapId}:harbour:lamp:${i}`, x, z, turn: 0, yaw: 0 }));
  if (plan.well) sites.push({ ...owner, kind: 'well', key: `${mapId}:harbour:well`, x: plan.well[0], z: plan.well[1], turn: 0, yaw: 0 });
  plan.boats.forEach((boat, i) => sites.push({ ...owner, kind: 'boat', key: `${mapId}:harbour:boat:${i}`, x: boat.x, z: boat.z, turn: boat.turn, yaw: boat.yaw }));
  // the way to the town leaves from the plaza's rim: a cobbled stub out past its margin, where the lane begins
  let townward = null;
  if (plan.plaza) {
    const [atX, atZ] = plan.plaza.at,
      runX = plan.toTown[0] - atX,
      runZ = plan.toTown[1] - atZ,
      len = Math.sqrt(runX * runX + runZ * runZ);
    if (len > plan.plaza.r + PORT_LANE.margin + 1) {
      const out = plan.plaza.r + PORT_LANE.margin + 1;
      townward = [atX + (runX / len) * out, atZ + (runZ / len) * out];
      plan.paths.push([atX + (runX / len) * plan.plaza.r, atZ + (runZ / len) * plan.plaza.r, townward[0], townward[1]]);
    }
  }
  const base = land.height(plan.focus[0], plan.focus[1]);
  sites.push({ ...owner, kind: 'paving', key: `${mapId}:harbour:paving`, x: plan.focus[0], z: plan.focus[1], turn: 0, yaw: 0, paving: buildHarbourPaving(plan, land.height, base) });
  return { plan, sites, buildings, anchor, townward, linked: near.filter((_, i) => plan.linked[i]) };
}
/** A port place standing on its town's ground: its footprint's rect from its middle and turn. @param {any} site */
function rectOfPlace(site) {
  const foot = /** @type {{ hx: number, hz: number }} */ (placeFoot(site.kind)),
    [halfX, halfZ] = (site.turn ?? 0) % 2 ? [foot.hz, foot.hx] : [foot.hx, foot.hz];
  return [site.x - halfX, site.z - halfZ, site.x + halfX, site.z + halfZ];
}
