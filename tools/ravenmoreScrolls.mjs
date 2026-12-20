// @ts-check
// Builds the Profession and Mastery Scrolls' pictures from Ravenmore's Fantasy Icon Pack scroll (`Icon Pack/128x128/
// scroll.png` in RavenmoreIconPack_2017.zip): turned to lie flat as Daggerfall's own scroll lies, shrunk to that
// icon's size with hard edges, and its cord painted green or red. The files keep full colour: the game snaps each to
// the player's own palette as it loads (src/world/scrollArt.js), so nothing of Daggerfall's is in them.
//
//     node tools/ravenmoreScrolls.mjs <path to scroll.png> [out dir, default vendor/ravenmore-icons]
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { readPng, writePng } from './pngIO.mjs';

/** Daggerfall's scroll icon is 43 x 22; a flat scroll with its cord hanging below needs a little more height. */
export const ICON_BOX = Object.freeze({ width: 43, height: 32 });
/** Ravenmore's scroll lies corner to corner; this many degrees clockwise lays it flat. */
export const TURN_DEGREES = 40;
/** How far each texel's lightness is pushed from the middle: a shrunk painting goes flat without it. */
export const CONTRAST = 1.15;
/** Each scroll's cord hue, in degrees: a green for the Profession Scroll and a red for the Mastery Scroll. */
export const CORD_HUES = Object.freeze({ profession: 100, mastery: 3 });
/** The least saturation a painted cord keeps, so a dark strand still reads as its colour. */
const CORD_MIN_SATURATION = 0.45;
/** A texel covered at least this much stays, the rest are clear: Daggerfall's icons have no soft edges. */
const SOLID_ALPHA = 128;

/** @typedef {{ width: number, height: number, data: Uint8Array }} Picture */

/**
 * The picture turned clockwise, on a canvas that holds all of it, each texel sampled between its four nearest.
 * Colour is weighed by alpha, so the clear ground never bleeds into an edge.
 * @param {Picture} source @param {number} degrees @returns {Picture}
 */
export function turned(source, degrees) {
  const angle = (degrees * Math.PI) / 180;
  const cos = Math.cos(angle);
  const sin = Math.sin(angle);
  const width = Math.ceil(Math.abs(source.width * cos) + Math.abs(source.height * sin));
  const height = Math.ceil(Math.abs(source.width * sin) + Math.abs(source.height * cos));
  const data = new Uint8Array(width * height * 4);
  const [sourceMidX, sourceMidY, midX, midY] = [source.width / 2, source.height / 2, width / 2, height / 2];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const dx = x + 0.5 - midX;
      const dy = y + 0.5 - midY;
      const sampleX = dx * cos + dy * sin + sourceMidX - 0.5;
      const sampleY = -dx * sin + dy * cos + sourceMidY - 0.5;
      data.set(sampleBetween(source, sampleX, sampleY), (y * width + x) * 4);
    }
  }
  return { width, height, data };
}

/** The colour at a point between texels, alpha-weighed. @param {Picture} source @param {number} x @param {number} y */
function sampleBetween(source, x, y) {
  const left = Math.floor(x);
  const top = Math.floor(y);
  const sum = [0, 0, 0, 0];
  for (const [offsetX, offsetY, weight] of [
    [0, 0, (1 - (x - left)) * (1 - (y - top))],
    [1, 0, (x - left) * (1 - (y - top))],
    [0, 1, (1 - (x - left)) * (y - top)],
    [1, 1, (x - left) * (y - top)],
  ]) {
    const column = left + offsetX;
    const row = top + offsetY;
    if (column < 0 || row < 0 || column >= source.width || row >= source.height) continue;
    const at = (row * source.width + column) * 4;
    const alpha = (source.data[at + 3] / 255) * weight;
    for (let channel = 0; channel < 3; channel++) sum[channel] += source.data[at + channel] * alpha;
    sum[3] += alpha;
  }
  if (sum[3] === 0) return [0, 0, 0, 0];
  return [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], sum[3] * 255].map(Math.round);
}

/** The picture cut to the box its visible texels fill. @param {Picture} source @returns {Picture} */
export function trimmed(source) {
  let [left, top, right, bottom] = [source.width, source.height, -1, -1];
  for (let y = 0; y < source.height; y++) {
    for (let x = 0; x < source.width; x++) {
      if (source.data[(y * source.width + x) * 4 + 3] === 0) continue;
      [left, top, right, bottom] = [Math.min(left, x), Math.min(top, y), Math.max(right, x), Math.max(bottom, y)];
    }
  }
  const width = right - left + 1;
  const height = bottom - top + 1;
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) {
    const from = ((top + y) * source.width + left) * 4;
    data.set(source.data.subarray(from, from + width * 4), y * width * 4);
  }
  return { width, height, data };
}

/**
 * The picture shrunk to fit `box`, each new texel the alpha-weighed mean of the area it covers, then hard-edged: a
 * texel covered less than SOLID_ALPHA is clear, any other solid.
 * @param {Picture} source @param {{ width: number, height: number }} box @returns {Picture}
 */
export function shrunkInto(source, box) {
  const scale = Math.min(box.width / source.width, box.height / source.height, 1);
  const width = Math.max(1, Math.round(source.width * scale));
  const height = Math.max(1, Math.round(source.height * scale));
  const stepX = source.width / width;
  const stepY = source.height / height;
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const sum = [0, 0, 0, 0];
      let area = 0;
      for (let row = Math.floor(y * stepY); row < Math.ceil((y + 1) * stepY); row++) {
        const coverY = Math.min(row + 1, (y + 1) * stepY) - Math.max(row, y * stepY);
        for (let column = Math.floor(x * stepX); column < Math.ceil((x + 1) * stepX); column++) {
          const coverage = coverY * (Math.min(column + 1, (x + 1) * stepX) - Math.max(column, x * stepX));
          const at = (row * source.width + column) * 4;
          const alpha = (source.data[at + 3] / 255) * coverage;
          for (let channel = 0; channel < 3; channel++) sum[channel] += source.data[at + channel] * alpha;
          sum[3] += alpha;
          area += coverage;
        }
      }
      if ((sum[3] / area) * 255 < SOLID_ALPHA) continue;
      data.set([sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], 255].map(Math.round), (y * width + x) * 4);
    }
  }
  return { width, height, data };
}

/** RGB 0..255 to hue in degrees, saturation and lightness 0..1. @param {number[]} rgb */
export function toHsl([red, green, blue]) {
  const [r, g, b] = [red / 255, green / 255, blue / 255];
  const max = Math.max(r, g, b);
  const min = Math.min(r, g, b);
  const lightness = (max + min) / 2;
  if (max === min) return [0, 0, lightness];
  const delta = max - min;
  const saturation = lightness > 0.5 ? delta / (2 - max - min) : delta / (max + min);
  const hue = max === r ? (g - b) / delta + (g < b ? 6 : 0) : max === g ? (b - r) / delta + 2 : (r - g) / delta + 4;
  return [hue * 60, saturation, lightness];
}

/** Hue in degrees, saturation and lightness 0..1 back to RGB 0..255. @param {number[]} hsl */
export function fromHsl([hue, saturation, lightness]) {
  const chroma = (1 - Math.abs(2 * lightness - 1)) * saturation;
  const second = chroma * (1 - Math.abs(((hue / 60) % 2) - 1));
  const base = lightness - chroma / 2;
  const sector = Math.floor((((hue % 360) + 360) % 360) / 60);
  const [r, g, b] = [
    [chroma, second, 0],
    [second, chroma, 0],
    [0, chroma, second],
    [0, second, chroma],
    [second, 0, chroma],
    [chroma, 0, second],
  ][sector];
  return [r, g, b].map((channel) => Math.round((channel + base) * 255));
}

/** Whether a texel is the cord's: its orange-red, not the paper's tan nor the spiral's dark brown. */
const isCord = (/** @type {number} */ hue, /** @type {number} */ saturation, /** @type {number} */ lightness) =>
  (hue < 19 || hue > 340) && saturation > 0.5 && lightness > 0.24 && lightness < 0.7;

/**
 * The icon with its lightness pushed by CONTRAST and its cord painted `cordHue`, every other texel its own hue.
 * Pure: answers a new picture.
 * @param {Picture} icon @param {number} cordHue @returns {Picture}
 */
export function painted(icon, cordHue) {
  const data = new Uint8Array(icon.data.length);
  for (let at = 0; at < data.length; at += 4) {
    if (icon.data[at + 3] === 0) continue;
    const [hue, saturation, lightness] = toHsl([icon.data[at], icon.data[at + 1], icon.data[at + 2]]);
    const pushed = Math.min(1, Math.max(0, 0.5 + (lightness - 0.5) * CONTRAST));
    const colour = isCord(hue, saturation, pushed)
      ? fromHsl([cordHue, Math.max(CORD_MIN_SATURATION, saturation), pushed])
      : fromHsl([hue, saturation, pushed]);
    data.set([...colour, 255], at);
  }
  return { width: icon.width, height: icon.height, data };
}

/** Both scrolls' pictures from Ravenmore's scroll. @param {Picture} source */
export function scrollPictures(source) {
  const icon = shrunkInto(trimmed(turned(source, TURN_DEGREES)), ICON_BOX);
  return { profession: painted(icon, CORD_HUES.profession), mastery: painted(icon, CORD_HUES.mastery) };
}

if (isMain(import.meta.url)) {
  const [sourcePath, outDir = 'vendor/ravenmore-icons'] = process.argv.slice(2);
  if (!sourcePath) {
    console.error('usage: node tools/ravenmoreScrolls.mjs <scroll.png> [out dir]');
    process.exit(1);
  }
  const png = readPng(readFileSync(sourcePath));
  const pictures = scrollPictures({ width: png.width, height: png.height, data: new Uint8Array(png.data) });
  for (const [kind, picture] of Object.entries(pictures)) {
    writeFileSync(join(outDir, `scroll-${kind}.png`), writePng(picture));
    console.log(`scroll-${kind}.png: ${picture.width} x ${picture.height}`);
  }
}
