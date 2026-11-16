// @ts-check
// THE PAINTER: DFO Online's own pictures for the forged world - every wall, roof, floor, ceiling, door, window, cloth and
// fitting the Prop Forge, the Building Forge and the Room Kit wear, and each climate's and season's turn of them -
// painted in code from a few numbers measured off each classic picture (paintTable.js: its size, its four main colours,
// how its light runs in rows or columns and at what period, its grain, its see-through share, its use). A picture's
// style is its use's and its set's (a castle's wall is masonry, a farm's planks, a roof shingles or thatch), its colours
// the measured four on a dithered ramp, the capitals' painting laws (capitalModels.js CAPITAL_PAINT) its kit. Never a
// texel of the classic picture.
import { PAINT_TABLE } from './paintTable.js';
import { CAPITAL_PAINT } from '../capitalModels.js';
import { getClimateTextureInfo, CLIMATE_SET_NAMES, isExteriorWindow } from '../climateSwaps.js';
import { interiorWindowOf } from '../interior/interiorGlass.js';
import { addVendorTextures } from '../../systems/textureReplacement.js';

const { rng, noise, ramp, masonry, shingles, cells, grain01 } = CAPITAL_PAINT;

/** The 4 x 4 ordered dither's thresholds, the capitals' own. */
const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/** A picture's numbers, by name. @param {any[]} row */
export function measureOf(row) {
  const [width, height, frames, clear, rows, columns, rowPeriod, columnPeriod, grain, ...rest] = row;
  const colours = [0, 1, 2, 3].map((k) => ({ rgb: rest.slice(k * 4, k * 4 + 3), weight: rest[k * 4 + 3] }));
  const uses = String(rest[16] ?? '')
    .split('+')
    .filter(Boolean);
  return { width, height, frames, clear, rows, columns, rowPeriod, columnPeriod, grain, colours, uses };
}

/** The style a picture is painted in: its use first, then its set, then how its light runs. */
export function styleOf(archive, record, measure) {
  const set = CLIMATE_SET_NAMES[getClimateTextureInfo(archive).textureSet] ?? '';
  const uses = new Set(measure.uses);
  const banded = measure.rows + measure.columns;
  if (archive === 0) return 'swatch';
  if (uses.has('window') || isExteriorWindow(archive, record) || interiorWindowOf(archive)?.record === record)
    return 'window';
  if (uses.has('door') && !uses.has('wall') && !uses.has('roof')) return 'door';
  if (uses.has('cloth')) return 'cloth';
  if (uses.has('roof') && !uses.has('wall')) return measure.rows > 20 ? 'shingles' : 'thatch';
  if (uses.has('floor') && !uses.has('wall'))
    return banded < 25 ? 'flagstones' : Math.abs(measure.rows - measure.columns) > 20 ? 'planks' : 'tiles';
  if (uses.has('ceiling') && !uses.has('wall')) return banded < 20 ? 'plaster' : 'planks';
  if (archive % 100 === 67) return 'planks';
  if (/Paintings/.test(set)) return 'painting';
  if (/Castle|CityWalls|Ruins|Temple|MagesGuild|Crypt|Dungeons|Sewer|Mines|Caves/.test(set))
    return banded > 15 ? 'masonry' : 'rubble';
  if (/Roofs/.test(set)) return measure.rows > 20 ? 'shingles' : 'thatch';
  if (measure.clear > 5) return 'lattice';
  if (banded < 12) return measure.grain > 9 ? 'rubble' : 'plaster';
  if (measure.columns > measure.rows * 1.6) return 'boards';
  if (measure.rows > measure.columns * 1.6) return measure.rowPeriod && measure.rowPeriod <= 18 ? 'masonry' : 'planks';
  return 'tiles';
}

/** The picture's ramp: its four colours, dark to light, each held for its weight. */
function rampOf(measure, shades = 28) {
  const stops = measure.colours.filter((colour) => colour.weight > 0).map((colour) => colour.rgb);
  if (!stops.length) stops.push([110, 110, 110]);
  if (stops.length < 2) stops.push(stops[0].map((value) => Math.min(255, value + 40)));
  return ramp(stops, shades);
}

/** The period a pattern repeats at along a side of `side` texels: the measured one where it divides the side, else the
 *  nearest divisor of it within [lo, hi]. */
function periodFor(measured, side, lo, hi) {
  const divisors = Array.from({ length: side }, (_, k) => k + 1).filter((k) => side % k === 0 && k >= lo && k <= hi);
  if (!divisors.length) return Math.max(lo, Math.min(hi, side));
  return divisors.reduce((best, k) =>
    Math.abs(k - (measured || (lo + hi) / 2)) < Math.abs(best - (measured || (lo + hi) / 2)) ? k : best,
  );
}

/** A tone law for each style: (x, y) -> [0, 1] (0 the ramp's dark end), tiling across the picture's own size. The
 *  capitals' laws tile at 64 texels: a narrower picture reads them stretched to its side, so it tiles too. */
function toneOf(style, measure, seed) {
  const { width, height } = measure;
  const across = (x) => (width < 64 ? Math.floor((x * 64) / width) : x % 64),
    down = (y) => (height < 64 ? Math.floor((y * 64) / height) : y % 64);
  const mot = noise(seed + 11, 8, width);
  const random = rng(seed);
  switch (style) {
    case 'masonry': {
      const rows = periodFor(measure.rowPeriod, height, 6, 24);
      const stones = masonry(seed, { rows: [rows - 2, rows + 2], stones: [Math.max(8, rows), Math.max(12, rows * 2)] });
      return (x, y) => stones.tone(across(x), down(y));
    }
    case 'rubble': {
      const at = cells(seed, 14);
      return (x, y) => {
        const cell = at(across(x), down(y));
        return cell.edge < 1.2
          ? 0.08
          : 0.35 + cell.p[2] * 0.4 + (mot(x, y) - 0.5) * 0.25 - Math.min(0.2, cell.d * 0.012);
      };
    }
    case 'shingles': {
      const tone = shingles(seed, { h: periodFor(measure.rowPeriod, 64, 6, 16) });
      return (x, y) => tone(across(x), down(y));
    }
    case 'thatch':
      return (x, y) => {
        const streak = grain01(seed, x, Math.floor(y / 3)) * 0.5 + grain01(seed + 1, Math.floor(x / 2), y) * 0.3;
        return 0.2 + streak * 0.7 + (mot(x, y) - 0.5) * 0.2 - (y % 16 < 2 ? 0.18 : 0);
      };
    case 'planks':
    case 'boards': {
      // Boards across the picture (planks run along x, boards along y), each its own shade, a seam dark, a grain.
      const along = style === 'planks';
      const side = along ? height : width;
      const board = periodFor(along ? measure.rowPeriod : measure.columnPeriod, side, 6, 32);
      const shades = Array.from({ length: Math.ceil(side / board) }, () => 0.35 + random() * 0.35);
      return (x, y) => {
        const across = along ? y : x,
          length = along ? x : y;
        const k = Math.floor(across / board),
          inBoard = across % board;
        if (inBoard === 0) return 0.06;
        const fibre = Math.sin((length + grain01(seed + k, k, 0) * 40) * 0.35 + inBoard * 0.9) * 0.06;
        const knot =
          grain01(seed + 7, Math.floor(length / 9), k) < 0.04 && Math.abs(inBoard - board / 2) < 2 ? -0.22 : 0;
        return (
          shades[k] +
          fibre +
          knot +
          (mot(x, y) - 0.5) * 0.12 +
          (inBoard === 1 ? 0.1 : 0) -
          (inBoard === board - 1 ? 0.1 : 0)
        );
      };
    }
    case 'tiles': {
      const tile = periodFor(measure.rowPeriod || measure.columnPeriod, Math.min(width, height), 8, 32);
      return (x, y) => {
        const inTileX = x % tile,
          inTileY = y % tile;
        if (inTileX === 0 || inTileY === 0) return 0.08;
        const k = grain01(seed, Math.floor(x / tile), Math.floor(y / tile));
        return 0.4 + k * 0.3 + (mot(x, y) - 0.5) * 0.12 + (inTileY === 1 || inTileX === 1 ? 0.1 : 0);
      };
    }
    case 'flagstones': {
      const at = cells(seed, 9);
      return (x, y) => {
        const cell = at(across(x), down(y));
        return cell.edge < 1.5 ? 0.1 : 0.4 + cell.p[2] * 0.3 + (mot(x, y) - 0.5) * 0.15;
      };
    }
    case 'plaster':
      return (x, y) => 0.55 + (mot(x, y) - 0.5) * 0.35 + (grain01(seed, x, y) - 0.5) * 0.08;
    case 'cloth':
      return (x, y) => {
        const weave = ((x + y) % 4 < 2 ? 0.06 : -0.06) + (x % 8 === 0 || y % 8 === 0 ? -0.08 : 0);
        const fold = Math.sin((x / width) * Math.PI * 4 + mot(x, y) * 2) * 0.12;
        return 0.55 + weave + fold;
      };
    case 'door':
      return (x, y) => {
        const frame = x < 3 || x >= width - 3 || y < 3;
        if (frame) return 0.25;
        const plank = Math.floor((x - 3) / Math.max(4, Math.floor((width - 6) / 4)));
        const band = Math.abs(y - height * 0.25) < 2 || Math.abs(y - height * 0.75) < 2;
        const seam = (x - 3) % Math.max(4, Math.floor((width - 6) / 4)) === 0;
        const handle = Math.abs(x - width * 0.78) < 2 && Math.abs(y - height * 0.52) < 2;
        return handle
          ? 0.95
          : band
            ? 0.12
            : seam
              ? 0.15
              : 0.45 + grain01(seed, plank, 0) * 0.2 + (mot(x, y) - 0.5) * 0.15;
      };
    case 'window':
      return (x, y) => {
        const { glass, mullion } = windowAt(measure, x, y);
        if (mullion) return 0.2;
        if (glass) return [0.25 + (mot(x, y) - 0.5) * 0.2, 1];
        return 0.5 + (mot(x, y) - 0.5) * 0.25;
      };
    case 'lattice':
      return (x, y) => {
        const bar = x % 8 < 2 || y % 16 < 2;
        return bar ? 0.4 + (mot(x, y) - 0.5) * 0.2 : -1;
      };
    case 'painting':
      return (x, y) => {
        const edge = x < 3 || y < 3 || x >= width - 3 || y >= height - 3;
        if (edge) return 0.15;
        const hill = height * (0.55 + Math.sin(x * 0.12 + seed) * 0.08);
        return y > hill ? 0.3 + (mot(x, y) - 0.5) * 0.3 : 0.7 + (mot(x, y * 2) - 0.5) * 0.2;
      };
    case 'swatch':
      return (x, y) => 0.5 + (grain01(seed, x, y) - 0.5) * 0.08;
    default:
      return (x, y) => 0.5 + (mot(x, y) - 0.5) * 0.4;
  }
}

/** A window's panes: a frame round it, a cross of mullions, glass in the four lights. */
function windowAt(measure, x, y) {
  const { width, height } = measure;
  const x0 = Math.round(width * 0.22),
    x1 = Math.round(width * 0.78),
    y0 = Math.round(height * 0.2),
    y1 = Math.round(height * 0.8);
  const inside = x >= x0 && x < x1 && y >= y0 && y < y1;
  const frame = inside && (x < x0 + 2 || x >= x1 - 2 || y < y0 + 2 || y >= y1 - 2);
  const cross = inside && (Math.abs(x - (x0 + x1) / 2) < 1 || Math.abs(y - (y0 + y1) / 2) < 1);
  return { glass: inside && !frame && !cross, mullion: frame || cross };
}

/** The glass's own colour: the picture's darkest, cooled. */
const glassRamp = (measure) => {
  const dark = measure.colours[0].rgb;
  return ramp(
    [
      [Math.round(dark[0] * 0.5), Math.round(dark[1] * 0.6), Math.min(255, Math.round(dark[2] * 0.9 + 30))],
      [90, 110, 140],
    ],
    16,
  );
};

/**
 * THE PICTURE for a classic `archive`'s `record` (frame `frame`): `{ width, height, data }`, top row first, RGBA - or
 * null where the Painter measured none. Deterministic: every client paints the same texels.
 * @param {number} archive @param {number} record @param {number} [frame]
 */
export function paintPicture(archive, record, frame = 0) {
  const row = PAINT_TABLE[`${archive}.${record}`];
  if (!row) return null;
  const measure = measureOf(row);
  const style = styleOf(archive, record, measure);
  const seed = (archive * 7919 + record * 104729 + frame * 15485863) >>> 0;
  const tone = toneOf(style, measure, seed);
  const shades = rampOf(measure);
  const glass = glassRamp(measure);
  const { width, height } = measure;
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const value = tone(x, y);
      const i = (y * width + x) * 4;
      if (value === -1) continue;
      const [value01, k] = Array.isArray(value) ? value : [value, 0];
      const list = k === 1 ? glass : shades;
      const dither = (BAYER[(y & 3) * 4 + (x & 3)] + 0.5) / 16 - 0.5;
      const grainOf = (grain01(seed, x, y) - 0.5) * 0.12;
      const colour =
        list[
          Math.min(list.length - 1, Math.max(0, Math.floor((value01 + grainOf) * (list.length - 1) + 0.5 + dither)))
        ];
      data[i] = colour[0];
      data[i + 1] = colour[1];
      data[i + 2] = colour[2];
      data[i + 3] = 255;
    }
  return { width, height, data };
}

/** A painted window's glass, as the window light reads a mask: `{ width, height, data }`, top row first, white the glass
 *  - or null for a picture the Painter paints no glass in. @param {number} archive @param {number} record */
export function paintedGlass(archive, record) {
  const row = PAINT_TABLE[`${archive}.${record}`];
  if (!row) return null;
  const measure = measureOf(row);
  if (styleOf(archive, record, measure) !== 'window') return null;
  const { width, height } = measure;
  const data = new Uint8Array(width * height * 4);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++)
      if (windowAt(measure, x, y).glass) data.fill(255, (y * width + x) * 4, (y * width + x) * 4 + 4);
  return { width, height, data };
}

/** A painted window's glass in the window light's own shape - `{ colors, width, height }`, rows bottom-up, white the
 *  glass (getWindowColors32's) - or null. @param {number} archive @param {number} record */
export function paintedGlassMask(archive, record) {
  const glass = paintedGlass(archive, record);
  if (!glass) return null;
  const { width, height, data } = glass;
  const colors = new Uint8ClampedArray(width * height * 4);
  for (let y = 0; y < height; y++)
    colors.set(data.subarray(y * width * 4, (y + 1) * width * 4), (height - 1 - y) * width * 4);
  return { colors, width, height };
}

/** Every archive the Painter paints whole: each of its records measured. */
export const PAINTED_ARCHIVES = Object.freeze(
  [...new Set(Object.keys(PAINT_TABLE).map((key) => Number(key.split('.')[0])))].sort((a, b) => a - b),
);

let _installed = false;
/** Once: every picture the Painter paints, on the texture door's vendor tier - each archive whole, so no TEXTURE file is
 *  read for it - each yielding to the player's own pick and covered by the studio's art (textureReplacement.js). */
export function installPainter() {
  if (_installed) return 0;
  _installed = true;
  const entries = [];
  for (const [key, row] of Object.entries(PAINT_TABLE)) {
    const [archive, record] = key.split('.').map(Number);
    for (let frame = 0; frame < Math.max(1, row[2]); frame++)
      entries.push({
        archive,
        record,
        frame,
        standIn: true,
        yields: true,
        fileName: `painter:${archive}_${record}-${frame}`,
        build: async () => paintPicture(archive, record, frame),
      });
  }
  return addVendorTextures(entries);
}
