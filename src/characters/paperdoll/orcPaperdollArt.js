// @ts-check
// The Orc's paperdoll art, built from the player's own Redguard files the first time a screen asks for it. Daggerfall has
// no orc heads or body, and its files never ship with this game, so the art cannot be drawn ahead of time. Each Redguard
// skin colour turns to the palette's greens by brightness; each head also takes tusks, a red for a green headband, and
// a hand-read face outline where its hair shares the skin's colours. The table holds where each head's mouth, face and
// headband stand, never a pixel of the art itself.

import { CifRciFile } from '../../formats/cifRciFile.js';
import { ImgFile } from '../../formats/imgFile.js';
import { DFPalette, paletteLuma } from '../../formats/dfPalette.js';
import { raceByKey } from '../../systems/races.js';

/** The palette every paperdoll head and body is drawn in. */
const PALETTE_FILE = 'ART_PAL.COL';

/** @param {number} first @param {number} last @returns {number[]} every index from first to last */
const indexRange = (first, last) => Array.from({ length: last - first + 1 }, (_, offset) => first + offset);

/** ART_PAL's tan highlights and its dark red-brown shadows: skin colours, but also a beard's and a lip's. */
const TAN = new Set(indexRange(64, 79));
const SHADOW = new Set(indexRange(240, 254));
/** Every colour a Redguard's skin is drawn in: the flesh ramp, tan, reddish brown, warm brown and the shadows. */
const SKIN = new Set([...indexRange(32, 47), ...TAN, ...indexRange(176, 191), ...indexRange(208, 215), ...SHADOW]);
/** Pinks are lips and blush, but also purple headbands, so they turn green only where face surrounds them. */
const PINK = new Set(indexRange(48, 63));
const LIPS = new Set([...PINK, ...SHADOW]);
/** A vampire's red eyes and blood are drawn in the reds a living face's shadows use, so on a vampire they stay red. */
const BLOOD = new Set(indexRange(240, 251));
const EYE_WHITE = new Set(indexRange(112, 127));
/** An iris beside an eye white: it keeps its colour, so the eye still reads. */
const DARK = new Set([...SHADOW, ...indexRange(216, 223)]);
/** The orc hide: the palette's green block, the one Gortwog's own face uses. */
const GREENS = indexRange(160, 173);
/** Redguard skin runs darker than Gortwog's hide, so each colour is matched to a green this much brighter. */
const LIGHTEN = 18;
/** A headband green turns one of these reds, so it stands off the green skin. */
const REDS = indexRange(237, 247);
const HEADBAND_GREEN = new Set([...indexRange(192, 207), 172, 159]);
/** The tusk's colours: a cream tip, its body and root, and the outward flare at a man's root. */
const TUSK = Object.freeze({ tip: 64, body: 65, root: 66, flare: 67 });
/** A pink pixel with face on this many of its 8 sides is blush. */
const BLUSH_NEIGHBOURS = 5;
/** How far from a fill start the nearest skin pixel is looked for, so a start on a lip or a shadow still finds the face. */
const START_SEARCH_RADIUS = 4;

/**
 * Each Redguard head file's orc heads by record, and its tusks' height. A head names its record's `size` (a head of
 * another size is left as it is), its two `tusks` columns and the `lipRow` they stand on. Where hair shares the skin's
 * colours, `faceRows` span the face in place of a fill; `fillStarts` add starts for skin a headband cuts off. From
 * `beardFromRow` down, tan and shadow stay a beard. The fill never takes `keepBox` (a red headband in the shadow reds).
 * `headbandBoxes` hold a green headband and its beads, turned red. A `vampire` keeps its blood and its own tuskHeight.
 * @type {Readonly<Record<string, OrcHeadFile>>}
 */
const ORC_HEADS = Object.freeze({
  'FACE01I0.CIF': {
    tuskHeight: 3,
    heads: [
      { size: [19, 26], tusks: [6, 12], lipRow: 20, fillStarts: [[9, 22]] },
      {
        size: [20, 27],
        tusks: [7, 13],
        lipRow: 21,
        faceRows: [
          [5, 6, 4, 15],
          [7, 10, 3, 16],
          [11, 16, 0, 19],
          [17, 17, 1, 18],
          [18, 26, 0, 19],
        ],
      },
      { size: [28, 30], tusks: [11, 17], lipRow: 23 },
      { size: [29, 28], tusks: [11, 16], lipRow: 21, beardFromRow: 19, fillStarts: [[13, 21]] },
      { size: [30, 29], tusks: [12, 17], lipRow: 25, keepBox: [0, 8, 0, 29] },
      { size: [31, 27], tusks: [12, 18], lipRow: 21, fillStarts: [[15, 20]] },
      { size: [24, 27], tusks: [8, 14], lipRow: 21 },
      { size: [33, 27], tusks: [14, 20], lipRow: 22 },
      { size: [30, 27], tusks: [12, 18], lipRow: 19, fillStarts: [[15, 19]] },
      { size: [31, 25], tusks: [12, 18], lipRow: 20 },
    ],
  },
  'FACE11I0.CIF': {
    tuskHeight: 2,
    heads: [
      {
        size: [22, 36],
        tusks: [6, 11],
        lipRow: 25,
        faceRows: [
          [10, 10, 4, 11],
          [11, 11, 3, 15],
          [12, 12, 2, 15],
          [13, 15, 1, 15],
          [16, 17, 1, 16],
          [18, 23, 1, 15],
          [24, 24, 1, 14],
          [25, 25, 2, 14],
          [26, 26, 3, 13],
          [27, 27, 4, 12],
          [28, 28, 5, 11],
          [29, 29, 6, 10],
        ],
      },
      { size: [27, 28], tusks: [10, 15], lipRow: 23, fillStarts: [[12, 9]] },
      { size: [29, 26], tusks: [11, 16], lipRow: 22 },
      {
        size: [30, 28],
        tusks: [11, 16],
        lipRow: 23,
        faceRows: [
          [6, 6, 11, 15],
          [7, 7, 10, 16],
          [8, 8, 9, 17],
          [9, 10, 8, 19],
          [11, 21, 7, 22],
          [22, 22, 8, 21],
          [23, 23, 9, 21],
          [24, 24, 10, 20],
          [25, 25, 11, 19],
          [26, 26, 12, 17],
          [27, 27, 13, 15],
        ],
      },
      { size: [25, 36], tusks: [9, 14], lipRow: 21 },
      { size: [34, 30], tusks: [14, 19], lipRow: 23 },
      { size: [27, 25], tusks: [9, 14], lipRow: 22 },
      {
        size: [32, 28],
        tusks: [12, 17],
        lipRow: 22,
        headbandBoxes: [
          [4, 7, 5, 21],
          [18, 20, 7, 24],
        ],
        faceRows: [
          [8, 8, 9, 20],
          [9, 9, 9, 22],
          [10, 19, 7, 23],
          [20, 20, 8, 23],
          [21, 21, 9, 22],
          [22, 22, 10, 21],
          [23, 23, 10, 20],
          [24, 24, 12, 18],
          [25, 25, 13, 17],
        ],
      },
      {
        size: [25, 34],
        tusks: [9, 14],
        lipRow: 22,
        headbandBoxes: [[8, 9, 6, 19]],
        fillStarts: [
          [10, 7],
          [13, 7],
        ],
      },
      { size: [27, 26], tusks: [10, 15], lipRow: 22 },
    ],
  },
  'VAMP00I0.CIF': {
    tuskHeight: 3,
    heads: {
      1: {
        size: [24, 36],
        tusks: [7, 14],
        lipRow: 26,
        tuskHeight: 2,
        vampire: true,
        faceRows: [
          [11, 15, 0, 2],
          [11, 16, 20, 22],
          [12, 15, 3, 19],
          [16, 24, 3, 17],
          [25, 25, 4, 16],
          [26, 26, 5, 15],
          [27, 27, 6, 14],
          [28, 28, 7, 13],
          [29, 29, 8, 12],
        ],
      },
      9: {
        size: [27, 30],
        tusks: [11, 16],
        lipRow: 24,
        vampire: true,
        fillStarts: [
          [0, 5],
          [25, 5],
        ],
      },
    },
  },
});

/**
 * @typedef {[number, number, number, number]} RowBox  first row, last row, first column, last column
 * @typedef {{ size: [number, number], tusks: [number, number], lipRow: number, faceRows?: RowBox[],
 *   fillStarts?: Array<[number, number]>, beardFromRow?: number, keepBox?: RowBox, headbandBoxes?: RowBox[],
 *   vampire?: boolean, tuskHeight?: number }} OrcHead
 * @typedef {{ tuskHeight: number, heads: Readonly<Record<number, OrcHead>> }} OrcHeadFile
 */

/** Each orc art file the race table names, by the Redguard file it is made from. */
const ORC_ART_SOURCES = (() => {
  const orc = raceByKey('Orc');
  const redguard = raceByKey('Redguard');
  if (!orc || !redguard) throw new Error('orcPaperdollArt: the race table has no Orc or no Redguard');
  return new Map([
    [orc.headsMale, redguard.headsMale],
    [orc.headsFemale, redguard.headsFemale],
    [orc.vampireHeads, redguard.vampireHeads],
    ...orc.bodyMale.map((name, layer) => /** @type {[string, string]} */ ([name, redguard.bodyMale[layer]])),
    ...orc.bodyFemale.map((name, layer) => /** @type {[string, string]} */ ([name, redguard.bodyFemale[layer]])),
  ]);
})();

/**
 * Whether a file name is one of the Orc's built art files.
 * @param {string} name @returns {boolean}
 */
export const isOrcArtFile = (name) => ORC_ART_SOURCES.has(String(name).toUpperCase());

/**
 * The colour matchers for one palette: a colour's green by brightness, and the red nearest a wanted brightness.
 * @param {DFPalette} palette
 */
function colourMatchers(palette) {
  const lumaOf = (/** @type {number} */ index) => paletteLuma(palette, index);
  const nearestByLuma = (/** @type {number} */ wanted, /** @type {number[]} */ candidates) =>
    candidates.reduce((best, candidate) =>
      Math.abs(lumaOf(candidate) - wanted) < Math.abs(lumaOf(best) - wanted) ? candidate : best,
    );
  const greens = new Map();
  const greenOf = (/** @type {number} */ index) => {
    if (!greens.has(index)) greens.set(index, nearestByLuma(lumaOf(index) + LIGHTEN, GREENS));
    return greens.get(index);
  };
  return { lumaOf, greenOf, redNear: (/** @type {number} */ wanted) => nearestByLuma(wanted, REDS) };
}

/**
 * The face of one head as a mask (1 = face): a fill over skin colours from the middle of the face, or the head's own
 * spans; without the irises and the kept box, and with the lips between the tusks and the blush it surrounds.
 * @param {{ width: number, height: number, data: Uint8Array }} bitmap @param {OrcHead} head
 * @returns {Uint8Array}
 */
function faceMask(bitmap, head) {
  const { width, height, data } = bitmap;
  const inside = (/** @type {number} */ x, /** @type {number} */ y) => x >= 0 && y >= 0 && x < width && y < height;
  const at = (/** @type {number} */ x, /** @type {number} */ y) => (inside(x, y) ? data[y * width + x] : 0);
  const isSkin = (/** @type {number} */ x, /** @type {number} */ y) => {
    const index = at(x, y);
    if (!SKIN.has(index) || (head.vampire && BLOOD.has(index))) return false;
    const inBeard = head.beardFromRow !== undefined && y >= head.beardFromRow && (TAN.has(index) || SHADOW.has(index));
    return !inBeard;
  };
  const face = new Uint8Array(width * height);
  if (head.faceRows) {
    for (const [firstRow, lastRow, firstColumn, lastColumn] of head.faceRows)
      for (let y = firstRow; y <= lastRow; y++)
        for (let x = firstColumn; x <= lastColumn; x++) if (isSkin(x, y)) face[y * width + x] = 1;
  } else {
    const middle = Math.round((head.tusks[0] + head.tusks[1]) / 2);
    const pending = [];
    for (const [startX, startY] of [[middle, head.lipRow - 4], ...(head.fillStarts ?? [])]) {
      const found = nearestSkin(startX, startY, isSkin);
      if (found) pending.push(found);
    }
    while (pending.length) {
      const [x, y] = /** @type {[number, number]} */ (pending.pop());
      if (face[y * width + x] || !isSkin(x, y)) continue;
      face[y * width + x] = 1;
      for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (dx || dy) pending.push([x + dx, y + dy]);
    }
  }
  // a vampire's eyes are red, with no whites: its greys are fangs
  for (let y = 0; y < height && !head.vampire; y++)
    for (let x = 0; x < width; x++)
      if (EYE_WHITE.has(at(x, y)))
        for (const step of [1, 2]) if (DARK.has(at(x + step, y))) face[y * width + x + step] = 0;
  if (head.keepBox) {
    const [firstRow, lastRow, firstColumn, lastColumn] = head.keepBox;
    for (let y = firstRow; y <= lastRow; y++)
      for (let x = firstColumn; x <= lastColumn; x++) if (inside(x, y)) face[y * width + x] = 0;
  }
  for (let y = head.lipRow - 2; y <= head.lipRow; y++)
    for (let x = head.tusks[0] - 1; x <= head.tusks[1] + 1; x++)
      if (LIPS.has(at(x, y)) && !(head.vampire && BLOOD.has(at(x, y)))) face[y * width + x] = 1;
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      if (!PINK.has(at(x, y)) || face[y * width + x]) continue;
      let faceAround = 0;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++)
          if ((dx || dy) && inside(x + dx, y + dy) && face[(y + dy) * width + x + dx]) faceAround++;
      if (faceAround >= BLUSH_NEIGHBOURS) face[y * width + x] = 1;
    }
  return face;
}

/**
 * The nearest skin pixel to a fill start, searching outward square by square, or null.
 * @param {number} startX @param {number} startY @param {(x: number, y: number) => boolean} isSkin
 * @returns {[number, number] | null}
 */
function nearestSkin(startX, startY, isSkin) {
  for (let radius = 0; radius <= START_SEARCH_RADIUS; radius++)
    for (let dy = -radius; dy <= radius; dy++)
      for (let dx = -radius; dx <= radius; dx++)
        if (isSkin(startX + dx, startY + dy)) return [startX + dx, startY + dy];
  return null;
}

/**
 * One Redguard head made orc: the face green, a green headband red, and the tusks. Answers new pixels.
 * @param {{ width: number, height: number, data: Uint8Array }} bitmap @param {OrcHead} head @param {number} tuskHeight
 * @param {ReturnType<typeof colourMatchers>} colours
 * @returns {Uint8Array}
 */
export function orcHeadPixels(bitmap, head, tuskHeight, colours) {
  const { width, height, data } = bitmap;
  const face = faceMask(bitmap, head);
  const out = Uint8Array.from(data, (index, at) => (face[at] ? colours.greenOf(index) : index));
  if (head.headbandBoxes) redHeadband(bitmap, out, colours, head.headbandBoxes);
  const put = (/** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ index) => {
    if (x >= 0 && y >= 0 && x < width && y < height && out[y * width + x]) out[y * width + x] = index;
  };
  head.tusks.forEach((column, side) => {
    const top = head.lipRow - (tuskHeight - 1);
    put(column, top, TUSK.tip);
    for (let y = top + 1; y < head.lipRow; y++) put(column, y, TUSK.body);
    put(column, head.lipRow, TUSK.root);
    // the root flares outward, so a man's tusk reads as leaning in
    if (tuskHeight >= 3) put(column + (side === 0 ? -1 : 1), head.lipRow, TUSK.flare);
  });
  return out;
}

/**
 * A green headband's pixels turned red, brightest green to brightest red, over all its boxes at once so a band and its
 * beads keep one scale.
 * @param {{ width: number, data: Uint8Array }} bitmap @param {Uint8Array} out @param {ReturnType<typeof colourMatchers>} colours
 * @param {RowBox[]} boxes
 */
function redHeadband(bitmap, out, colours, boxes) {
  const band = [];
  for (const [firstRow, lastRow, firstColumn, lastColumn] of boxes)
    for (let y = firstRow; y <= lastRow; y++)
      for (let x = firstColumn; x <= lastColumn; x++)
        if (HEADBAND_GREEN.has(bitmap.data[y * bitmap.width + x])) band.push(y * bitmap.width + x);
  if (!band.length) return;
  const lumas = band.map((at) => colours.lumaOf(bitmap.data[at]));
  const darkest = Math.min(...lumas);
  const spread = Math.max(...lumas) - darkest || 1;
  const darkRed = colours.lumaOf(REDS[REDS.length - 1]);
  const brightRed = colours.lumaOf(REDS[0]);
  band.forEach((at, k) => {
    out[at] = colours.redNear(darkRed + ((lumas[k] - darkest) / spread) * (brightRed - darkRed));
  });
}

/**
 * A Redguard body made orc: every skin colour its green.
 * @param {Uint8Array} pixels @param {ReturnType<typeof colourMatchers>} colours @returns {Uint8Array}
 */
export function orcBodyPixels(pixels, colours) {
  return Uint8Array.from(pixels, (index) => (SKIN.has(index) ? colours.greenOf(index) : index));
}

/**
 * Build one of the Orc's art files from the Redguard file it is made from: the same file, its pixels recoloured in
 * place. A head of a size the table does not know (a replaced file) stays the Redguard's.
 * @param {string} name an orc art file (isOrcArtFile)
 * @param {(name: string) => Promise<Uint8Array>} readFile the player's own files
 * @returns {Promise<Uint8Array>}
 */
export async function buildOrcArtFile(name, readFile) {
  const fileName = String(name).toUpperCase();
  const source = ORC_ART_SOURCES.get(fileName);
  if (!source) throw new Error(`${name}: not one of the Orc's art files`);
  const [sourceBytes, paletteBytes] = await Promise.all([readFile(source), readFile(PALETTE_FILE)]);
  const palette = new DFPalette();
  palette.load(paletteBytes, PALETTE_FILE);
  const colours = colourMatchers(palette);
  const out = Uint8Array.from(sourceBytes);
  if (fileName.endsWith('.CIF')) {
    const heads = new CifRciFile();
    heads.load(sourceBytes, source);
    const table = ORC_HEADS[source];
    for (let record = 0; record < heads.recordCount; record++) {
      const head = table?.heads[record];
      const bitmap = heads.getDFBitmap(record, 0);
      const position = heads.getPixelDataPosition(record);
      if (!head || position < 0 || bitmap.width !== head.size[0] || bitmap.height !== head.size[1]) continue;
      out.set(orcHeadPixels(bitmap, head, head.tuskHeight ?? table.tuskHeight, colours), position);
    }
  } else {
    const body = new ImgFile();
    body.load(sourceBytes, source);
    out.set(orcBodyPixels(body.getDFBitmap().data, colours), body.pixelDataPosition);
  }
  return out;
}
