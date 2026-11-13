// @ts-check
// The Witches' Festival's own pictures. Daggerfall has no gourd, no straw man and no cake; the festival brings them, the
// item forge's renders of models of its own (tools/sprite-forge/items/trinkets.py), shaded to stand beside the game's
// candles and skulls. Nothing is read from the player's data.
//
// One archive, FESTIVAL_ARCHIVE (world/eliteGates/pseudoArchives.js registers it), a record each picture (FESTIVAL_ART):
// the Soul Cake's and the Hearth Offering's item pictures, the offering at a door (the owner's PNG, OFFERING_ART), and
// the towns' turnip lantern, straw effigy and ward-staff (world/witchesDecor.js stands them). Each reaches every door a
// picture does as a stand-in of its archive (systems/textureReplacement.js addVendorTextures), so an item list and a
// billboard batch ask `getTexture(archive)` as they ask any of Daggerfall's. Not a DFU member.
import { image, putTexel, ramp, paletteOf, quantize } from './superDungeon/sdPixelKit.js';
import { APP_ROOT } from '../systems/appRoot.js';
import { forgeStandIn, fetchForgeRender } from '../systems/studioArt/forgeRender.js';
/** The festival's archive: a block of nine, its records the pictures below (the rest held). */
export const FESTIVAL_ARCHIVE = 38291;
/** Each picture's record. */
export const FESTIVAL_ART = Object.freeze({
  cake: 0,
  offeringIcon: 1,
  offering: 2,
  turnip: 3,
  effigy: 4,
  wardStaff: 5,
});

// ── the ramps, darkest first ────────────────────────────────────────────────────────────────────────────────────────────
const OUTLINE = Object.freeze([18, 12, 8]);

/** @typedef {{ hit: (x: number, y: number) => boolean, ramp: ReadonlyArray<ReadonlyArray<number>>, light?: (x: number, y: number) => number, flat?: number[] }} Layer */

/** An ellipse's test, centre (cx, cy), radii (rx, ry) - in texel centres. */
const ellipse =
  (/** @type {number} */ cx, /** @type {number} */ cy, /** @type {number} */ rx, /** @type {number} */ ry) =>
  (/** @type {number} */ x, /** @type {number} */ y) =>
    ((x + 0.5 - cx) / rx) ** 2 + ((y + 0.5 - cy) / ry) ** 2 <= 1;
const rect =
  (/** @type {number} */ x0, /** @type {number} */ y0, /** @type {number} */ x1, /** @type {number} */ y1) =>
  (/** @type {number} */ x, /** @type {number} */ y) =>
    x >= x0 && x < x1 && y >= y0 && y < y1;
const and =
  (/** @type {Function} */ a, /** @type {Function} */ b) => (/** @type {number} */ x, /** @type {number} */ y) =>
    a(x, y) && b(x, y);
const not = (/** @type {Function} */ a) => (/** @type {number} */ x, /** @type {number} */ y) => !a(x, y);
/** The light from the top-left, over a shape's own box: 1 at its top-left, 0 at its bottom-right. */
const litOver =
  (/** @type {number} */ x0, /** @type {number} */ y0, /** @type {number} */ w, /** @type {number} */ h, k = 1) =>
  (/** @type {number} */ x, /** @type {number} */ y) =>
    Math.max(0, Math.min(1, 1 - (((x - x0) / w) * 0.45 + ((y - y0) / h) * 0.55) * k));

/**
 * PAINT a picture of `w` x `h` from its layers, lowest first (a later layer over an earlier one): each texel its top
 * layer's ramp at the layer's light through the dither (or its flat colour), a one-texel outline round everything, the
 * rest clear; every opaque texel in the layers' colours. Pure: the same pixels every call. `{ width, height, colors }`.
 * @param {number} w @param {number} h @param {Layer[]} layers
 */
export function paintLayers(w, h, layers) {
  const img = image(w, h);
  /** @type {(Layer|null)[]} */
  const top = new Array(w * h).fill(null);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) for (const L of layers) if (L.hit(x, y)) top[y * w + x] = L;
  const solid = (/** @type {number} */ x, /** @type {number} */ y) =>
    x >= 0 && y >= 0 && x < w && y < h && top[y * w + x] != null;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const L = top[y * w + x];
      if (!L) continue;
      putTexel(img, x, y, L.flat ? [...L.flat] : ramp(L.ramp, L.light ? L.light(x, y) : 0.6, x, y));
    }
  }
  const outline = [];
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++)
      if (!solid(x, y) && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1)))
        outline.push([x, y]);
  for (const [x, y] of outline) putTexel(img, x, y, [...OUTLINE]);
  const palette = paletteOf(
    ...new Set(layers.map((L) => L.ramp)),
    [OUTLINE],
    ...layers.filter((L) => L.flat).map((L) => [L.flat]),
  );
  quantize(img, palette);
  // quantize forces every texel's colour, the clear ones' too - their alpha it leaves at 0, so clear them whole again
  const lined = new Set(outline.map(([x, y]) => y * w + x));
  for (let i = 0; i < w * h; i++) if (!top[i] && !lined.has(i)) img.colors.fill(0, i * 4, i * 4 + 4);
  return img;
}

/** The Hearth Offering as it stands at a door, the owner's own picture: a carved pumpkin on a stool under a lantern on a
 *  crook, 43 x 101, its pixels unchanged (public/art). `scale` is TextureFile.getScale's (rmbFlats scaledBillboardSize, 256ths): -85 stands it 29 x 68 texels, 0.73 m by
 *  1.7 m, the seat at the painted stool's 0.55 m. `lanternY` is the lantern's glow, in texels from the top. */
export const OFFERING_ART = Object.freeze({
  file: 'art/hearth-offering.png',
  width: 43,
  height: 101,
  scale: Object.freeze({ width: -85, height: -85 }),
  lanternY: 23,
});

/** The offering's PNG as a texture-door picture: fetched off the site root, decoded by `decode`, its scale carried. */
async function offeringPicture(
  /** @type {(b: Uint8Array) => Promise<{width: number, height: number, data: Uint8Array}>} */ decode,
  fetchBytes = fetchArt,
) {
  const img = await decode(
    await fetchBytes(new URL(OFFERING_ART.file, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href),
  );
  return { width: img.width, height: img.height, data: img.data, scale: { ...OFFERING_ART.scale } };
}
async function fetchArt(/** @type {string} */ url) {
  const r = await fetch(url);
  if (!r.ok) throw new Error(`[festival] ${url}: ${r.status}`);
  return new Uint8Array(await r.arrayBuffer());
}

/** The forge's renders, by their record: each one's path under the studio. */
export const FESTIVAL_PICTURES = Object.freeze({
  [FESTIVAL_ART.cake]: 'forge/festival/38291_0-0.png',
  [FESTIVAL_ART.offeringIcon]: 'forge/festival/38291_1-0.png',
  [FESTIVAL_ART.turnip]: 'forge/festival/38291_3-0.png',
  [FESTIVAL_ART.effigy]: 'forge/festival/38291_4-0.png',
  [FESTIVAL_ART.wardStaff]: 'forge/festival/38291_5-0.png',
});

/** The pictures on the texture door, once: the forge's renders, each a stand-in of the festival's archive that fetches
 *  its render when first asked, and the offering's PNG. `addVendorTextures` and `decode` are textureReplacement.js's;
 *  `fetchBytes` fetches the offering's PNG by its address and `fetchRender` a render by its path (a test serves both from
 *  the tree). Answers how many registered.
 *  @param {(entries: any[]) => number} addVendorTextures @param {(b: Uint8Array) => Promise<any>} [decode]
 *  @param {(url: string) => Promise<Uint8Array>} [fetchBytes] @param {(path: string) => Promise<Uint8Array>} [fetchRender] */
let _registered = false;
export function registerFestivalArt(addVendorTextures, decode, fetchBytes, fetchRender = fetchForgeRender) {
  if (_registered || typeof addVendorTextures !== 'function') return 0;
  _registered = true;
  const rendered = Object.entries(FESTIVAL_PICTURES).map(([record, path]) =>
    forgeStandIn({ archive: FESTIVAL_ARCHIVE, record: Number(record), path, fetchBytes: fetchRender }),
  );
  const offering =
    typeof decode === 'function'
      ? [{ archive: FESTIVAL_ARCHIVE, record: FESTIVAL_ART.offering, frame: 0, standIn: true,
        fileName: `witches-festival-${FESTIVAL_ARCHIVE}_${FESTIVAL_ART.offering}`, build: () => offeringPicture(decode, fetchBytes) }]
      : [];
  return addVendorTextures([...rendered, ...offering]);
}
/** Test seam: unregistered. */
export function _resetFestivalArt() {
  _registered = false;
}
