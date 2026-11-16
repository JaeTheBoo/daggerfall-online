// THE PAINTER'S MEASURES: for each classic picture the forged world wears - every record of every TEXTURE archive the
// Prop Forge, the Building Forge and the Room Kit name, and of each archive the climates and seasons swap one for - a
// few numbers read off the freeware's TEXTURE files: its size and frames, its share of see-through texels, its four
// main colours and their weights, how much of its light runs in rows or in columns and at what period, and its grain
// (the mean step in light from a texel to the next). Numbers only: the Painter (src/world/paint/painter.js) paints its
// own picture from them, never a texel of the classic one.
//
//   ARENA2_PATH=... node tools/paintMeasure.mjs            prints the module
//   ARENA2_PATH=... node tools/paintMeasure.mjs --write    writes src/world/paint/paintTable.js (kept compact)
import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from './lib/isMain.mjs';
import { TextureFile } from '../src/formats/textureFile.js';
import { DFPalette } from '../src/formats/dfPalette.js';
import { classicRecordRgba } from '../src/formats/derivedTexture.js';
import { PROP_TABLE } from '../src/world/props/propTable.js';
import { BUILDING_TABLE } from '../src/world/buildings/buildingTable.js';
import { KIT_TABLE } from '../src/world/kit/kitTable.js';
import { applyClimate, SEASON, getClimateTextureInfo, CLIMATE_SET_NAMES } from '../src/world/climateSwaps.js';

/** Daggerfall's climate bases (ClimateSwaps), each a hundred's offset of a texture set. */
const CLIMATE_BASES = [0, 100, 300, 400];

const MODULE = 'src/world/paint/paintTable.js';

/** Every picture the forged world names, as `archive.record`, with the use it is named for. */
export function forgedPictures() {
  const uses = new Map();
  const note = (look, use) => {
    if (!look) return;
    const key = `${look[0]}.${look[1]}`;
    if (!uses.has(key)) uses.set(key, new Set());
    uses.get(key).add(use);
  };
  for (const piece of Object.values(PROP_TABLE)) {
    piece.looks.forEach((look) => note(look, 'prop'));
    note(piece.doorLook, 'door');
    note(piece.bedding, 'cloth');
  }
  for (const building of Object.values(BUILDING_TABLE)) {
    building.walls.forEach((look) => note(look, 'wall'));
    building.roofs.forEach((look) => note(look, 'roof'));
    note(building.glass, 'window');
    note(building.doorLook, 'door');
  }
  const SIDE = ['wall', 'wall', 'ceiling', 'floor', 'wall', 'wall'];
  for (const piece of Object.values(KIT_TABLE)) {
    for (const face of piece.faces) note(piece.pictures[face[6]], SIDE[face[0]]);
    for (const tri of piece.sloped ?? []) note(piece.pictures[tri[0]], 'slope');
  }
  note([67, 0], 'prop');
  return uses;
}

/** A picture's numbers: [width, height, frames, clear %, row %, column %, row period, column period, grain, then four
 *  colours as r, g, b, weight %]. */
export function measurePicture(rgba, frames) {
  const { width, height, data } = rgba;
  const lum = new Float32Array(width * height);
  const solid = [];
  let clear = 0;
  for (let i = 0; i < width * height; i++) {
    if (!data[i * 4 + 3]) {
      clear++;
      continue;
    }
    lum[i] = 0.299 * data[i * 4] + 0.587 * data[i * 4 + 1] + 0.114 * data[i * 4 + 2];
    solid.push(i);
  }
  const mean = solid.reduce((sum, i) => sum + lum[i], 0) / (solid.length || 1);
  const total = solid.reduce((sum, i) => sum + (lum[i] - mean) ** 2, 0) / (solid.length || 1) || 1;
  const profile = (along) => {
    const count = along ? height : width;
    return Array.from({ length: count }, (_, k) => {
      let sum = 0;
      const span = along ? width : height;
      for (let j = 0; j < span; j++) sum += along ? lum[k * width + j] : lum[j * width + k];
      return sum / span;
    });
  };
  const rows = profile(true),
    columns = profile(false);
  const share = (values) => {
    const average = values.reduce((sum, value) => sum + value, 0) / values.length;
    return Math.round((100 * values.reduce((sum, value) => sum + (value - average) ** 2, 0)) / values.length / total);
  };
  // The period whose shift best matches a profile with itself, cyclically: a course's height, a plank's width.
  const period = (values) => {
    const average = values.reduce((sum, value) => sum + value, 0) / values.length;
    let best = 0,
      lag = 0;
    for (let shift = 3; shift <= values.length / 2; shift++) {
      let sum = 0;
      for (let k = 0; k < values.length; k++)
        sum += (values[k] - average) * (values[(k + shift) % values.length] - average);
      if (sum > best) [best, lag] = [sum, shift];
    }
    return lag;
  };
  let steps = 0,
    stepCount = 0;
  for (let y = 0; y < height; y++)
    for (let x = 0; x + 1 < width; x++) {
      const here = y * width + x;
      if (!data[here * 4 + 3] || !data[(here + 1) * 4 + 3]) continue;
      steps += Math.abs(lum[here + 1] - lum[here]);
      stepCount++;
    }
  // Four colours: a few rounds of k-means over the solid texels, seeded by light.
  const colour = (i) => [data[i * 4], data[i * 4 + 1], data[i * 4 + 2]];
  const sorted = solid.slice().sort((a, b) => lum[a] - lum[b]);
  let centres = [0.12, 0.38, 0.62, 0.88].map((at) => colour(sorted[Math.floor(at * (sorted.length - 1))] ?? 0));
  let counts = [0, 0, 0, 0];
  for (let round = 0; round < 6 && solid.length; round++) {
    const sums = centres.map(() => [0, 0, 0]);
    counts = [0, 0, 0, 0];
    for (const i of solid) {
      const c = colour(i);
      let near = 0,
        nearest = Infinity;
      centres.forEach((centre, k) => {
        const d = (c[0] - centre[0]) ** 2 + (c[1] - centre[1]) ** 2 + (c[2] - centre[2]) ** 2;
        if (d < nearest) [nearest, near] = [d, k];
      });
      counts[near]++;
      c.forEach((value, axis) => (sums[near][axis] += value));
    }
    centres = centres.map((centre, k) => (counts[k] ? sums[k].map((value) => Math.round(value / counts[k])) : centre));
  }
  const order = [0, 1, 2, 3].sort(
    (a, b) =>
      0.299 * centres[a][0] +
      0.587 * centres[a][1] +
      0.114 * centres[a][2] -
      (0.299 * centres[b][0] + 0.587 * centres[b][1] + 0.114 * centres[b][2]),
  );
  return [
    width,
    height,
    frames,
    Math.round((100 * clear) / (width * height)),
    share(rows),
    share(columns),
    period(rows),
    period(columns),
    Math.round((10 * steps) / (stepCount || 1)) / 10,
    ...order.flatMap((k) => [...centres[k], Math.round((100 * counts[k]) / (solid.length || 1))]),
  ];
}

/** Every measured picture, by `archive.record`, with the uses the forged world names it for. */
export function measurePaintTable(arena2) {
  const palette = new DFPalette();
  palette.load(new Uint8Array(readFileSync(join(arena2, 'ART_PAL.COL'))));
  const uses = forgedPictures();
  // Each named picture and every archive the climates and seasons swap it for, its use carried to them.
  const wanted = new Map();
  for (const [key, use] of uses) {
    const [archive, record] = key.split('.').map(Number);
    // The ground's own set is World 2.0's to paint, with the terrain: a mound wears it as the land does.
    if (CLIMATE_SET_NAMES[getClimateTextureInfo(archive).textureSet] === 'Exterior_Terrain') continue;
    for (const base of CLIMATE_BASES)
      for (const season of Object.values(SEASON)) {
        const swapped = applyClimate(archive, record, base, season);
        const at = `${swapped}.${record}`;
        if (!wanted.has(at)) wanted.set(at, new Set());
        use.forEach((one) => wanted.get(at).add(one));
      }
  }
  const files = [...new Set([...wanted.keys()].map((key) => Number(key.split('.')[0])))].sort((a, b) => a - b);
  const table = {};
  for (const archive of files) {
    const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
    if (!existsSync(join(arena2, name))) continue;
    const file = new TextureFile();
    if (!file.load(new Uint8Array(readFileSync(join(arena2, name))), name, palette)) continue;
    for (let record = 0; record < file.recordCount; record++) {
      const bitmap = file.getDFBitmap(record, 0);
      if (!bitmap?.width) continue;
      const key = `${archive}.${record}`;
      const use = wanted.get(key) ?? null;
      table[key] = [
        ...measurePicture(classicRecordRgba(bitmap, palette), file.getFrameCount(record)),
        use ? [...use].sort().join('+') : '',
      ];
    }
  }
  return table;
}

/** The module's text, its table replaced by `table`'s. */
export function paintTableModule(source, table) {
  const at = /(export const PAINT_TABLE\b[^=]*= Object\.freeze\()[\s\S]*?(\);\n)/;
  if (!at.test(source)) throw new Error(`${MODULE}: no PAINT_TABLE`);
  return source.replace(at, (_, head, tail) => `${head}${JSON.stringify(table)}${tail}`);
}

if (isMain(import.meta.url)) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('set ARENA2_PATH');
  const text = paintTableModule(readFileSync(MODULE, 'utf8'), measurePaintTable(arena2));
  if (process.argv.includes('--write')) writeFileSync(MODULE, text);
  else process.stdout.write(text);
}
