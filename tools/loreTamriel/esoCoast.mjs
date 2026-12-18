// @ts-check
// The Elder Scrolls Online's 2023 map of Tamriel, read as land and sea: the coasts the lore land is bent onto
// (bendLoreLand.mjs). The map is the owner's chosen reference for Tamriel's shape. It stays out of the repository, and
// so does the mask made from it: only the bent land ships.
//
//     node tools/loreTamriel/esoCoast.mjs <eso-tamriel-2023.png> <coast.bin>
//
// The map draws land in warm parchment and the sea in grey-green, with a paler halo along each coast and the coast
// itself in dark ink. Vvardenfell, Solstheim and the zones ESO never built are drawn paler. Land is the union of three
// readings: the warm pieces the halo rings, the pale land the halo and the ink close in, and Solstheim's pale piece in
// its box. The ties the map draws at its scale are cut. Isles under MIN_ISLE pixels go, and inland water is land:
// the lakes the game draws are its own.
import { readFileSync, writeFileSync } from 'node:fs';
import { isMain } from '../lib/isMain.mjs';
import { readPng } from '../pngIO.mjs';

/** The map's size in pixels: the readings' boxes and sizes are measured on this map and no other. */
export const ESO_MAP_SIZE = Object.freeze({ width: 2048, height: 1724 });
/**
 * Where the map stands on the lore land's frame, one scale both ways: map squares a pixel, and the squares of its
 * (0, 0) corner. The fit gives the most overlap between the map's land and the heightmap's.
 */
export const ESO_FIT = Object.freeze({ squaresPerPixel: 0.11275, originU: 40.5, originV: 32 });
/**
 * The colour tests, on red less green: parchment at least `warm`, pale parchment at least `pale`, the sea's halo under
 * `halo`.
 */
export const ESO_COLOURS = Object.freeze({ warm: 27, pale: 12, halo: 2 });
/** The coast's dark ink: red, green and blue summing under this. It walls the sea off as the halo does. */
export const INK_SUM = 330;
/** Pale is read on the mean of red less green over the square this many pixels about a pixel. */
export const PALE_MEAN_REACH = 1;
/** A warm piece is land when at least this share of the outer water 3 to 8 pixels from it is halo. */
export const HALO_SHARE = 0.05;
/** A warm piece this large is the mainland, kept whatever its ring holds. */
const MAINLAND_PIXELS = 100000;
/** A piece the halo and ink close in is land if it is this large or holds a warm pixel; smaller ones are grain. */
export const CLOSED_PIECE_PIXELS = 2000;
/** Solstheim's box on the map, pixels: the island is drawn pale, so the largest piece of non-sea in the box is it. */
export const SOLSTHEIM_BOX = Object.freeze({ x0: 1265, y0: 235, x1: 1420, y1: 388 });
/**
 * Ties the map draws at its scale, map pixels, each a line cut to sea. Solstheim's tip is inked against Eastmarch's
 * coast, though the island stands apart. A dot off Valenwood's coast is inked to it by a stalk; parted, it is under
 * MIN_ISLE.
 */
export const ESO_STRAITS = Object.freeze([
  Object.freeze({ from: Object.freeze([1321, 377]), to: Object.freeze([1334, 389]) }),
  Object.freeze({ from: Object.freeze([669, 1120]), to: Object.freeze([674, 1123]) }),
]);
/** How far either side of a strait's line it is cut to sea, pixels. */
export const STRAIT_HALF_WIDTH = 4;
/** Land pieces under this many pixels are the sea's drawings, not isles. */
export const MIN_ISLE = 40;

/**
 * Calls `visit` with each of a pixel's four neighbours inside the image.
 * @param {number} at the pixel's index
 * @param {number} width the image's width
 * @param {number} height the image's height
 * @param {(next: number) => void} visit called with each neighbour's index
 */
function eachNeighbour(at, width, height, visit) {
  const x = at % width;
  if (x > 0) visit(at - 1);
  if (x < width - 1) visit(at + 1);
  if (at >= width) visit(at - width);
  if (at < width * (height - 1)) visit(at + width);
}

/**
 * A value's mean over the square `reach` pixels about each pixel, cut by the image's edge.
 * @param {(at: number) => number} valueAt a pixel's value
 * @param {number} width the image's width
 * @param {number} height the image's height
 * @param {number} reach the square's half side
 * @returns {Float32Array} the means
 */
export function boxMean(valueAt, width, height, reach) {
  const rows = new Float32Array(width * height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      let sum = 0;
      let count = 0;
      for (let i = Math.max(0, x - reach); i <= Math.min(width - 1, x + reach); i++, count++) sum += valueAt(y * width + i);
      rows[y * width + x] = sum / count;
    }
  const means = new Float32Array(width * height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      let sum = 0;
      let count = 0;
      for (let j = Math.max(0, y - reach); j <= Math.min(height - 1, y + reach); j++, count++) sum += rows[j * width + x];
      means[y * width + x] = sum / count;
    }
  return means;
}

/**
 * Cuts each strait to sea: the pixels within `halfWidth` of its line.
 * @param {Uint8Array} land 1 on land, cut in place
 * @param {number} width the image's width
 * @param {number} height the image's height
 * @param {ReadonlyArray<{ from: readonly number[], to: readonly number[] }>} straits each strait's line, pixels
 * @param {number} halfWidth the cut's half-width, pixels
 */
export function cutStraits(land, width, height, straits, halfWidth) {
  for (const { from, to } of straits) {
    const [ax, ay] = from;
    const [bx, by] = to;
    const length2 = (bx - ax) ** 2 + (by - ay) ** 2;
    const x0 = Math.max(0, Math.floor(Math.min(ax, bx) - halfWidth));
    const x1 = Math.min(width - 1, Math.ceil(Math.max(ax, bx) + halfWidth));
    const y0 = Math.max(0, Math.floor(Math.min(ay, by) - halfWidth));
    const y1 = Math.min(height - 1, Math.ceil(Math.max(ay, by) + halfWidth));
    for (let y = y0; y <= y1; y++)
      for (let x = x0; x <= x1; x++) {
        const t = Math.max(0, Math.min(1, ((x - ax) * (bx - ax) + (y - ay) * (by - ay)) / length2));
        if (Math.hypot(x - ax - t * (bx - ax), y - ay - t * (by - ay)) <= halfWidth) land[y * width + x] = 0;
      }
  }
}

/**
 * The pixels reached from the seeds through pixels that pass.
 * @param {number[]} seeds where the flood starts
 * @param {(at: number) => boolean} passes whether the flood may enter a pixel
 * @param {number} width the image's width
 * @param {number} height the image's height
 * @returns {Uint8Array} 1 on each reached pixel
 */
function flood(seeds, passes, width, height) {
  const reached = new Uint8Array(width * height);
  const stack = seeds.filter((at) => passes(at));
  for (const at of stack) reached[at] = 1;
  while (stack.length) {
    eachNeighbour(/** @type {number} */ (stack.pop()), width, height, (next) => {
      if (!reached[next] && passes(next)) {
        reached[next] = 1;
        stack.push(next);
      }
    });
  }
  return reached;
}

/**
 * The 4-connected pieces of a mask's value.
 * @param {Uint8Array} mask the mask
 * @param {number} value the value whose pieces are wanted
 * @param {number} width the image's width
 * @param {number} height the image's height
 * @returns {{ pieceOf: Int32Array, pieces: number[][] }} each pixel's piece (-1 for none), and each piece's pixels
 */
export function maskPieces(mask, value, width, height) {
  const pieceOf = new Int32Array(mask.length).fill(-1);
  const pieces = [];
  for (let start = 0; start < mask.length; start++) {
    if (mask[start] !== value || pieceOf[start] >= 0) continue;
    const id = pieces.length;
    const pixels = [start];
    pieceOf[start] = id;
    for (let index = 0; index < pixels.length; index++)
      eachNeighbour(pixels[index], width, height, (next) => {
        if (mask[next] === value && pieceOf[next] < 0) {
          pieceOf[next] = id;
          pixels.push(next);
        }
      });
    pieces.push(pixels);
  }
  return { pieceOf, pieces };
}

/**
 * A mask grown or shrunk by one pixel, 4-connected.
 * @param {Uint8Array} mask the mask
 * @param {boolean} grow true to grow, false to shrink
 * @param {number} width the image's width
 * @param {number} height the image's height
 * @returns {Uint8Array} the new mask
 */
function morph(mask, grow, width, height) {
  const out = new Uint8Array(mask.length);
  for (let at = 0; at < mask.length; at++) {
    if (!mask[at]) continue;
    if (grow) {
      out[at] = 1;
      eachNeighbour(at, width, height, (next) => (out[next] = 1));
    } else {
      let whole = true;
      eachNeighbour(at, width, height, (next) => (whole &&= mask[next] === 1));
      out[at] = whole ? 1 : 0;
    }
  }
  return out;
}

/**
 * The warm pieces the sea's halo rings. A one-pixel opening drops the sea's line drawings first. A piece whose outer
 * water, 3 to 8 pixels out, holds under HALO_SHARE halo is a parchment patch in the sea, not land.
 * @param {(at: number) => number} redLessGreen a pixel's red less its green
 * @param {number} width the image's width
 * @param {number} height the image's height
 * @param {number[]} border the pixels on the image's edge
 * @returns {Uint8Array} 1 on the warm land
 */
function warmLand(redLessGreen, width, height, border) {
  const warm = new Uint8Array(width * height);
  for (let at = 0; at < warm.length; at++) warm[at] = redLessGreen(at) >= ESO_COLOURS.warm ? 1 : 0;
  const opened = morph(morph(warm, false, width, height), true, width, height);
  const outerWater = flood(border, (at) => !opened[at], width, height);
  const { pieceOf, pieces } = maskPieces(opened, 1, width, height);
  const owner = new Int32Array(opened.length).fill(-1);
  const ringHalo = new Uint32Array(pieces.length);
  const ringAll = new Uint32Array(pieces.length);
  let front = [];
  for (let at = 0; at < opened.length; at++)
    if (opened[at]) {
      owner[at] = pieceOf[at];
      front.push(at);
    }
  for (let distance = 1; distance <= 8; distance++) {
    const next = [];
    for (const at of front)
      eachNeighbour(at, width, height, (near) => {
        if (owner[near] >= 0) return;
        owner[near] = owner[at];
        next.push(near);
        if (distance < 3 || !outerWater[near]) return;
        ringAll[owner[at]]++;
        if (redLessGreen(near) < ESO_COLOURS.halo + 2) ringHalo[owner[at]]++;
      });
    front = next;
  }
  pieces.forEach((pixels, id) => {
    const ringed = ringAll[id] > 0 && ringHalo[id] / ringAll[id] >= HALO_SHARE;
    if (pixels.length < MAINLAND_PIXELS && !ringed) for (const at of pixels) opened[at] = 0;
  });
  return opened;
}

/**
 * Land and sea on ESO's map.
 * @param {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} image the map, RGBA
 * @returns {Uint8Array} 1 on land, a byte a pixel
 */
export function esoLandMask(image) {
  const { width, height, data } = image;
  const redLessGreen = (/** @type {number} */ at) => data[at * 4] - data[at * 4 + 1];
  const border = [];
  for (let x = 0; x < width; x++) border.push(x, (height - 1) * width + x);
  for (let y = 0; y < height; y++) border.push(y * width, y * width + width - 1);

  const warm = warmLand(redLessGreen, width, height, border);
  // what the halo and the coast's ink close in, drawn pale: an island in a fill of its own, as Vvardenfell is, and the
  // zones ESO leaves unbuilt, as Skyrim's north. Where the sea is pale the halo thins, and the ink holds. The sea's
  // drawings close in sea, which is grey. Pale is read on the mean about a pixel, as the sea's grain has pale specks.
  const halo = (/** @type {number} */ at) => redLessGreen(at) < ESO_COLOURS.halo;
  const ink = new Uint8Array(width * height);
  for (let at = 0; at < ink.length; at++) ink[at] = data[at * 4] + data[at * 4 + 1] + data[at * 4 + 2] < INK_SUM ? 1 : 0;
  const open = flood(border, (at) => !halo(at) && !ink[at], width, height);
  const meanRedLessGreen = boxMean(redLessGreen, width, height, PALE_MEAN_REACH);
  const pale = new Uint8Array(width * height);
  for (let at = 0; at < pale.length; at++)
    pale[at] = !open[at] && !halo(at) && meanRedLessGreen[at] >= ESO_COLOURS.pale ? 1 : 0;
  // a one-pixel opening parts an isle from the coast its pale fringe touches
  const closed = morph(morph(pale, false, width, height), true, width, height);
  for (const pixels of maskPieces(closed, 1, width, height).pieces)
    if (pixels.length < CLOSED_PIECE_PIXELS && !pixels.some((at) => warm[at])) for (const at of pixels) closed[at] = 0;
  // Solstheim, drawn pale: the largest piece in its box clearly off the halo
  const box = new Uint8Array(width * height);
  for (let y = SOLSTHEIM_BOX.y0; y < Math.min(height, SOLSTHEIM_BOX.y1); y++)
    for (let x = SOLSTHEIM_BOX.x0; x < Math.min(width, SOLSTHEIM_BOX.x1); x++)
      box[y * width + x] = redLessGreen(y * width + x) > ESO_COLOURS.halo ? 1 : 0;
  const solstheim = maskPieces(box, 1, width, height).pieces.sort((a, b) => b.length - a.length)[0] ?? [];

  const land = new Uint8Array(width * height);
  for (let at = 0; at < land.length; at++) land[at] = warm[at] || closed[at] ? 1 : 0;
  for (const at of solstheim) land[at] = 1;
  cutStraits(land, width, height, ESO_STRAITS, STRAIT_HALF_WIDTH);
  for (const pixels of maskPieces(land, 1, width, height).pieces)
    if (pixels.length < MIN_ISLE) for (const at of pixels) land[at] = 0;
  const sea = flood(border, (at) => !land[at], width, height);
  for (let at = 0; at < land.length; at++) if (!sea[at]) land[at] = 1;
  return land;
}

/**
 * Writes a coast mask: its width and height as two little-endian u16, then a byte a pixel.
 * @param {string} path the file
 * @param {{ width: number, height: number, land: Uint8Array }} coast the mask
 */
export function writeCoast(path, coast) {
  const bytes = Buffer.alloc(4 + coast.land.length);
  bytes.writeUInt16LE(coast.width, 0);
  bytes.writeUInt16LE(coast.height, 2);
  bytes.set(coast.land, 4);
  writeFileSync(path, bytes);
}

/**
 * Reads a coast mask writeCoast wrote.
 * @param {string} path the file
 * @returns {{ width: number, height: number, land: Uint8Array }} the mask
 */
export function readCoast(path) {
  const bytes = readFileSync(path);
  const width = bytes.readUInt16LE(0);
  const height = bytes.readUInt16LE(2);
  return { width, height, land: new Uint8Array(bytes.buffer, bytes.byteOffset + 4, width * height) };
}

/**
 * Whether ESO's map draws land at a point of the lore land's frame.
 * @param {{ width: number, height: number, land: Uint8Array }} coast the mask
 * @param {number} u map squares east
 * @param {number} v map squares south
 * @returns {boolean} land
 */
export function esoLandAt(coast, u, v) {
  const x = Math.floor((u - ESO_FIT.originU) / ESO_FIT.squaresPerPixel);
  const y = Math.floor((v - ESO_FIT.originV) / ESO_FIT.squaresPerPixel);
  return x >= 0 && y >= 0 && x < coast.width && y < coast.height && coast.land[y * coast.width + x] === 1;
}

if (isMain(import.meta.url)) {
  const [mapPath, coastPath] = process.argv.slice(2);
  if (!mapPath || !coastPath) {
    console.error('usage: node tools/loreTamriel/esoCoast.mjs <eso-tamriel-2023.png> <coast.bin>');
    process.exit(1);
  }
  const image = readPng(readFileSync(mapPath));
  if (image.width !== ESO_MAP_SIZE.width || image.height !== ESO_MAP_SIZE.height) {
    console.error(`the map is ${image.width} x ${image.height}; the readings are measured on ESO's 2048 x 1724 map`);
    process.exit(1);
  }
  const land = esoLandMask(image);
  writeCoast(coastPath, { width: image.width, height: image.height, land });
  const pieces = maskPieces(land, 1, image.width, image.height).pieces.map((pixels) => pixels.length);
  console.log(`ESO coast: ${pieces.length} land pieces, the largest ${Math.max(...pieces)} pixels`);
}
