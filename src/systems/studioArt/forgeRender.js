// @ts-check
// The sprite forge's renders that a door wears as its own stand-in: a picture of a thing the forge rendered in place of
// one painted in code (tools/sprite-forge/itempics.py), fetched from the studio by its path the first time it is asked
// for, and snapped to the player's palette as it decodes, with no grain, as every forge render is. Light on purpose: the
// save module and the item doors import it, and the studio's own install (studioArt.js) re-exports its folder.
import { APP_ROOT } from '../appRoot.js';

/** Where the studio is served, under the site's root (`public/art/studio/` in the tree). */
export const STUDIO_DIR = 'art/studio';

/** A render's address on the site: its path under the studio (`forge/survival/538_2-0.png`). */
export const forgeRenderUrl = (path, root = APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/') =>
  new URL(`${STUDIO_DIR}/${String(path).split('/').map(encodeURIComponent).join('/')}`, root).href;

/** A render's bytes, by the site's fetch. @param {string} path */
export async function fetchForgeRender(path) {
  const response = await fetch(forgeRenderUrl(path));
  if (!response.ok) throw new Error(`${path}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * A texture door's stand-in that wears a forge render: the record it stands for, the render's path, and how its bytes
 * are fetched (a test serves them from the tree). Any other field of the door's own rides along (`lazy`, `offset`).
 * @param {{ archive: number, record: number, frame?: number, path: string,
 *   fetchBytes?: (path: string) => Promise<Uint8Array>, [field: string]: any }} spec
 */
export function forgeStandIn({ archive, record, frame = 0, path, fetchBytes = fetchForgeRender, ...rest }) {
  return { archive, record, frame, standIn: true, look: true, fileName: `forge:${path}`, load: () => fetchBytes(path), ...rest };
}
