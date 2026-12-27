// @ts-check
// A countryside home past the Bay claimed on an older land. The countryside's place ids are made from their pixel, so
// one claimed on an older land names other ground now. The account service gives each such home back whole
// (server-account/src/landRefunds.js). This is its law, which the service and the client share. Pure.
import { LAND_LAW, landOfStamp } from '../world/tamriel/landLaw.js';
import { homeSceneName } from './homeScene.js';

/** The countryside's first lane in a place id's high 12 bits, and how many it takes (world/tamrielCountry.js). */
export const COUNTRY_LANE_FIRST = 0x300;
export const COUNTRY_LANE_COUNT = 64;
/** The bit every countryside id sets in its low 20. */
const COUNTRY_BIT = 0x80000;

/**
 * Whether a place id is a countryside place's past the Bay. A lair's, a capital's and an Arena place's are not: they
 * keep their ids when the land changes.
 * @param {unknown} mapId
 */
export function countryHomeId(mapId) {
  if (!Number.isSafeInteger(mapId)) return false;
  const id = /** @type {number} */ (mapId) >>> 0;
  const lane = (id >>> 20) & 0xfff;
  return lane >= COUNTRY_LANE_FIRST && lane < COUNTRY_LANE_FIRST + COUNTRY_LANE_COUNT && (id & COUNTRY_BIT) !== 0;
}

/**
 * Whether a home's row names ground the land has moved: a countryside home whose stamp is older than today's land.
 * @param {unknown} mapId @param {unknown} land the row's `land`
 */
export const landMovedUnder = (mapId, land) => countryHomeId(mapId) && landOfStamp(land) < LAND_LAW;

/**
 * Whether a claim may be written: anywhere but the countryside, any claim; in it, only a claim that says it was made
 * on today's land. A page from before the lore land names a countryside place by its old pixel.
 * @param {unknown} mapId @param {unknown} land the claim's `land`
 */
export const claimLandOk = (mapId, land) => !countryHomeId(mapId) || land === LAND_LAW;

/** SQL over `homes` aliased `h`: the rows a refund is owed (landMovedUnder). */
export const LAND_MOVED_SQL = `(((h.map_id >> 20) & 4095) BETWEEN ${COUNTRY_LANE_FIRST} AND ${COUNTRY_LANE_FIRST + COUNTRY_LANE_COUNT - 1}
  AND (h.map_id & ${COUNTRY_BIT}) != 0 AND h.land < ${LAND_LAW})`;

const isRecord = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const listOf = (/** @type {unknown} */ v) => (Array.isArray(v) ? v : []);
/** A shelf holds a shop's stock, never the owner's things (systems/arena/arenaMove.js emptyArenaScene). */
const isShelf = (/** @type {any} */ c) => String(c?.key ?? '').startsWith('shelf');

/**
 * One home's things taken out of a save, in place. The home's own scene goes (homeSceneName, and its visits in other
 * layouts), and its name leaves the permanent scenes. Answers the items it held: the owner's own things standing in
 * it, what its storage pieces and chests held, and what lay on its floor. A torch left burning there is let go. Null
 * when the save keeps nothing of the home, and is left as it was.
 * @param {any} save @param {number} mapId @param {number} buildingKey
 * @returns {any[] | null}
 */
export function takeHomeScenes(save, mapId, buildingKey) {
  const cache = save?.sceneCache;
  if (!isRecord(cache)) return null;
  const name = homeSceneName(mapId, buildingKey);
  const ours = (/** @type {unknown} */ n) => n === name || (typeof n === 'string' && n.startsWith(`${name}|`));
  const scenes = listOf(cache.scenes);
  const kept = listOf(cache.permanentScenes);
  if (!scenes.some((scene) => ours(scene?.sceneName)) && !kept.some(ours)) return null;
  const items = [];
  for (const scene of scenes) {
    if (!ours(scene?.sceneName)) continue;
    for (const own of Object.values(isRecord(scene.decorOwn) ? scene.decorOwn : {})) items.push(own);
    for (const chest of listOf(scene.lootContainers)) if (!isShelf(chest)) items.push(...listOf(chest?.items));
    for (const held of Object.values(isRecord(scene.decorItems) ? scene.decorItems : {})) items.push(...listOf(held));
    for (const pile of listOf(scene.droppedPiles)) items.push(...listOf(pile?.items));
  }
  cache.scenes = scenes.filter((scene) => !ours(scene?.sceneName));
  if (Array.isArray(cache.permanentScenes)) cache.permanentScenes = cache.permanentScenes.filter((n) => !ours(n));
  return items.filter(isRecord);
}

/**
 * A mailbox piece's batch for one home: its letter, its gold, or the nth thing it held (src/net/postLaw.js
 * POST_BATCH_RE: one a batch an account). The home's purchase time keeps a later home in the same building apart.
 * @param {{ map_id: number, building_key: number, bought_at: number }} home @param {string|number} part
 */
export const landRefundBatch = (home, part) =>
  `land-${home.map_id >>> 0}-${home.building_key}-${Math.max(0, Math.trunc(home.bought_at) || 0).toString(36)}-${part}`;
