// @ts-check
// A HARBOUR HAMLET AT THE PIXELS' BUILDS (world/portHamlet.js holds its map laws). A port town whose own pixel's shore
// takes no shipyard (scenes/portShoreStand.js answers its places `dry`) stands neither place there. Its pixel's build
// names the hamlet's pixel, the seam its road crosses and the town's half of that road (`hamletWantOf`), and files the
// want here. The hamlet's pixel's build looks for the port's places on its own ground, in the town's location frame
// carried across the seam (`standHamletsOn`): the same shore search, platforms, harbour quarter and keep as a town's own
// shore, its lanes run to the seam, its ground's lines stamped and its trees kept off. The plan is filed by the town's
// map id and joined to the town's pixel (`hamletPublished`): its places among the town's, its road's half stamped.
//
// Each half reads its own pixel's ground and the map alone, so every client stands the same hamlet whichever pixel builds
// first: a pixel built before the want it should have read is built again (`stale`). Not a DFU member.
import { standPortsOnShore, townLaneFrom, townStreetTiles } from './portShoreStand.js';
import { hamletSide, seawardAnchor, hamletSeam, hamletOrigin } from '../world/portHamlet.js';
import { generateSamples } from '../world/terrain/terrainSampler.js';
import { stampWays } from '../world/road/roadLine.js';
import { NAV_CELL, NAV_CELLS_PER_BLOCK } from '../world/city/cityNavigation.js';
import { TERRAIN_TILE_DIM } from '../world/terrain/terrainSurface.js';
import { registerPortKeep } from '../systems/naval/harbourKeep.js';

/** The towns kept: wants and plans of the latest few. */
export const HAMLETS_KEPT = 64;
/** Each want, by its town's map id. @type {Map<number, any>} */
const _wants = new Map();
/** Each plan, by its town's map id: `{ sig, sites, harbour, clear }`, the want's sig it was made for. @type {Map<number, any>} */
const _plans = new Map();
/** A want let go (its town's shore took its yard again), by its town's map id: the pixel it named, and its sig. */
const _dropped = new Map();
/** Daggerfall's own ground of a few pixels (the hamlet's side is read off it), by `x,y`. */
const _samples = new Map();

const keepFew = (/** @type {Map<any, any>} */ map) => {
  while (map.size > HAMLETS_KEPT) map.delete(map.keys().next().value);
};
/** Daggerfall's own samples of a pixel (terrainSampler.js generateSamples, no landforms), kept for the next ask. */
function samplesOn(/** @type {any} */ woods, /** @type {number} */ x, /** @type {number} */ y) {
  const k = `${x},${y}`;
  let had = _samples.get(k);
  if (had?.woods !== woods) {
    had = { woods, samples: generateSamples(woods, x, y) };
    _samples.set(k, had);
    while (_samples.size > 16) _samples.delete(_samples.keys().next().value);
  }
  return had.samples;
}

/**
 * THE TOWN'S HALF: a port town whose shore gave its yard none (`dry`, standPortsOnShore's - the places as its ground
 * placed them) wants a hamlet on the neighbour that holds its nearest coast. Answers the want, filed, or null (no
 * neighbour holds the sea: the port stands neither place). `locOrigin` its location's origin in its pixel, `gates` its
 * walled gates (townGates.js townGateRoads' `gates`), `ground` what is left of its ground, `rects` a camp's or a grown
 * town's (tiles); `samplesOf(x, y)` a pixel's samples on Daggerfall's own ground, else `woods` read for them.
 * @param {{ dfLocation: any, px: number, py: number, dry: any[], locOrigin: number[], tilemap: Uint8Array, paths: ?Uint8Array,
 *   samples: any, ground?: any, gates?: ?ReadonlyArray<{ x: number, y: number }>, rects?: number[][], woods?: any,
 *   samplesOf?: (x: number, y: number) => ArrayLike<number> }} o
 */
export function hamletWantOf({ dfLocation, px, py, dry, locOrigin, tilemap, paths, samples, ground = null, gates = null, rects = [], woods = null, samplesOf = null }) {
  const ed = dfLocation?.exterior?.exteriorData,
    mapId = (dfLocation?.mapTableData?.mapId ?? 0) >>> 0;
  if (!ed) return null;
  if (!dry?.length) {
    dropWant(mapId);
    return null;
  }
  const block = NAV_CELL * NAV_CELLS_PER_BLOCK,
    [originX, originY, originZ] = locOrigin,
    town = [0, 0, ed.width * block, ed.height * block],
    inPixel = [originX, originZ, originX + town[2], originZ + town[3]];
  const sea = hamletSide({ px, py, town: inPixel, samplesOf: samplesOf ?? ((x, y) => samplesOn(woods, x, y)) });
  if (!sea) {
    dropWant(mapId);
    return null;
  }
  const { side } = sea,
    anchor = seawardAnchor({ side, town: inPixel, gates, streets: gates?.length ? null : townStreetTiles({ tilemap, locOrigin, town }) }),
    seam = hamletSeam(side, anchor);
  const lane = townLaneFrom({ tilemap, paths, samples, ground, locOrigin, town, seam, rects });
  const sites = dry.map((site) => ({ ...site }));
  const want = {
    mapId,
    px,
    py,
    side,
    at: [px + side[0], py + side[1]],
    origin: [originX, originY, originZ],
    seam: [seam[0] - originX, seam[1] - originZ],
    sites,
    lanes: lane?.lanes ?? [],
    town: { mapTableData: { mapId }, exterior: { exteriorData: { width: ed.width, height: ed.height } }, name: dfLocation.name },
    sig: JSON.stringify([mapId, side, seam, sites.map((site) => [site.key, site.kind, site.x, site.z, site.turn])]),
  };
  _wants.delete(mapId);
  _wants.set(mapId, want);
  keepFew(_wants);
  return want;
}

/** A town's want let go: the pixel it named built again where it stood the hamlet (hamletPublished). */
function dropWant(/** @type {number} */ mapId) {
  const want = _wants.get(mapId);
  if (!want) return;
  _wants.delete(mapId);
  _plans.delete(mapId);
  _dropped.set(mapId, { at: want.at, sig: want.sig });
  keepFew(_dropped);
}

/** The wants whose hamlet stands on pixel (px, py). */
export const hamletWantsOn = (/** @type {number} */ px, /** @type {number} */ py) => [..._wants.values()].filter((want) => want.at[0] === px && want.at[1] === py);
/** A town's want and its plan, by its map id (null for none). */
export const hamletWant = (/** @type {number} */ mapId) => _wants.get(mapId >>> 0) ?? null;
export const hamletPlan = (/** @type {number} */ mapId) => _plans.get(mapId >>> 0) ?? null;

/**
 * THE HAMLET'S HALF, at the build of pixel (px, py): each want whose hamlet stands here, its places looked for on this
 * pixel's ground (its `samples`, `tilemap`, `paths`, `roadLine`, `seaY`; `rects` its camps', its grown town's and its own
 * location's, tiles) by standPortsOnShore in the town's frame carried here (hamletOrigin), its lanes to the seam. Each
 * plan filed. Answers `{ clear(x, z), lanes, sigs }` - a pixel-local point the hamlets keep clear of trees, the stretches
 * stamped, and the wants read - or null where no want names this pixel.
 * @param {{ px: number, py: number, samples: any, tilemap: Uint8Array, paths: ?Uint8Array, roadLine: ?Uint32Array, seaY: number, rects?: number[][] }} o
 */
export function standHamletsOn({ px, py, samples, tilemap, paths, roadLine, seaY, rects = [] }) {
  const wants = hamletWantsOn(px, py);
  if (!wants.length) return null;
  const clears = [];
  let lanes = 0;
  for (const want of wants) {
    const out = standPortsOnShore({ sites: want.sites, ground: null, dfLocation: want.town, locOrigin: hamletOrigin(want.origin, want.side), samples, tilemap, paths, roadLine, seaY, rects, keep: null, pinned: false, toward: want.seam });
    const placed = out.dry ? [] : out.sites.filter((site) => site.shore);
    if (!placed.length) registerPortKeep(want.mapId, [], 'hamlet');
    _plans.delete(want.mapId);
    _plans.set(want.mapId, { sig: want.sig, sites: placed, harbour: out.dry ? null : out.harbour, ends: out.ends ?? [] });
    keepFew(_plans);
    if (out.clear) clears.push(out.clear);
    lanes += out.lanes;
  }
  return { clear: clears.length ? (/** @type {number} */ x, /** @type {number} */ z) => clears.some((clear) => clear(x, z)) : null, lanes, sigs: wants.map((want) => want.sig) };
}

/** Whether a site is a port place (its shipyard or its lighthouse). */
const isPortKind = (/** @type {any} */ site) => site.kind === 'shipyard' || site.kind === 'lighthouse';

/**
 * THE PLAN JOINED TO ITS TOWN: a town pixel's entry (`hamletTown` its map id) takes its hamlet's places among its port's
 * (`portSites`, its quarter's `harbourSites`) and the town's half of the road stamped into its ground's lines - once a
 * plan, where the plan was made for the want it filed. `write(entry)` uploads its lines again.
 * @param {any} entry @param {(entry: any) => void} [write]
 */
export function joinHamlet(entry, write = () => {}) {
  const mapId = entry?.hamletTown;
  if (mapId == null) return false;
  const want = _wants.get(mapId),
    plan = _plans.get(mapId);
  if (!want || !plan || plan.sig !== want.sig || entry._hamletPlan === plan) return false;
  entry._hamletPlan = plan;
  entry.portSites = [...(entry.portSites ?? []).filter((site) => !isPortKind(site)), ...plan.sites];
  entry.harbourSites = plan.harbour;
  if (plan.sites.length && want.lanes.length && entry.roadLine && entry._hamletLanes !== want.sig) {
    stampWays(entry.roadLine, { lanes: want.lanes });
    entry._hamletLanes = want.sig;
    write(entry);
  }
  return true;
}

/**
 * AFTER A PIXEL'S PUBLISH: a town's entry takes its plan where one stands (joinHamlet), and its hamlet's pixel, built
 * without this want, is built again; a hamlet's pixel built before a want that names it now is built again, and its
 * plans join their towns. `built` the standing pixels by `x,y`, `stale(key)` asks a pixel's build again, `write(entry)`
 * uploads an entry's ground's lines.
 * @param {{ entry: any, built: Map<string, any>, stale: (key: string) => void, write?: (entry: any) => void }} o
 */
export function hamletPublished({ entry, built, stale, write = () => {} }) {
  if (!entry) return;
  joinHamlet(entry, write);
  const want = entry.hamletTown != null ? _wants.get(entry.hamletTown) : null;
  if (want) {
    const at = built.get(`${want.at[0]},${want.at[1]}`);
    if (at && !(at.hamletSigs ?? []).includes(want.sig)) stale(`${want.at[0]},${want.at[1]}`);
  }
  const gone = entry.hamletTown != null ? _dropped.get(entry.hamletTown) : null;
  if (gone) {
    _dropped.delete(entry.hamletTown);
    if ((built.get(`${gone.at[0]},${gone.at[1]}`)?.hamletSigs ?? []).includes(gone.sig)) stale(`${gone.at[0]},${gone.at[1]}`);
  }
  const read = entry.hamletSigs ?? [];
  for (const one of hamletWantsOn(entry.px, entry.py)) {
    if (!read.includes(one.sig)) {
      stale(`${entry.px},${entry.py}`);
      continue;
    }
    const town = built.get(`${one.px},${one.py}`);
    if (town) joinHamlet(town, write);
  }
}

/** A pixel's ground's lines uploaded again with its tiles (the renderer's own write, as a lane's stamp at the build). */
export const writeLines = (/** @type {any} */ renderer) => (/** @type {any} */ entry) => renderer?.writeTilemapTexture?.(entry.tilemapTex, entry.tilemapBytes, TERRAIN_TILE_DIM);
