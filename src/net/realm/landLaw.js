// @ts-check
// The land as the game server's judge reads it off the game's files: the climates a region stands on, and the day's
// Motherlode sites on the world's mountains and deserts. The account service holds no map, so it asks the judge for
// both: a region's Court writs ask what its land holds, and a Motherlode rises on land the map has.
import { regionOk } from '../nodeLaw.js';
import { watchPixelOk } from '../watchReceipt.js';
import { MOTHERLODES_A_DAY, MOTHERLODE_CLIMATES, parseMotherlodeKey, motherlodeKey } from '../motherlodeLaw.js';

/** The judge's kind for a region's land: the climates it stands on. A request that carries no save. */
export const REGION_LAND_KIND = 'land';
/** The judge's kind for a UTC day's Motherlode sites. A request that carries no save. */
export const LODE_SITES_KIND = 'lodes';
/** The most climates a land answer may name: every climate the maps hold, with room to spare. */
const LAND_CLIMATES_MOST = 32;

/**
 * The judge's request for the climates region `region` stands on.
 * @param {number} region
 * @returns {{ k: string, region: number }}
 */
export const landRequest = (region) => ({ k: REGION_LAND_KIND, region });

/**
 * The judge's request for UTC day `day`'s Motherlode sites.
 * @param {number} day
 * @returns {{ k: string, day: number }}
 */
export const lodeSitesRequest = (day) => ({ k: LODE_SITES_KIND, day });

/** Whether `day` is a UTC day a Motherlode's key can name. @param {unknown} day */
const lodeDayOk = (day) =>
  Number.isSafeInteger(day) && parseMotherlodeKey(motherlodeKey(/** @type {number} */ (day), 0)) !== null;

/**
 * The region a land request names, or null when the request is not one or names no region of the world.
 * @param {any} request
 * @returns {number | null}
 */
export function landRegionOf(request) {
  if (!request || typeof request !== 'object' || request.k !== REGION_LAND_KIND) return null;
  return regionOk(request.region) ? request.region : null;
}

/**
 * The day a Motherlode sites request names, or null when the request is not one or its day is no key's.
 * @param {any} request
 * @returns {number | null}
 */
export function lodeDayOf(request) {
  if (!request || typeof request !== 'object' || request.k !== LODE_SITES_KIND) return null;
  return lodeDayOk(request.day) ? request.day : null;
}

/**
 * The judge's land answer read as the region's climates, each once in rising order, or null when it is not a
 * well-formed answer. A region the judge read and found no land in answers an empty list.
 * @param {unknown} answer
 * @returns {number[] | null}
 */
export function landAnswerOf(answer) {
  if (!answer || typeof answer !== 'object') return null;
  const { ok, climates } = /** @type {Record<string, unknown>} */ (answer);
  if (ok !== true || !Array.isArray(climates) || climates.length > LAND_CLIMATES_MOST) return null;
  if (!climates.every((climate) => Number.isSafeInteger(climate) && climate >= 0 && climate <= 0xff)) return null;
  return [...new Set(/** @type {number[]} */ (climates))].sort((a, b) => a - b);
}

/** A Motherlode site as the judge names it: its place in the day, its pixel and that pixel's ground.
 *  @typedef {{ k: number, x: number, y: number, climate: number, region: number }} LodeSite */

/**
 * Whether one site of a lodes answer stands: a place in the day, a pixel the Watch can vouch for, a mountain's or a
 * desert's climate and a region of the world.
 * @param {any} site
 */
const lodeSiteOk = (site) =>
  !!site &&
  typeof site === 'object' &&
  Number.isSafeInteger(site.k) &&
  site.k >= 0 &&
  site.k < MOTHERLODES_A_DAY &&
  watchPixelOk(site.x, site.y) &&
  MOTHERLODE_CLIMATES.includes(site.climate) &&
  regionOk(site.region);

/**
 * The judge's lodes answer read as the day's sites, or null when it is not a well-formed answer: each site whole, and
 * no place in the day named twice.
 * @param {unknown} answer
 * @returns {LodeSite[] | null}
 */
export function lodeSitesAnswerOf(answer) {
  if (!answer || typeof answer !== 'object') return null;
  const { ok, sites } = /** @type {Record<string, unknown>} */ (answer);
  if (ok !== true || !Array.isArray(sites) || sites.length > MOTHERLODES_A_DAY || !sites.every(lodeSiteOk)) return null;
  if (new Set(sites.map((site) => site.k)).size !== sites.length) return null;
  return sites.map(({ k, x, y, climate, region }) => ({ k, x, y, climate, region }));
}
