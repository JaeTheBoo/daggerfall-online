// @ts-check
// Builds the dungeon difficulty skull from Tanya Riarey's Skull Game Icons (`skull_icon_03.png` in skull_icons_512.zip):
// its bone turned charcoal with a green light on the brow and round the edge, its eyes red, and the whole shrunk with
// hard edges to the size the signs draw it at. No colour of Daggerfall's is in it.
//
//     node tools/dungeonSkull.mjs <path to skull_icon_03.png> [out dir, default vendor/riarey-skulls]
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { readPng, writePng } from './pngIO.mjs';
import { shrunkInto, trimmed } from './ravenmoreScrolls.mjs';

/** @typedef {import('./ravenmoreScrolls.mjs').Picture} Picture */
/** @typedef {readonly number[]} Rgb */

/** The box the skull is shrunk to fit: the height of a sign's line. */
export const SKULL_BOX = Object.freeze({ width: 16, height: 16 });
/** The bone's colours by how light the painting is there, from its shadows (0) to its brightest light (1). */
const BONE = /** @type {ReadonlyArray<readonly [number, Rgb]>} */ ([
  [0, [6, 6, 7]],
  [0.35, [20, 20, 22]],
  [0.6, [43, 44, 46]],
  [0.76, [69, 73, 74]],
  [0.86, [95, 122, 76]],
  [0.95, [147, 198, 95]],
  [1, [194, 240, 138]],
]);
/** The green light round the skull's edge, how much of it shows there, and how far in it reaches (source texels). */
const RIM = Object.freeze({ colour: [134, 172, 70], strength: 0.75, whole: 22, reach: 44 });
/** The jaw takes less of the rim: from this row down, this share. */
const JAW = Object.freeze({ fromRow: 360, share: 0.55 });
/** A shrunk painting goes dull, so its bone is lit by this much after. */
const GAIN = 1.12;
/** The eye sockets on the source: their middles and half sizes. */
const EYES = Object.freeze([
  { x: 155, y: 303, width: 62, height: 44 },
  { x: 370, y: 301, width: 62, height: 44 },
]);
/** An eye's fire and the dark red round it, and how far out of the socket's half size each reaches. */
const FIRE = Object.freeze({ core: [255, 40, 22], coreTo: 0.6, edge: [130, 22, 6], edgeTo: 1.1 });
/** A texel of less alpha than this is outside the skull. */
const OUTSIDE_ALPHA = 40;

/** @param {Rgb} from @param {Rgb} to @param {number} share */
const between = (from, to, share) => from.map((channel, i) => channel + (to[i] - channel) * share);

/** The bone's colour where the painting is `lightness` light, 0 to 1. @param {number} lightness */
function boneAt(lightness) {
  const next = BONE.findIndex(([at]) => lightness <= at);
  if (next < 1) return BONE[next < 0 ? BONE.length - 1 : 0][1];
  const [low, dark] = BONE[next - 1];
  const [high, light] = BONE[next];
  return between(dark, light, (lightness - low) / (high - low));
}

/** How many texels each texel lies inside the outline, stepping by row and column; 0 outside. @param {Picture} source */
function depthsOf({ width, height, data }) {
  const depths = new Uint16Array(width * height);
  const step = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ from) => {
    const at = y * width + x;
    const beside = x - from < 0 || x - from >= width ? 0 : depths[at - from];
    const over = y - from < 0 || y - from >= height ? 0 : depths[at - from * width];
    return 1 + Math.min(beside, over);
  };
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++)
      depths[y * width + x] = data[(y * width + x) * 4 + 3] < OUTSIDE_ALPHA ? 0 : step(x, y, 1);
  for (let y = height - 1; y >= 0; y--)
    for (let x = width - 1; x >= 0; x--) {
      const at = y * width + x;
      if (depths[at]) depths[at] = Math.min(depths[at], step(x, y, -1));
    }
  return depths;
}

/** The skull in charcoal and green, at its own size. Pure: answers a new picture. @param {Picture} source @returns {Picture} */
export function charcoaled(source) {
  const depths = depthsOf(source);
  const data = new Uint8Array(source.data.length);
  for (let at = 0; at < depths.length; at++) {
    const [red, green, blue, alpha] = source.data.subarray(at * 4, at * 4 + 4);
    const bone = boneAt((red * 0.3 + green * 0.59 + blue * 0.11) / 255);
    const nearEdge = Math.min(1, Math.max(0, (RIM.reach - depths[at]) / RIM.whole));
    const row = Math.floor(at / source.width);
    const lit = between(bone, RIM.colour, RIM.strength * nearEdge * (row < JAW.fromRow ? 1 : JAW.share));
    data.set([...lit.map(Math.round), alpha], at * 4);
  }
  return { width: source.width, height: source.height, data };
}

/** The visible box's top left corner on the source, which trimmed() cuts to. @param {Picture} source */
function cornerOf({ width, height, data }) {
  let [left, top] = [width, height];
  for (let at = 0; at < width * height; at++) {
    if (data[at * 4 + 3] === 0) continue;
    left = Math.min(left, at % width);
    top = Math.min(top, Math.floor(at / width));
  }
  return { left, top };
}

/** The sign's skull from the painting: charcoal, shrunk, its bone lit again and its eyes red. @param {Picture} source @returns {Picture} */
export function dungeonSkull(source) {
  const whole = trimmed(charcoaled(source));
  const { left, top } = cornerOf(source);
  const small = shrunkInto(whole, SKULL_BOX);
  const data = new Uint8Array(small.data.length);
  for (let at = 0; at < small.width * small.height; at++) {
    if (small.data[at * 4 + 3] === 0) continue;
    const x = (((at % small.width) + 0.5) * whole.width) / small.width + left;
    const y = ((Math.floor(at / small.width) + 0.5) * whole.height) / small.height + top;
    const socket = Math.min(...EYES.map((eye) => Math.hypot((x - eye.x) / eye.width, (y - eye.y) / eye.height)));
    const bone = [...small.data.subarray(at * 4, at * 4 + 3)].map((channel) => Math.min(255, Math.round(channel * GAIN)));
    const colour = socket < FIRE.coreTo ? FIRE.core : socket < FIRE.edgeTo ? FIRE.edge : bone;
    data.set([...colour, 255], at * 4);
  }
  return { width: small.width, height: small.height, data };
}

if (isMain(import.meta.url)) {
  const [sourcePath, outDir = 'vendor/riarey-skulls'] = process.argv.slice(2);
  if (!sourcePath) {
    console.error('usage: node tools/dungeonSkull.mjs <skull_icon_03.png> [out dir]');
    process.exit(1);
  }
  const png = readPng(readFileSync(sourcePath));
  const skull = dungeonSkull({ width: png.width, height: png.height, data: new Uint8Array(png.data) });
  writeFileSync(join(outDir, 'dungeon-skull.png'), writePng(skull));
  console.log(`dungeon-skull.png: ${skull.width} x ${skull.height}`);
}
