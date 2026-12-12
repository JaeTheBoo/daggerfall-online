// @ts-check
// The judge's reading of a map pixel's ground (src/net/realm/groundLaw.js): the climate and region of the maps as the
// page composes them, and the jungle's word from the continent's zones. A pixel past the Bay is read only once this
// thread has installed the continent. A thread that could not install it answers that it cannot read the ground, so
// the account service never compares a client with a wrong reading.
import { PIXEL_GROUND_KIND, GROUND_UNREAD, groundPixelOf } from '../../src/net/realm/groundLaw.js';
import { tamrielBiomeAt } from '../../src/world/tamriel/tamrielBiomes.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { tamrielInstalled } from './serverTamriel.js';

/** @typedef {import('../../src/net/realm/groundLaw.js').PixelGround} PixelGround */

const MALFORMED = Object.freeze({ ok: false, why: 'shape' });
const NOT_READ = Object.freeze({ ok: false, why: GROUND_UNREAD });

/** This thread's reader of a pixel's ground, or null before the game's files are read. @type {((x: number, y: number) => PixelGround) | null} */
let groundAt = null;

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
