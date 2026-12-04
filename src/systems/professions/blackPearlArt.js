// @ts-check
// The Black Pearl's picture: `public/art/black-pearl.png`, DFU's Pearl recoloured black at 14x11 and shipped as a file by
// the owner's choice (the doctrine's one game-data raster, test/tooling/doctrine.test.js PUBLIC_ALLOWLIST). It stands on
// an archive that exists only as this art (`standIn`), as the guns' archives do. The number is the template's own
// (net/professionLaw.js ICON_BLACK_PEARL), so DFU's Pearl keeps its picture (TEXTURE.254 record 6) and the two pearls
// never look alike. systems/worldTick.js installs it with the guns' pictures. The game server runs that boot too: there
// the picture is registered and never fetched, as nothing on it draws.
import { addVendorTextures, vendorTextureCount } from '../textureReplacement.js';
import { APP_ROOT } from '../appRoot.js';
import { ICON_BLACK_PEARL } from '../../net/professionLaw.js';

/** The picture's file under the site's `art/` folder. */
export const BLACK_PEARL_FILE = 'black-pearl.png';

/**
 * Where the picture is served: the site's root, never the document's (the game's document is `/play/index.html`).
 * @returns {string}
 */
export const blackPearlUrl = () =>
  new URL(`art/${BLACK_PEARL_FILE}`, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

let installed = false;

/**
 * Registers the picture with the texture door, once: again only after a test clears the door. The bytes are fetched
 * when a slot first draws the pearl, never at boot.
 * @param {{ fetchBytes?: ((file: string) => Promise<Uint8Array>) | null }} [options] `fetchBytes` a test's door
 * @returns {number} the entries registered (0 when already done)
 */
export function installBlackPearlArt({ fetchBytes = null } = {}) {
  if (installed && vendorTextureCount() > 0) return 0;
  installed = true;
  const load =
    fetchBytes ??
    (async (/** @type {string} */ file) => {
      const response = await fetch(blackPearlUrl());
      if (!response.ok) throw new Error(`${file}: ${response.status}`);
      return new Uint8Array(await response.arrayBuffer());
    });
  const [archive, record] = ICON_BLACK_PEARL;
  return addVendorTextures([
    { archive, record, frame: 0, fileName: BLACK_PEARL_FILE, standIn: true, load: () => load(BLACK_PEARL_FILE) },
  ]);
}
