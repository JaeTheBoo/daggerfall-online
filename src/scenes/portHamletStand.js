// @ts-check
// A HARBOUR HAMLET AT THE PIXELS' BUILDS (world/portHamlet.js holds its map laws). A port town whose own pixel's shore
// takes no shipyard (scenes/portShoreStand.js answers it `dry`) stands no yard there. Its pixel's build files a want
// (`hamletWantOf`): each neighbour sharing an edge that the shore's reach of its blocks crosses into, where its road
// crosses that seam, and the town's half of that road. Each such neighbour's build looks for the port's dry places on
// its own ground, in the town's location frame carried across the seam (`standHamletsOn`): the same shore search,
// platforms and harbour quarter as a town's own shore, its lanes run to the seam. Each plan is filed. Once every
// neighbour has filed its plan, the one whose yard stands nearest the town's blocks stands (world/portHamlet.js
// hamletWinner): only its pixel draws the hamlet's lanes and keeps its trees off, and its places, its road's half and
// the harbour's keep of them join the town's pixel (`joinHamlet`).
//
// Each plan reads one pixel's own ground and the town's layout alone, so every client stands the same hamlet whichever
// pixel builds first: a pixel built before what it should have read is built again (`hamletPublished`'s `stale`). Not a
// DFU member: Daggerfall has no ports of its own.
import { standPortsOnShore, townLaneFrom, townStreetTiles } from './portShoreStand.js';
import { hamletSides, seawardAnchor, hamletSeam, hamletOrigin, hamletWinner } from '../world/portHamlet.js';
import { rectGap } from '../world/portShore.js';
import { stampWays } from '../world/road/roadLine.js';
import { NAV_CELL, NAV_CELLS_PER_BLOCK } from '../world/city/cityNavigation.js';
import { TERRAIN_TILE_DIM } from '../world/terrain/terrainSurface.js';
import { registerPortKeep } from '../systems/naval/harbourKeep.js';

/** The towns kept: the wants and plans of the latest few. */
export const HAMLETS_KEPT = 64;
/** Each want, by its town's map id. @type {Map<number, any>} */
const _wants = new Map();
/** Each neighbour's plan, by `mapId|side`: `{ sig, sites, harbour, ends, keep, far }` - the want's sig it was made for,
 *  the places its shore took, its quarter, its lanes' ends, its keep's rects and its yard's distance from the town's
 *  blocks (Infinity where it took none). @type {Map<string, any>} */
const _plans = new Map();
/** A want let go (its town's own shore took its yard again), by its town's map id: each neighbour and what it read. */
const _dropped = new Map();
const keepFew = (/** @type {Map<any, any>} */ map) => {
  while (map.size > HAMLETS_KEPT) map.delete(map.keys().next().value);
};
/** What a neighbour's build read of a want: its town, its side and the want's sig. */
const readKey = (/** @type {any} */ want, /** @type {number} */ k) => `${want.mapId}|${k}|${want.sig}`;
const pixelKey = (/** @type {number[]} */ at) => `${at[0]},${at[1]}`;

/**
 * THE TOWN'S HALF: a port town whose shore gave its yard none (`dry`, standPortsOnShore's - the places as its ground
 * placed them) files a want on its neighbours, each with the seam its road crosses and the town's half of that road.
 * Answers the want, or null (no neighbour lies within the shore's reach of its blocks: the dry places stand nowhere).
 * `locOrigin` its location's origin in its pixel, `gates` its walled gates (townGates.js townGateRoads' `gates`),
 * `ground` what is left of its ground, `rects` a camp's or a grown town's (tiles).
 * @param {{ dfLocation: any, px: number, py: number, dry: ?any[], locOrigin: number[], tilemap: Uint8Array, paths: ?Uint8Array,
 *   samples: any, ground?: any, gates?: ?ReadonlyArray<{ x: number, y: number }>, rects?: number[][] }} o
 */
export function hamletWantOf({ dfLocation, px, py, dry, locOrigin, tilemap, paths, samples, ground = null, gates = null, rects = [] }) {
  const ed = dfLocation?.exterior?.exteriorData,
    mapId = (dfLocation?.mapTableData?.mapId ?? 0) >>> 0;
  if (!ed) return null;
  const block = NAV_CELL * NAV_CELLS_PER_BLOCK,
    [originX, originY, originZ] = locOrigin,
    town = [0, 0, ed.width * block, ed.height * block],
    inPixel = [originX, originZ, originX + town[2], originZ + town[3]];
  const sides = dry?.length ? hamletSides(inPixel) : [];
  if (!sides.length) {
    dropWant(mapId);
    return null;
  }
  const streets = gates?.length ? null : townStreetTiles({ tilemap, locOrigin, town });
  const each = sides.map((side) => {
    const seam = hamletSeam(side, seawardAnchor({ side, town: inPixel, gates, streets }));
    const lane = townLaneFrom({ tilemap, paths, samples, ground, locOrigin, town, seam, rects });
    return { side, at: [px + side[0], py + side[1]], seam: [seam[0] - originX, seam[1] - originZ], lanes: lane?.lanes ?? [] };
  });
  const sites = /** @type {any[]} */ (dry).map((site) => ({ ...site }));
  const want = {
    mapId,
    px,
    py,
    origin: [originX, originY, originZ],
    sites,
    sides: each,
    town: { mapTableData: { mapId }, exterior: { exteriorData: { width: ed.width, height: ed.height } }, name: dfLocation.name },
    sig: JSON.stringify([mapId, each.map((one) => [one.side, one.seam]), sites.map((site) => [site.key, site.kind, site.x, site.z, site.turn])]),
  };
  if (_wants.get(mapId)?.sig !== want.sig) dropWant(mapId);
  _wants.delete(mapId);
  _wants.set(mapId, want);
  keepFew(_wants);
  return want;
}

/** A town's want let go: the neighbours that read it are built again where they drew its hamlet (hamletPublished). */
function dropWant(/** @type {number} */ mapId) {
  const want = _wants.get(mapId);
  if (!want) return;
  _wants.delete(mapId);
  want.sides.forEach((/** @type {any} */ _, /** @type {number} */ k) => _plans.delete(`${mapId}|${k}`));
  _dropped.set(mapId, want.sides.map((/** @type {any} */ side, /** @type {number} */ k) => ({ at: side.at, key: readKey(want, k) })));
  keepFew(_dropped);
}

/** A town's want by its map id, or null. */
export const hamletWant = (/** @type {number} */ mapId) => _wants.get(mapId >>> 0) ?? null;
/** Each want with a neighbour on pixel (px, py): `[want, side]` - its side's place in `want.sides`. */
export function hamletWantsOn(/** @type {number} */ px, /** @type {number} */ py) {
  /** @type {Array<[any, number]>} */
  const out = [];
  for (const want of _wants.values())
    want.sides.forEach((/** @type {any} */ side, /** @type {number} */ k) => {
      if (side.at[0] === px && side.at[1] === py) out.push([want, k]);
    });
  return out;
}
/** Each neighbour's plan for a want, as filed for its sig (null where none is yet). @param {any} want */
export const hamletPlansOf = (want) =>
  want.sides.map((/** @type {any} */ _, /** @type {number} */ k) => {
    const plan = _plans.get(`${want.mapId}|${k}`);
    return plan?.sig === want.sig ? plan : null;
  });
/** A town's hamlet as it stands: its want, the winning side (-1 none, null not yet known) and that side's plan. */
export function hamletOf(/** @type {number} */ mapId) {
  const want = _wants.get(mapId >>> 0);
  if (!want) return null;
  const plans = hamletPlansOf(want),
    winner = hamletWinner(plans);
  return { want, winner, plan: winner != null && winner >= 0 ? plans[winner] : null };
}

/**
 * THE HAMLET'S HALF, at the build of pixel (px, py): each want with a neighbour here, its places looked for on this
 * pixel's ground (`samples`, `tilemap`, `paths`, `roadLine`, `seaY`; `rects` its camps', its grown town's and its own
 * location's, tiles) by standPortsOnShore in the town's frame carried here, its lanes to the seam - each plan filed, and
 * drawn into the ground's lines only where it is the one that stands. Answers `{ clear(x, z), lanes, read, drawn }` - a
 * pixel-local point a standing hamlet keeps clear of trees, its stretches stamped, and each want read and drawn here - or
 * null where no want names this pixel.
 * @param {{ px: number, py: number, samples: any, tilemap: Uint8Array, paths: ?Uint8Array, roadLine: ?Uint32Array, seaY: number, rects?: number[][] }} o
 */
export function standHamletsOn({ px, py, samples, tilemap, paths, roadLine, seaY, rects = [] }) {
  const named = hamletWantsOn(px, py);
  if (!named.length) return null;
  const clears = [],
    read = [],
    drawn = [];
  let lanes = 0;
  for (const [want, k] of named) {
    const side = want.sides[k],
      before = roadLine ? roadLine.slice() : null;
    const out = standPortsOnShore({ sites: want.sites, ground: null, dfLocation: want.town, locOrigin: hamletOrigin(want.origin, side.side), samples, tilemap, paths, roadLine, seaY, rects, keep: null, pinned: false, toward: side.seam, file: false });
    const sites = out.sites.filter((/** @type {any} */ site) => site.shore),
      yard = sites.find((/** @type {any} */ site) => site.kind === 'shipyard'),
      ed = want.town.exterior.exteriorData,
      block = NAV_CELL * NAV_CELLS_PER_BLOCK;
    _plans.delete(`${want.mapId}|${k}`);
    _plans.set(`${want.mapId}|${k}`, { sig: want.sig, sites, harbour: out.harbour ?? null, ends: out.ends ?? [], keep: out.keep ?? [], far: yard ? rectGap(yard.shore.rect, [0, 0, ed.width * block, ed.height * block]) : Infinity });
    keepFew(_plans);
    read.push(readKey(want, k));
    if (hamletWinner(hamletPlansOf(want)) === k) {
      if (out.clear) clears.push(out.clear);
      lanes += out.lanes;
      drawn.push(readKey(want, k));
    } else if (before) roadLine?.set(before); // a hamlet that does not stand here draws nothing in its lines
  }
  return { clear: clears.length ? (/** @type {number} */ x, /** @type {number} */ z) => clears.some((clear) => clear(x, z)) : null, lanes, read, drawn };
}

/**
 * THE HAMLET JOINED TO ITS TOWN: a town pixel's entry (`hamletTown` its map id) takes its standing hamlet's places
 * among its port's (`portSites`, the quarter's `harbourSites`), the harbour's keep of them, and the town's half of the
 * road stamped into its ground's lines - once a plan. A town whose lines were stamped for another neighbour's hamlet is
 * built again (`stale`). `write(entry)` uploads its lines again. Answers whether it joined.
 * @param {any} entry @param {(entry: any) => void} [write] @param {(key: string) => void} [stale]
 */
export function joinHamlet(entry, write = () => {}, stale = () => {}) {
  const mapId = entry?.hamletTown;
  const standing = mapId == null ? null : hamletOf(mapId);
  if (!standing || standing.winner == null) return false;
  const { want, winner, plan } = standing,
    token = plan ?? `${want.sig}|none`;
  if (entry._hamletPlan === token) return false;
  entry._hamletPlan = token;
  const dryKinds = new Set(want.sites.map((/** @type {any} */ site) => site.kind));
  entry.portSites = [...(entry.portSites ?? []).filter((/** @type {any} */ site) => !dryKinds.has(site.kind)), ...(plan?.sites ?? [])];
  entry.harbourSites = plan?.harbour ?? null;
  registerPortKeep(mapId, plan?.keep ?? [], 'hamlet');
  const lanes = plan?.sites.length ? want.sides[winner].lanes : [],
    stamp = `${want.sig}|${winner}`;
  if (entry._hamletLanes && entry._hamletLanes !== stamp) stale(`${entry.px},${entry.py}`);
  else if (lanes.length && entry.roadLine && !entry._hamletLanes) {
    stampWays(entry.roadLine, { lanes });
    entry._hamletLanes = stamp;
    write(entry);
  }
  return true;
}

/** Each neighbour of a want built as it should stand - one that has not read the want, or draws its hamlet where it does
 *  not stand (or not where it does), built again - and its town joined. */
function settle(/** @type {any} */ want, /** @type {Map<string, any>} */ built, /** @type {(key: string) => void} */ stale, /** @type {(entry: any) => void} */ write) {
  const winner = hamletWinner(hamletPlansOf(want));
  want.sides.forEach((/** @type {any} */ side, /** @type {number} */ k) => {
    const at = built.get(pixelKey(side.at)),
      key = readKey(want, k);
    if (!at) return;
    if (!(at.hamletRead ?? []).includes(key)) stale(pixelKey(side.at));
    else if (winner != null && (winner === k) !== (at.hamletDrawn ?? []).includes(key)) stale(pixelKey(side.at));
  });
  const town = built.get(`${want.px},${want.py}`);
  if (town) joinHamlet(town, write, stale);
}

/**
 * AFTER A PIXEL'S PUBLISH: a town's entry and every want with a neighbour on the pixel settled (each neighbour built as
 * it should stand, the town joined), and a want let go undrawn where it was drawn. `built` the standing pixels by `x,y`,
 * `stale(key)` asks a pixel's build again, `write(entry)` uploads an entry's ground's lines.
 * @param {{ entry: any, built: Map<string, any>, stale: (key: string) => void, write?: (entry: any) => void }} o
 */
export function hamletPublished({ entry, built, stale, write = () => {} }) {
  if (!entry) return;
  const own = entry.hamletTown != null ? _wants.get(entry.hamletTown) : null;
  if (own) settle(own, built, stale, write);
  for (const [want] of hamletWantsOn(entry.px, entry.py)) if (want !== own) settle(want, built, stale, write);
  const gone = entry.hamletTown != null ? _dropped.get(entry.hamletTown) : null;
  if (!gone) return;
  _dropped.delete(entry.hamletTown);
  registerPortKeep(entry.hamletTown, [], 'hamlet');
  for (const { at, key } of gone) if ((built.get(pixelKey(at))?.hamletDrawn ?? []).includes(key)) stale(pixelKey(at));
}

/** A pixel's ground's lines uploaded again with its tiles (the renderer's own write, as a lane's stamp at the build). */
export const writeLines = (/** @type {any} */ renderer) => (/** @type {any} */ entry) => renderer?.writeTilemapTexture?.(entry.tilemapTex, entry.tilemapBytes, TERRAIN_TILE_DIM);
