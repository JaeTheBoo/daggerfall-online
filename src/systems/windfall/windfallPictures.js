// @ts-check
// WINDFALL'S PICTURES, THE SPRITE FORGE'S RENDERS (tools/sprite-forge/items/particles.py). The three pictures Windfall
// 1.0.0's particles wear keep its names and sizes: two 64 x 64 sheets of 8 x 8 leaves (spring and summer green, fall's
// reds and golds) and a 16 x 16 snowflake. A leaf keeps its kind, shape and tumble on both sheets and only its colour
// turns. A pixel is whole or empty, as the particles cut them out at a half (render/windfallParticles.js). Each is
// fetched from the studio the first time the particles ask, and snapped to the player's palette with no grain, as every
// forge render is.
import { fetchForgeRender } from '../studioArt/forgeRender.js';
import { WINDFALL_PICTURES } from '../studioArt/forgeOwnPictures.js';
import { decodePng } from '../textureReplacement.js';
import { dfLook } from '../../world/dfLook.js';

/** Each picture's side, in pixels, by its name (render/windfallParticles.js WINDFALL_PICTURES). */
export const WINDFALL_PICTURE_SIZE = Object.freeze({ spring_summer_leaves: 64, fall_leaves: 64, snowflake: 16 });
/** A sheet's tiles a side, and a tile's pixels a side. */
export const WINDFALL_SHEET = Object.freeze({ tiles: 8, tile: 8 });

/** A picture's render, its path under the studio, by its name; null for a name the mod has none of. */
export const windfallPicturePath = (name) =>
  Object.hasOwn(WINDFALL_PICTURES, name) ? WINDFALL_PICTURES[name] : null;

/**
 * A picture by its name: { width, height, data } (top row first, RGBA), or null for a name the mod has none of. The
 * fetch and the decode are handed in so a test can serve the render from the tree.
 * @param {string} name
 * @param {{ fetchBytes?: (path: string) => Promise<Uint8Array>,
 *   decode?: (bytes: Uint8Array) => Promise<{ width: number, height: number, data: Uint8Array }> | { width: number, height: number, data: Uint8Array } }} [io]
 */
export async function loadWindfallPicture(name, { fetchBytes = fetchForgeRender, decode = decodePng } = {}) {
  const path = windfallPicturePath(name);
  if (!path) return null;
  return dfLook(await decode(await fetchBytes(path)), 0, 0);
}
