// A production build ships each forge layer strip once: a strip whose bytes another strip already has is left out, and
// the listing names the strip kept in its place (scripts/forgeWebp.mjs). Made with the WebP cache, it also ships each
// kept strip as lossless WebP in place of its PNG, and sets this flag. The listing keeps every strip's PNG name, so
// every lookup is unchanged and only the address a strip is fetched from moves. Vite fills in `import.meta.env` only
// where those words stand as they are, and the type checker does not know Vite's field, so the flag lives in this
// unchecked file, as offlineOnly.js's does.
import { LAYER_DIR } from './forgeLayers.js';

/** Whether this build ships the forge's layer strips as WebP. */
export const FORGE_WEBP = import.meta.env?.FORGE_WEBP === '1';

/** Each strip the build left out as a copy, by its studio path: the studio path of the strip shipped in its place.
 *  Empty in dev, where every strip is its own file. @type {Map<string, string>} */
let _copies = new Map();

/** The listing's copies (`layers.copies`: each kept strip's path under the layers with the strips shipped as it) as
 *  studio paths, copy to kept; anything else in it is passed over. @param {any} table @returns {Map<string, string>} */
export function stripCopiesOf(table) {
  const out = new Map();
  if (!table || typeof table !== 'object') return out;
  for (const [kept, copies] of Object.entries(table)) {
    if (!kept.endsWith('.png') || !Array.isArray(copies)) continue;
    for (const copy of copies) if (typeof copy === 'string' && copy.endsWith('.png')) out.set(`${LAYER_DIR}/${copy}`, `${LAYER_DIR}/${kept}`);
  }
  return out;
}

/** The copies every strip's address goes through: the studio listing's, read at the install; none for null.
 *  @param {any} table */
export function setStripCopies(table) {
  _copies = stripCopiesOf(table);
}

/** A studio path as the site serves it: a copied strip's is the kept strip's, and a forge layer strip's `.png` is its
 *  `.webp` where the build ships WebP. @param {string} path @param {boolean} [webp] @param {Map<string, string>} [copies] */
export function servedStudioPath(path, webp = FORGE_WEBP, copies = _copies) {
  const name = copies.get(String(path)) ?? String(path);
  return webp && name.startsWith(`${LAYER_DIR}/`) && name.endsWith('.png') ? `${name.slice(0, -'.png'.length)}.webp` : name;
}
