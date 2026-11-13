// THE CART'S HORSE, FOR THE TOOLS AND THE PINS: the 45 renders in the tree (public/art/studio/forge/horse,
// tools/sprite-forge/carthorse.py) read as the game reads them (src/systems/horse/horseArt.js). A tool or a pin reads one
// by its name here. With no palette laid on (world/dfLook.js), a picture keeps the render's own colours.
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { ownHorsePicture } from '../../src/systems/horse/horseArt.js';
import { readPng } from '../pngIO.mjs';

/** The studio in the tree. */
export const STUDIO_TREE = join(dirname(fileURLToPath(import.meta.url)), '..', '..', 'public', 'art', 'studio');

/** A studio path's bytes, from the tree. @param {string} path */
export const treeBytes = async (path) => new Uint8Array(readFileSync(join(STUDIO_TREE, path)));

/** A reader of the horse's pictures as top-down RGBA `{ width, height, data, spare }`, `spare` 1 where the tack lies. */
export function horsePictures() {
  return { picture: (/** @type {string} */ file) => ownHorsePicture(file, { fetchBytes: treeBytes, decode: readPng }) };
}
