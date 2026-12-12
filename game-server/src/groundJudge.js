// @ts-check
// The judge's reading of a map pixel's ground (src/net/realm/groundLaw.js): the climate and region of the maps as the
// page composes them, and the jungle's word from the continent's zones. A pixel past the Bay is read only once this
// thread has installed the continent. A thread that could not install it answers that it cannot read the ground, so
// the account service never compares a client with a wrong reading. A dungeon's ground is read by the id the
// professions key it with; one past the Bay also waits for the continent.
import {
  PIXEL_GROUND_KIND,
  DUNGEON_GROUND_KIND,
  GROUND_UNREAD,
  DUNGEON_UNKNOWN,
  groundPixelOf,
  dungeonGroundIdOf,
} from '../../src/net/realm/groundLaw.js';
import { BAY_PIXEL_IDS } from '../../src/world/placeIds.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { tamrielInstalled } from './serverTamriel.js';

/** @typedef {import('../../src/net/realm/groundLaw.js').PixelGround} PixelGround */
/** @typedef {import('../../src/net/realm/groundLaw.js').DungeonGround} DungeonGround */

const MALFORMED = Object.freeze({ ok: false, why: 'shape' });
const NOT_READ = Object.freeze({ ok: false, why: GROUND_UNREAD });
const NO_DUNGEON = Object.freeze({ ok: false, why: DUNGEON_UNKNOWN });

/** This thread's reader of a pixel's ground, or null before the game's files are read. @type {((x: number, y: number) => PixelGround) | null} */
let groundAt = null;
/** This thread's reader of a dungeon's ground by its id, or null before the game's files are read.
 *  @type {((id: number) => DungeonGround | null) | null} */
let dungeonGroundOf = null;

/**
 * Sets this thread's ground reader on its composed maps (judgePlaces.js composeMaps).
 * @param {{ getClimateIndex: (x: number, y: number) => number }} maps
 * @param {(x: number, y: number) => number | null} pixelRegion the region a pixel stands in, null off every region
 */
export function setJudgeGround(maps, pixelRegion) {
  groundAt = (x, y) => ({ climate: maps.getClimateIndex(x, y), region: pixelRegion(x, y), jungle: tamrielBiomeAt(x, y)?.jungle === true });
}

/**
 * The judge's answer to a ground request `{ k: 'ground', px, py }`: `{ ok: true, climate, region, jungle }`, or
 * `{ ok: false, why }` when the request is malformed or this thread cannot read that pixel.
 * @param {unknown} request
 * @returns {{ status: number, body: object, k: string, id: string }}
 */
export function groundBody(request) {
  const pixel = groundPixelOf(request);
  if (!pixel) return { status: 400, body: MALFORMED, k: PIXEL_GROUND_KIND, id: '-' };
  const reader = groundAt;
  if (!reader || !(inBay(pixel.x, pixel.y) || tamrielInstalled())) return { status: 200, body: NOT_READ, k: PIXEL_GROUND_KIND, id: '-' };
  try {
    return { status: 200, body: { ok: true, ...reader(pixel.x, pixel.y) }, k: PIXEL_GROUND_KIND, id: '-' };
  } catch {
    return { status: 200, body: NOT_READ, k: PIXEL_GROUND_KIND, id: '-' };
  }
}

/**
 * Sets this thread's reader of a dungeon's ground by its id (judgePlaces.js createJudgePlaces dungeonGround).
 * @param {(id: number) => DungeonGround | null} reader null for an id that names no place
 */
export function setJudgeDungeons(reader) {
  dungeonGroundOf = reader;
}

/**
 * The judge's answer to a dungeon ground request `{ k: 'dungeonground', id }`: `{ ok: true, climate, region }`,
 * `{ ok: false, why: 'unknown' }` for an id that names no place, or `{ ok: false, why }` when the request is malformed
 * or this thread cannot read that place.
 * @param {unknown} request
 * @returns {{ status: number, body: object, k: string, id: string }}
 */
export function dungeonGroundBody(request) {
  const id = dungeonGroundIdOf(request);
  if (id === null) return { status: 400, body: MALFORMED, k: DUNGEON_GROUND_KIND, id: '-' };
  const reader = dungeonGroundOf;
  if (!reader || !(id < BAY_PIXEL_IDS || tamrielInstalled())) return { status: 200, body: NOT_READ, k: DUNGEON_GROUND_KIND, id: '-' };
  try {
    const ground = reader(id);
    return { status: 200, body: ground ? { ok: true, ...ground } : NO_DUNGEON, k: DUNGEON_GROUND_KIND, id: '-' };
  } catch {
    return { status: 200, body: NOT_READ, k: DUNGEON_GROUND_KIND, id: '-' };
  }
}
