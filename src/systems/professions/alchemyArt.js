// @ts-check
// Alchemy's found pictures: the new ingredients' and the Mortar and Pestle's, under the site's `art/alchemy/` folder.
// alchemyPictures.json names each file, its source on Wikimedia Commons, its author, its licence and the edits made.
// Each stands on an archive that exists only as its picture (`standIn`), numbered as its template (alchemyTemplates.js).
// systems/worldTick.js installs them with the Black Pearl's. The game server runs that boot too: there the pictures are
// registered and never fetched, as nothing on it draws.
import { addVendorTextures, vendorTextureCount } from '../textureReplacement.js';
import { APP_ROOT } from '../appRoot.js';
import { APPARATUS_ICONS, alchemyIngredientIcon } from './alchemyTemplates.js';
import PICTURES from './alchemyPictures.json' with { type: 'json' };

/**
 * @typedef {{ file: string, template: number, name: string, title: string, page: string, author: string,
 *   license: string, edits: string[] }} AlchemyPicture
 */
/** Every found picture, with its credit. @type {readonly AlchemyPicture[]} */
export const ALCHEMY_PICTURES = Object.freeze(PICTURES.Pictures.map((p) => Object.freeze({ ...p })));
/** Each licence's deed, by its short name. A public-domain picture has none. @type {Readonly<Record<string, string>>} */
export const ALCHEMY_LICENSES = Object.freeze({ ...PICTURES.Licenses });

/** The folder under the site's root the pictures are served from. */
export const ALCHEMY_ART_DIR = 'art/alchemy';

/**
 * Where a picture is served: the site's root, never the document's (the game's document is `/play/index.html`).
 * @param {string} file
 * @returns {string}
 */
export const alchemyArtUrl = (file) =>
  new URL(`${ALCHEMY_ART_DIR}/${file}`, APP_ROOT ?? globalThis.document?.baseURI ?? 'http://localhost/').href;

/**
 * The archive and record a picture draws on: the Mortar and Pestle's kind, or the ingredient's own template.
 * @param {AlchemyPicture} picture
 * @returns {readonly [number, number]}
 */
export const alchemyPictureIcon = (picture) =>
  picture.template === APPARATUS_ICONS.mortar[0] ? APPARATUS_ICONS.mortar : alchemyIngredientIcon(picture.template);

let installed = false;

/**
 * Registers the pictures with the texture door, once: again only after a test clears the door. A picture's bytes are
 * fetched when a slot first draws it, never at boot.
 * @param {{ fetchBytes?: ((file: string) => Promise<Uint8Array>) | null }} [options] `fetchBytes` a test's door
 * @returns {number} the entries registered (0 when already done)
 */
export function installAlchemyArt({ fetchBytes = null } = {}) {
  if (installed && vendorTextureCount() > 0) return 0;
  installed = true;
  const load =
    fetchBytes ??
    (async (/** @type {string} */ file) => {
      const response = await fetch(alchemyArtUrl(file));
      if (!response.ok) throw new Error(`${file}: ${response.status}`);
      return new Uint8Array(await response.arrayBuffer());
    });
  return addVendorTextures(
    ALCHEMY_PICTURES.map((picture) => {
      const [archive, record] = alchemyPictureIcon(picture);
      return { archive, record, frame: 0, fileName: picture.file, standIn: true, load: () => load(picture.file) };
    }),
  );
}
