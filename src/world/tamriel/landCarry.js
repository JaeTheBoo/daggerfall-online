// @ts-check
// Carrying a save onto today's land past the Bay. The Bay's own map never changes, but the land past it did:
// Daggerfall's traced map became the lore land, so a pixel past the Bay names other ground now. A save made on an
// older land is moved once, when it loads, before the character reads it. The records that hold a pixel past the Bay
// let it go. A player who stood past the Bay wakes in a town: the place the save names, where it still stands, else
// the town nearest the spot the save stood on, carried onto the lore land. Pure.
import { BAY_W, BAY_H, inBay } from './tamrielFrame.js';
import { inEther } from '../ethericSea.js';
import { isArenaPlaceId } from '../arenaLane.js';
import { isCapitalPlaceId } from '../capitalLane.js';
import { DRAGON_WHERE } from '../../systems/dragon/dragonKeep.js';
import { HCC_VENDOR, WAGON_MODE, HORSE_MODE } from '../../systems/horse/horseCartLaw.js';
import { HULL_NAMES } from '../../systems/comeSailAway/comeSailAwayHulls.js';
import { FLEET_SAVE_VENDOR, FLEET_MAX, newFleetSaveData } from '../../systems/fleet.js';
import { LAND_LAW, landOfStamp } from './landLaw.js';
import { pixelMadeId } from '../../net/landWitnessLaw.js';

/** Come Sail Away's record in a save's mod data: its placed boats and the holds kept under their numbers. */
export const CSA_RECORD = 'come-sail-away';

/** Each city both maps hold: its Bay pixel on Daggerfall's traced map (x, y), then on the lore land (x, y). */
export const PICTURE_CITIES = Object.freeze([
  [372, -418, 576, -340], [713, -449, 884, -273], [1023, -449, 969, -281], [899, -263, 488, -146],
  [1023, 16, 842, -16], [186, 667, 320, 695], [1333, 450, 1272, 251], [1147, 202, 1052, 140],
  [837, 543, 848, 535], [651, 868, 726, 603], [434, 822, 496, 629], [806, 915, 824, 787],
  [1519, -480, 1278, -360], [2294, -480, 1790, -162], [1891, -201, 1614, 25], [2356, 78, 1889, 255],
  [2170, -542, 1661, -283], [1333, -139, 1198, -92], [1829, 140, 1326, 251], [1829, -542, 1497, -283],
  [1612, -325, 1386, -228], [3286, 543, 2540, 667], [2759, -418, 1947, -163], [3999, 47, 2826, 345],
  [3255, 78, 2268, 397], [3751, 667, 2699, 983], [3317, -124, 2320, 411], [2062, 651, 1482, 926],
  [1550, 853, 874, 1077], [1705, 791, 1076, 962], [1829, 698, 1309, 917], [1860, 481, 1297, 608],
  [2046, 326, 1529, 388], [2511, 512, 1915, 549], [2418, 946, 1620, 1093], [2511, 1225, 1657, 1412],
  [3348, 1101, 2204, 1365], [3007, 884, 2279, 1031], [2728, 1194, 1907, 1454], [3193, 1442, 2167, 1702],
  [3348, 1566, 2278, 1798], [3007, 1752, 1910, 1839], [3720, 1039, 2444, 1608], [3751, 791, 2547, 1059],
  [1829, 1721, 1365, 1555], [2170, 1721, 1528, 1746], [1860, 1194, 1482, 1069], [1798, 1442, 1335, 1154],
  [2263, 1194, 1567, 1208], [2046, 1287, 1474, 1197], [1984, 1473, 1489, 1462], [1240, 1442, 952, 1243],
  [1457, 1597, 1153, 1512], [1581, 1225, 1069, 1300], [1333, 1845, 1367, 1727], [806, 1597, 820, 1541],
  [1147, 1845, 1187, 1764], [1519, 1163, 1288, 1068], [0, 1504, 57, 1601], [279, 1256, 287, 1336],
  [217, 1628, 447, 1771], [-31, 1194, 26, 1288], [124, 1101, 406, 1603], [186, 1690, 260, 1788],
  [465, 977, 335, 1133], [496, 1101, 505, 1529],
].map((row) => Object.freeze(row)));

/** Points on the Bay's edge, which both lands share, so a spot beside the Bay barely moves. */
const BAY_EDGE = (() => {
  const out = [];
  for (let x = 0; x <= BAY_W; x += 50) out.push([x, 0], [x, BAY_H]);   // BAY-OWN: the Bay's own edge
  for (let y = 50; y < BAY_H; y += 50) out.push([0, y], [BAY_W, y]);   // BAY-OWN: the Bay's own edge
  return out;
})();

/** Native world units across a map pixel. */
const NATIVE_PIXEL = 32768;

/** Whether a pixel lies past the Bay on Tamriel's map: neither the Bay's own nor an isle's past the Veil. */
export const pastBay = (/** @type {number} */ x, /** @type {number} */ y) => !inBay(x, y) && !inEther(x, y);

/**
 * A pixel of Daggerfall's traced map on the lore land. The Bay's own pixels stand still. A pixel past the Bay moves as
 * the cities near it moved between the two maps (each city weighted by one over its distance cubed), and the
 * Bay's edge holds still. @param {number} x @param {number} y @returns {{ x: number, y: number }}
 */
export function carriedPixel(x, y) {
  if (inBay(x, y)) return { x, y };
  let dx = 0, dy = 0, sum = 0;
  for (const [ox, oy, nx, ny] of PICTURE_CITIES) {
    const w = 1 / Math.max(1, Math.hypot(x - ox, y - oy) ** 3);
    dx += w * (nx - ox);
    dy += w * (ny - oy);
    sum += w;
  }
  for (const [bx, by] of BAY_EDGE) sum += 1 / Math.max(1, Math.hypot(x - bx, y - by) ** 3);
  return { x: Math.round(x + dx / sum), y: Math.round(y + dy / sum) };
}

/** Whether a map id names a place that keeps its id when the land changes: an Arena or lore place, or a capital's.
 *  The countryside's, the lairs' and the spawned dungeons' ids are made from their pixel. @param {unknown} id */
export const placeIdKept = (id) => Number.isSafeInteger(id) && (isArenaPlaceId(id) || isCapitalPlaceId(id));

/** Whether a quest's site stood on ground a new land moves: a countryside place or a lair, whose id is its pixel's.
 *  @param {any} site a Place's site details */
export const siteOnMovedGround = (site) => pixelMadeId(site?.mapId);

/** The id a save keeps for the place on the player's pixel, where it keeps its id: none for any other.
 *  @param {any} loc a location of the world's index @returns {number | undefined} */
export function placeOfSave(loc) {
  const id = loc?.mapTableData?.mapId;
  return placeIdKept(id) ? id >>> 0 : undefined;
}

const pixelOk = (/** @type {any} */ p) => !!p && Number.isInteger(p.x) && Number.isInteger(p.y);
const nativePixel = (/** @type {number} */ nx, /** @type {number} */ nz) => ({
  x: Math.floor(nx / NATIVE_PIXEL),
  y: BAY_H - 1 - Math.floor(nz / NATIVE_PIXEL),
});

/** Where a save stands: its pixel and the id of the place it names, or null for a save with no place on the map.
 *  @param {any} snap @returns {{ x: number, y: number, mapId: unknown } | null} */
export function saveStanding(snap) {
  const key = String(snap?.locationKey ?? '');
  if (key === 'world' && pixelOk(snap.world?.pixel))
    return { x: snap.world.pixel.x, y: snap.world.pixel.y, mapId: snap.interior?.mapId ?? snap.world.place };
  if (key.startsWith('dungeon:') && pixelOk(snap.dungeon?.pixel))
    return { x: snap.dungeon.pixel.x, y: snap.dungeon.pixel.y, mapId: snap.dungeon.mapId ?? Number(key.slice(8)) };
  return null;
}

/** The records of a save that hold a pixel past the Bay, let go: the Recall mark and the ship's boarding spot cleared,
 *  a waiting dragon away until called, a wagon or horse left past the Bay at the stable, a boat there laid up, and the
 *  towns past the Bay that the scene cache kept forgotten. The Portal Book's spots are not let go: each follows its
 *  town when the book opens (portalBook.js portalBookOnLand).
 *  @param {any} snap */
function letGoPastBay(snap) {
  const past = (/** @type {any} */ p) => pixelOk(p) && pastBay(p.x, p.y);
  if (past(snap.anchorPosition?.pixel)) snap.anchorPosition = null;
  if (past(snap.boardShipPosition?.mapPixel)) snap.boardShipPosition = null;
  const keep = snap.dragonKeep;
  if (keep?.where === DRAGON_WHERE.Waiting && past(nativePixel(keep.nx, keep.nz))) snap.dragonKeep = { ...keep, where: DRAGON_WHERE.Away };
  const scenes = snap.sceneCache?.scenes;
  if (Array.isArray(scenes)) {
    const kept = new Set(snap.sceneCache.permanentScenes ?? []);
    snap.sceneCache.scenes = scenes.filter((s) => {
      const m = /^DaggerfallWorld \[mapX=(-?\d+), mapY=(-?\d+)\]$/.exec(s?.sceneName ?? '');
      return !m || kept.has(s.sceneName) || !pastBay(Number(m[1]), Number(m[2]));
    });
  }
  const cart = snap.modData?.[HCC_VENDOR];
  if (cart && typeof cart === 'object') snap.modData[HCC_VENDOR] = wagonStabled(cart, past);
  if (snap.modData && typeof snap.modData === 'object') boatsLaidUp(snap.modData, past);
}

const shipNumberOk = (/** @type {unknown} */ uid) => Number.isSafeInteger(uid) && /** @type {number} */ (uid) > 0;
const hullOk = (/** @type {unknown} */ hull) => Number.isInteger(hull) && /** @type {number} */ (hull) >= 0 && /** @type {number} */ (hull) < HULL_NAMES.length;

/**
 * Each boat of the player's that stands past the Bay, laid up as the Fleet page's "send away" lays one up: her hold
 * kept under her number, her title in the Fleet's book, no port named, and she is gone from the water. Summon stands
 * her at a port. A booked passage's ship, a boat with no number, and one the Fleet's restore would not keep (a hull it
 * does not know, or no room left in the ledger) stay where they are. The helm's index follows the boats that stay.
 * @param {any} modData @param {(p: any) => boolean} past
 */
function boatsLaidUp(modData, past) {
  const csa = modData[CSA_RECORD];
  if (!csa || typeof csa !== 'object' || !Array.isArray(csa.placedBoats)) return;
  const held = modData[FLEET_SAVE_VENDOR];
  const fleet = held && typeof held === 'object' ? held : newFleetSaveData();
  if (!Array.isArray(fleet.ships)) fleet.ships = [];
  const helm = Number.isInteger(csa.currentBoat) ? csa.placedBoats[csa.currentBoat] : undefined;
  const kept = [];
  for (const boat of csa.placedBoats) {
    const at = boat?.MapPixel;
    const away = !!at && past({ x: at.X, y: at.Y }) && !boat.Charter && shipNumberOk(boat.UID) && titled(fleet.ships, boat);
    if (!away) {
      kept.push(boat);
      continue;
    }
    if (Array.isArray(boat.Items) && boat.Items.length > 0) {
      const holds = csa.packedCargoes && typeof csa.packedCargoes === 'object' ? csa.packedCargoes : (csa.packedCargoes = {});
      const key = String(boat.UID);
      holds[key] = [...(Array.isArray(holds[key]) ? holds[key] : []), ...boat.Items];
    }
  }
  if (kept.length === csa.placedBoats.length) return;
  csa.placedBoats = kept;
  if (helm !== undefined) csa.currentBoat = kept.indexOf(helm);
  modData[FLEET_SAVE_VENDOR] = fleet;
}

/** A boat's record in the Fleet's ledger, made where she has none, with her title in the book and no port named.
 *  Answers false, and changes nothing, where the Fleet's restore would drop her record. @param {any[]} ships @param {any} boat */
function titled(ships, boat) {
  const rec = ships.find((s) => s?.uid === boat.UID);
  const kept = rec ? hullOk(rec.hull) && ships.indexOf(rec) < FLEET_MAX : ships.length < FLEET_MAX;
  if (!hullOk(boat.Hull) || !kept) return false;
  if (rec) {
    if (rec.hull === boat.Hull && Number.isInteger(boat.Variant)) rec.variant = boat.Variant;
    Object.assign(rec, { title: true, port: null });
  } else {
    const variant = Number.isInteger(boat.Variant) ? boat.Variant : 0;
    const value = Number.isFinite(boat.Value) ? { value: boat.Value } : {};
    ships.push({ uid: boat.UID, hull: boat.Hull, variant, ...value, name: '', upgrades: {}, credit: null, port: null, title: true });
  }
  return true;
}

/** A wagon or horse record whose wagon or loose horse stands past the Bay, as if sent to the stable.
 *  @param {any} d @param {(p: any) => boolean} past */
function wagonStabled(d, past) {
  const out = { ...d };
  if (d.Mode === WAGON_MODE.Deployed && past(nativePixel(d.WorldX, d.WorldZ))) {
    Object.assign(out, { Mode: WAGON_MODE.WithPlayer, WorldX: 0, WorldZ: 0, HeadingX: 0, HeadingZ: 1, WagonStabled: true });
    if (d.HorseMode === HORSE_MODE.HitchedToWagon) Object.assign(out, { HorseMode: HORSE_MODE.WithPlayer, HorseStabled: true });
  }
  if (d.HorseMode === HORSE_MODE.LooseStationary && past(nativePixel(d.HorseWorldX, d.HorseWorldZ)))
    Object.assign(out, { HorseMode: HORSE_MODE.WithPlayer, HorseWorldX: 0, HorseWorldZ: 0, HorseStabled: true });
  return out;
}

/** Whether a save was made on an older land past the Bay than today's. A save with no stamp was made on Daggerfall's
 *  traced map. @param {any} snap */
export const madeOnOlderLand = (snap) => !!snap && typeof snap === 'object' && landOfStamp(snap.land) !== LAND_LAW;

/**
 * A save made on an older land, carried onto today's: stamped with LAND_LAW and its records past the Bay let go. It runs
 * on the save itself, before the character reads it, so the character never holds a record the land moved. Answers the
 * carry, `{ stood }`: where the save stood past the Bay, or null where it stood in the Bay or nowhere. Answers null for a
 * save of today's land, which is left as it is.
 * @param {any} snap
 * @returns {{ stood: { x: number, y: number, mapId: unknown } | null } | null}
 */
export function carryPastLand(snap) {
  if (!madeOnOlderLand(snap)) return null;
  snap.land = LAND_LAW;
  letGoPastBay(snap);
  const stood = saveStanding(snap);
  return { stood: stood && pastBay(stood.x, stood.y) ? stood : null };
}

/**
 * The town a carried save's player wakes in: the place the save names, where it keeps its id and still stands, else the
 * town nearest the spot the save stood on, carried onto the lore land. Answers null where the player stays put: no
 * carry, a save that stood in the Bay, or no town found.
 * @param {{ stood: { x: number, y: number, mapId: unknown } | null } | null} carry carryPastLand's answer
 * @param {{ placeAt: (id: number) => ({ x: number, y: number, name?: string } | null), townNear: (p: { x: number, y: number }) => ({ x: number, y: number, name?: string } | null) }} find
 * @returns {{ x: number, y: number, name: string } | null}
 */
export function carriedTown(carry, { placeAt, townNear }) {
  const stood = carry?.stood;
  if (!stood) return null;
  const own = placeIdKept(stood.mapId) ? placeAt(/** @type {number} */ (stood.mapId)) : null;
  const town = own ?? townNear(carriedPixel(stood.x, stood.y));
  return town && Number.isInteger(town.x) && Number.isInteger(town.y) ? { x: town.x, y: town.y, name: town.name ?? '' } : null;
}
