// @ts-check
// The sprite forge's renders that no texture record names: pictures a door fetches by their path and uploads under a
// key of its own (a quiver on a sprite's back, the cart's horse by the names its mod read). Each one's path is here and
// nowhere else, and only a path listed here is a picture the studio's listing ships beside the forge's texture-named
// renders (scripts/studioArtIndex.mjs). Data only, no imports.

/** A bow's quiver on an Eye of the Beholder sprite's back, with arrows standing in it and empty
 *  (player/eyeOfTheBeholder/eotbQuiver.js). */
export const QUIVER_PICTURES = Object.freeze({ arrows: 'forge/own/quiver-arrows.png', empty: 'forge/own/quiver-empty.png' });
/** The cart's horse, by the names Horse Cart and Cargo read: five views standing and a five-view, eight-frame walk
 *  (systems/horse/horseArt.js). */
export const HORSE_ART_FOLDER = 'forge/horse';
export const HORSE_ART_FILES = Object.freeze([
  ...Array.from({ length: 5 }, (_, view) => `horse${view + 1}.png`),
  ...Array.from({ length: 40 }, (_, i) => `Walk.${Math.floor(i / 8)}-${(i % 8) + 1}.png`),
]);

/** Every own picture's path under the studio. */
/** @type {readonly string[]} */
export const FORGE_OWN_PICTURES = Object.freeze([
  ...Object.values(QUIVER_PICTURES),
  ...HORSE_ART_FILES.map((file) => `${HORSE_ART_FOLDER}/${file}`),
]);
/** One of the forge's own pictures, read off its path under the studio, or null: a path this file does not list is no
 *  picture the game wears. */
export function forgeOwnFile(path) {
  const at = String(path ?? '');
  return FORGE_OWN_PICTURES.includes(at) ? { path: at, key: `own:${at}` } : null;
}
