// @ts-check
// What the witnesses say of a place past the Bay, on the land they saw. A witnessed fact stands once three accounts agree,
// and a place past the Bay may stand elsewhere on a newer land: a countryside place's or a lair's id is made from its
// pixel, and every town's, seat's and hub's report names where it stood. So a report about a place past the Bay counts
// only where it names today's land, and the account service let go what was said on the older one (migration 0240).
// The service and the client share this law. Pure.
import { LAND_LAW } from '../world/tamriel/landLaw.js';
import { isProvinceRegion } from '../formats/mapsTables.js';
import { inBay } from '../world/tamriel/tamrielFrame.js';

/** The first lane a pixel-made id takes in its high 12 bits (world/tamrielCountry.js COUNTRY_LANE), and its last: the
 *  lairs' lane, after the countryside's 64. */
export const PIXEL_LANE_FIRST = 0x300;
export const PIXEL_LANE_LAST = 0x340;
/** The bit every pixel-made id sets in its low 20. */
const PIXEL_BIT = 0x80000;

/**
 * Is a map id made from a pixel - a countryside place's or a lair's? Such an id names other ground on another land.
 * @param {unknown} mapId
 */
export function pixelMadeId(mapId) {
  if (!Number.isSafeInteger(mapId)) return false;
  const id = /** @type {number} */ (mapId) >>> 0;
  const lane = (id >>> 20) & 0xfff;
  return lane >= PIXEL_LANE_FIRST && lane <= PIXEL_LANE_LAST && (id & PIXEL_BIT) !== 0;
}

/** SQL over an integer expression `m`: pixelMadeId's test, for the migration that let the older land's facts go. */
export const pixelMadeIdSql = (/** @type {string} */ m) =>
  `(((${m}) >> 20) & 4095) BETWEEN ${PIXEL_LANE_FIRST} AND ${PIXEL_LANE_LAST} AND ((${m}) & ${PIXEL_BIT}) != 0`;

/**
 * Does a report about a place in `region` count? A Bay region's always; a province's where it names today's land.
 * @param {unknown} region @param {unknown} land
 */
export const witnessLandOk = (region, land) => !isProvinceRegion(/** @type {number} */ (region)) || land === LAND_LAW;

/**
 * Does a board's name at pixel (px, py) count? On the Bay's map always; past it where it names today's land.
 * @param {number} px @param {number} py @param {unknown} land
 */
export const placeLandOk = (px, py, land) => inBay(px, py) || land === LAND_LAW;

/**
 * A market request's hubs, with the land they were worked out on beside them.
 * @param {Record<string, unknown>} hubs
 */
export const hubsOnLand = (hubs) => ({ ...hubs, land: LAND_LAW });
