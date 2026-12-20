// @ts-check
// The scrolls' pictures: Daggerfall's rolled parchment, its paper repainted green for the Profession Scroll and red for
// the Mastery Scroll, its band gold. Each is built from the player's own record when first asked and snapped back to the
// player's palette, so it reads as Daggerfall's art and nothing of Daggerfall's ships. Each is a stand-in under
// SCROLL_ARCHIVE, so every door that draws an item's picture draws it.
import { paintFamilies } from '../systems/naval/shipLivery.js';
import { dfLook, dfLookPaletteRgb, lookSeed } from './dfLook.js';

/** The scrolls' archive (world/eliteGates/pseudoArchives.js registers it). */
export const SCROLL_ARCHIVE = 38371;
/** Each scroll's record under SCROLL_ARCHIVE. */
export const SCROLL_ART = Object.freeze({ profession: 0, mastery: 1 });
/** The classic picture both are drawn from: TEXTURE.209 record 5, a rolled parchment tied with a band. */
export const SCROLL_SOURCE = Object.freeze({ archive: 209, record: 5 });

/** The palette indices the parchment's paper is drawn in. */
export const SCROLL_PAPER_INDICES = Object.freeze([33, 40, 43, 44, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77]);
/** The palette indices its band is drawn in. */
export const SCROLL_BAND_INDICES = Object.freeze([247, 248, 249]);
/** The paper's middle tone: a paper texel this light takes its paint as it stands, a darker one darker. */
const PAPER_BASE_INDEX = 70;
/** The band's middle tone. */
const BAND_BASE_INDEX = 249;
/** The band's paint on both scrolls: gold, so the two read as one family of goods. */
const BAND_PAINT = Object.freeze([205, 128, 40]);
/** Each scroll's paper paint: a moss green and an oxblood red, each the hue of a ramp the palette holds. */
export const SCROLL_PAPER_PAINTS = Object.freeze({
  profession: Object.freeze([104, 142, 70]),
  mastery: Object.freeze([158, 76, 70]),
});

/**
 * The parchment repainted as one scroll: its paper and band families painted at their own lightness, then snapped to
 * the palette with no added grain (the record carries its own). Pure: answers a new picture, the source untouched.
 * @param {{ width: number, height: number, data: Uint8Array }} source - the classic record, top-down RGBA
 * @param {'profession' | 'mastery'} kind
 * @param {Uint8Array} paletteRgb - the palette's 256 colours, flat
 */
export function paintScroll(source, kind, paletteRgb) {
  const colourOf = (/** @type {number} */ index) => [paletteRgb[index * 3], paletteRgb[index * 3 + 1], paletteRgb[index * 3 + 2]];
  const everyColour = Array.from({ length: 255 }, (_, offset) => colourOf(offset + 1));
  const { picture } = paintFamilies(source, everyColour, [
    {
      members: SCROLL_PAPER_INDICES.map(colourOf),
      base: colourOf(PAPER_BASE_INDEX),
      paint: SCROLL_PAPER_PAINTS[kind],
    },
    { members: SCROLL_BAND_INDICES.map(colourOf), base: colourOf(BAND_BASE_INDEX), paint: BAND_PAINT },
  ]);
  return dfLook(picture, lookSeed(SCROLL_ARCHIVE, SCROLL_ART[kind]), { grain: 0 });
}

let isRegistered = false;
/**
 * Puts both pictures on the texture door, once, each built from the player's record when first asked. Without a
 * palette (a reader outside a game) the parchment stands as it is.
 * @param {(entries: any[]) => number} addVendorTextures
 * @returns {number} how many registered
 */
export function registerScrollArt(addVendorTextures) {
  if (isRegistered || typeof addVendorTextures !== 'function') return 0;
  isRegistered = true;
  const kinds = /** @type {Array<'profession' | 'mastery'>} */ (Object.keys(SCROLL_ART));
  return addVendorTextures(
    kinds.map((kind) => ({
      archive: SCROLL_ARCHIVE,
      record: SCROLL_ART[kind],
      frame: 0,
      standIn: true,
      fileName: `scroll-${kind}-${SCROLL_ARCHIVE}_${SCROLL_ART[kind]}`,
      build: async (/** @type {any} */ context) => {
        const source = await context.classicRgba(SCROLL_SOURCE.archive, SCROLL_SOURCE.record);
        const paletteRgb = dfLookPaletteRgb();
        if (!source?.width || !paletteRgb) return source ?? null;
        return paintScroll(source, kind, paletteRgb);
      },
    })),
  );
}
/** Test seam: unregistered. */
export function _resetScrollArt() {
  isRegistered = false;
}
