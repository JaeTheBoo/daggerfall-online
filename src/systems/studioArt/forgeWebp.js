// A production build made with the WebP cache (scripts/forgeWebp.mjs) ships each forge layer strip as lossless WebP in
// place of its PNG, and sets this flag. The listing keeps the PNG names, so every lookup is unchanged and only the
// address a strip is fetched from moves. Vite fills in `import.meta.env` only where those words stand as they are, and
// the type checker does not know Vite's field, so the flag lives in this unchecked file, as offlineOnly.js's does.
import { LAYER_DIR } from './forgeLayers.js';

/** Whether this build ships the forge's layer strips as WebP. */
export const FORGE_WEBP = import.meta.env?.FORGE_WEBP === '1';

/** A studio path as the site serves it: a forge layer strip's `.png` is its `.webp` where the build ships WebP.
 *  @param {string} path @param {boolean} [webp] */
export function servedStudioPath(path, webp = FORGE_WEBP) {
  const name = String(path);
  return webp && name.startsWith(`${LAYER_DIR}/`) && name.endsWith('.png') ? `${name.slice(0, -'.png'.length)}.webp` : name;
}
