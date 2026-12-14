// @ts-check
// A map pixel's ground as the game server's judge reads it off the game's files: the pixel's climate, its region and
// whether it stands in a jungle zone past the Bay. A dungeon's ground is its place's climate and region, by the id the
// professions key it with. The account service holds no map, so it asks the judge at each harvest and the ground a
// node is worked on is the server's reading, never only the client's word.
import { worldPixelOk } from '../wire.js';
import { regionOk, dungeonOk } from '../nodeLaw.js';

/** The judge's kind for a pixel's ground: a request that carries no save. */
export const PIXEL_GROUND_KIND = 'ground';

/** The judge's kind for a dungeon's ground: a request that carries no save. */
export const DUNGEON_GROUND_KIND = 'dungeonground';

/** The judge's reason for a ground it cannot read: a thread without the game's files, or without the land past the Bay. */
export const GROUND_UNREAD = 'files';

/** The judge's reason for a dungeon id that names no place it knows. */
export const DUNGEON_UNKNOWN = 'unknown';

/**
 * The judge's request for the ground at map pixel (x, y).
 * @param {number} x @param {number} y
 * @returns {{ k: string, px: number, py: number }}
 */
export const groundRequest = (x, y) => ({ k: PIXEL_GROUND_KIND, px: x, py: y });

/**
 * The pixel a ground request names, or null when the request is not one or its pixel is outside the world.
 * @param {any} request
 * @returns {{ x: number, y: number } | null}
 */
export function groundPixelOf(request) {
  if (!request || typeof request !== 'object' || request.k !== PIXEL_GROUND_KIND) return null;
  if (!worldPixelOk(request.px) || !worldPixelOk(request.py)) return null;
  return { x: request.px, y: request.py };
}

/** A pixel's ground: climate index, region index (null at sea) and jungle's word. @typedef {{ climate: number, region: number | null, jungle: boolean }} PixelGround */

/**
 * The judge's answer read as a pixel's ground, or null when it is not a well-formed answer.
 * @param {unknown} answer
 * @returns {PixelGround | null}
 */
export function groundAnswerOf(answer) {
  if (!answer || typeof answer !== 'object') return null;
  const { ok, climate, region, jungle } = /** @type {Record<string, unknown>} */ (answer);
  if (ok !== true || !Number.isSafeInteger(climate) || typeof jungle !== 'boolean') return null;
  if (region !== null && !regionOk(region)) return null;
  return { climate: /** @type {number} */ (climate), region: /** @type {number | null} */ (region), jungle };
}

/**
 * Whether a client's claimed ground is the judge's: the same climate, the same region and the same jungle's word.
 * @param {{ climate: unknown, region: unknown, jungle: boolean }} claim
 * @param {PixelGround} judged
 */
export const groundAgrees = (claim, judged) =>
  claim.climate === judged.climate && claim.region === judged.region && claim.jungle === judged.jungle;

/**
 * The judge's request for the ground of the dungeon the professions key `id` (scenes/dungeonIdentity.js dungeonIdOf).
 * @param {number} id
 * @returns {{ k: string, id: number }}
 */
export const dungeonGroundRequest = (id) => ({ k: DUNGEON_GROUND_KIND, id });

/**
 * The dungeon id a dungeon ground request names, or null when the request is not one or its id is no dungeon's.
 * @param {any} request
 * @returns {number | null}
 */
export function dungeonGroundIdOf(request) {
  if (!request || typeof request !== 'object' || request.k !== DUNGEON_GROUND_KIND) return null;
  return dungeonOk(request.id) ? request.id : null;
}

/** A dungeon's ground: its place's climate index and region index. @typedef {{ climate: number, region: number }} DungeonGround */

/**
 * The judge's answer read as a dungeon's ground, or null when it is not a well-formed answer or names no ground.
 * @param {unknown} answer
 * @returns {DungeonGround | null}
 */
export function dungeonGroundAnswerOf(answer) {
  if (!answer || typeof answer !== 'object') return null;
  const { ok, climate, region } = /** @type {Record<string, unknown>} */ (answer);
  if (ok !== true || !Number.isSafeInteger(climate) || !regionOk(region)) return null;
  return { climate: /** @type {number} */ (climate), region: /** @type {number} */ (region) };
}
