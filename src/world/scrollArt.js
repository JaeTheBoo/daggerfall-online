// @ts-check
// The scrolls' pictures: Ravenmore's rolled parchment (vendor/ravenmore-icons, built by tools/ravenmoreScrolls.mjs),
// its cord green for the Profession Scroll and red for the Mastery Scroll. Each is fetched when first asked and
// snapped to the player's own palette, so it reads as Daggerfall's art and nothing of Daggerfall's ships. Each is a
// stand-in under SCROLL_ARCHIVE, so every door that draws an item's picture draws it.
import { dfLook, lookSeed } from './dfLook.js';

/** The scrolls' archive (world/eliteGates/pseudoArchives.js registers it). */
export const SCROLL_ARCHIVE = 38371;
/** Each scroll's record under SCROLL_ARCHIVE. */
export const SCROLL_ART = Object.freeze({ profession: 0, mastery: 1 });

/** Each scroll's vendored picture's URL. @param {'profession' | 'mastery'} kind */
export const scrollPictureUrl = (kind) =>
  new URL(`../../vendor/ravenmore-icons/scroll-${kind}.png`, import.meta.url).href;

/** A picture's bytes off the site. @param {string} url */
async function fetchPicture(url) {
  const response = await fetch(url);
  if (!response.ok) throw new Error(`[scrolls] ${url}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

let isRegistered = false;
/**
 * Puts both pictures on the texture door, once. Each is fetched and decoded when first asked, then snapped to the
 * player's palette with no grain added. With no palette, a picture stands as painted.
 * @param {(entries: any[]) => number} addVendorTextures - textureReplacement.js's
 * @param {(bytes: Uint8Array) => Promise<{ width: number, height: number, data: Uint8Array }>} decode - its decodePng
 * @param {(url: string) => Promise<Uint8Array>} [fetchBytes] - a test's bytes in place of the site's
 * @returns {number} how many registered
 */
export function registerScrollArt(addVendorTextures, decode, fetchBytes = fetchPicture) {
  if (isRegistered || typeof addVendorTextures !== 'function' || typeof decode !== 'function') return 0;
  isRegistered = true;
  const kinds = /** @type {Array<'profession' | 'mastery'>} */ (Object.keys(SCROLL_ART));
  return addVendorTextures(
    kinds.map((kind) => ({
      archive: SCROLL_ARCHIVE,
      record: SCROLL_ART[kind],
      frame: 0,
      standIn: true,
      fileName: `scroll-${kind}.png`,
      build: async () => {
        const picture = await decode(await fetchBytes(scrollPictureUrl(kind)));
        return dfLook(picture, lookSeed(SCROLL_ARCHIVE, SCROLL_ART[kind]), { grain: 0 });
      },
    })),
  );
}
/** Test seam: unregistered. */
export function _resetScrollArt() {
  isRegistered = false;
}
