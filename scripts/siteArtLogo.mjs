// The site's logo at the sizes its pages draw it. The logo is the owner's own picture, kept whole in the tree; a
// page that shows it 50 px high has no use for all of it, so the build reads it once, makes it smaller and writes
// it with a palette. This is the one site picture read from a file, and the one file it reads.
import { readFileSync } from 'node:fs';
import { inflateSync } from 'node:zlib';
import { makeSheet } from './siteArtCanvas.mjs';

/** The logo's file, from the tree's root. */
export const LOGO_FILE = 'src/assets/branding/dfo-online.png';
/** The most inks a small logo is written in: one short of a palette's most, the clear one being the last. */
const LOGO_INKS = 255;
/** The steps a cell's cover is kept at, so a soft edge stays soft in a palette. */
const COVER_STEPS = [0, 96, 176, 255];

/** A PNG of eight bits a channel with cover, not interlaced, as a sheet. @param {Buffer} png */
export function sheetOfPng(png) {
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  if (png[24] !== 8 || png[25] !== 6 || png[28] !== 0) throw new Error('site logo: a PNG of 8 bits, with cover, not interlaced, is read');
  const parts = [];
  for (let at = 8; at < png.length; ) {
    const size = png.readUInt32BE(at);
    if (png.toString('latin1', at + 4, at + 8) === 'IDAT') parts.push(png.subarray(at + 8, at + 8 + size));
    at += 12 + size;
  }
  const rows = inflateSync(Buffer.concat(parts));
  const sheet = makeSheet(width, height);
  const wide = width * 4;
  for (let row = 0; row < height; row++) {
    const kind = rows[row * (wide + 1)];
    const from = row * (wide + 1) + 1;
    const out = row * wide;
    for (let col = 0; col < wide; col++) {
      const left = col >= 4 ? sheet.data[out + col - 4] : 0;
      const up = row ? sheet.data[out - wide + col] : 0;
      const corner = row && col >= 4 ? sheet.data[out - wide + col - 4] : 0;
      let guess = 0;
      if (kind === 1) guess = left;
      else if (kind === 2) guess = up;
      else if (kind === 3) guess = (left + up) >> 1;
      else if (kind === 4) {
        const near = left + up - corner;
        const [toLeft, toUp, toCorner] = [Math.abs(near - left), Math.abs(near - up), Math.abs(near - corner)];
        guess = toLeft <= toUp && toLeft <= toCorner ? left : toUp <= toCorner ? up : corner;
      }
      sheet.data[out + col] = (rows[from + col] + guess) & 255;
    }
  }
  return sheet;
}

/** A sheet made `width` cells wide, each new cell the mean of the cells it covers, weighed by their cover. */
export function shrunk(sheet, width) {
  const height = Math.round((sheet.height * width) / sheet.width);
  const out = makeSheet(width, height);
  const span = sheet.width / width;
  for (let row = 0; row < height; row++)
    for (let col = 0; col < width; col++) {
      const sums = [0, 0, 0, 0];
      let cells = 0;
      for (let y = Math.floor(row * span); y < Math.min(sheet.height, Math.ceil((row + 1) * span)); y++)
        for (let x = Math.floor(col * span); x < Math.min(sheet.width, Math.ceil((col + 1) * span)); x++) {
          const at = (y * sheet.width + x) * 4;
          const cover = sheet.data[at + 3];
          sums[0] += sheet.data[at] * cover;
          sums[1] += sheet.data[at + 1] * cover;
          sums[2] += sheet.data[at + 2] * cover;
          sums[3] += cover;
          cells += 1;
        }
      const at = (row * width + col) * 4;
      if (sums[3]) for (let part = 0; part < 3; part++) out.data[at + part] = sums[part] / sums[3];
      out.data[at + 3] = cells ? sums[3] / cells : 0;
    }
  return out;
}

/**
 * A sheet's inks cut to a palette's worth, in place: the cover goes to a few steps, and the colours are parted into
 * boxes by their widest channel until there are as many boxes as inks; every cell takes its box's mean.
 */
export function fewInks(sheet, most = LOGO_INKS) {
  const cells = [];
  for (let at = 0; at < sheet.data.length; at += 4) {
    const cover = COVER_STEPS.reduce((best, step) => (Math.abs(step - sheet.data[at + 3]) < Math.abs(best - sheet.data[at + 3]) ? step : best), 0);
    sheet.data[at + 3] = cover;
    if (cover) cells.push(at);
    else sheet.data.fill(0, at, at + 4);
  }
  let boxes = [cells];
  while (boxes.length < most) {
    let widest = null;
    for (const box of boxes) {
      if (box.length < 2) continue;
      for (let part = 0; part < 4; part++) {
        let low = 255;
        let high = 0;
        for (const at of box) {
          low = Math.min(low, sheet.data[at + part]);
          high = Math.max(high, sheet.data[at + part]);
        }
        if (!widest || (high - low) * box.length > widest.weight) widest = { box, part, weight: (high - low) * box.length };
      }
    }
    if (!widest || !widest.weight) break;
    const sorted = widest.box.slice().sort((one, two) => sheet.data[one + widest.part] - sheet.data[two + widest.part]);
    const half = sorted.length >> 1;
    boxes = boxes.filter((box) => box !== widest.box).concat([sorted.slice(0, half), sorted.slice(half)]);
  }
  for (const box of boxes) {
    const mean = [0, 0, 0, 0];
    for (const at of box) for (let part = 0; part < 4; part++) mean[part] += sheet.data[at + part];
    for (const at of box) for (let part = 0; part < 4; part++) sheet.data[at + part] = Math.round(mean[part] / box.length);
  }
  return sheet;
}

let whole = null;

/** The logo `width` cells wide, in a palette. @param {number} width */
export function logoSheet(width) {
  whole ??= sheetOfPng(readFileSync(new URL(`../${LOGO_FILE}`, import.meta.url)));
  return fewInks(shrunk(whole, width));
}
