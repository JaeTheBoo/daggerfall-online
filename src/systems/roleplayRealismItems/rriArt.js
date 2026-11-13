// @ts-check
// Roleplay & Realism: Items' pictures are the sprite forge's renders (tools/sprite-forge/rripics.py), one for each name,
// size and doll place the release used (rriIndex.js RRI_SPRITES). The Hatchet and the Short Flail are the forge's own
// makes in each metal, held as the doll's battleaxe is; the light set is leather, fur-lined leather and leather plated
// in each metal, worn by the forge body fitted to the doll, each cap with its hair's mask. A file's name is `rri-` and
// the picture's, so the studio never wears it as a texture of its own: the mod's door does, gated and lazy, at the
// place the index keeps (rriInstall.js). Data and names only.
import { RRI_SPRITES } from './rriIndex.js';

/** The renders' folder under the studio (`public/art/studio/forge/rri/`). */
export const RRI_ART_FOLDER = 'forge/rri';

/** A picture's render under the studio, by its name (`520_10-0_Iron` -> `forge/rri/rri-520_10-0_Iron.png`). */
export const rriArtPath = (name) => `${RRI_ART_FOLDER}/rri-${name}.png`;

const RRI_FILE = new RegExp(`^${RRI_ART_FOLDER}/rri-(.+)\\.png$`);
/** One of the renders, read off its path under the studio, or null: a name the index does not keep is no picture the
 *  game wears (scripts/studioArtIndex.mjs lists it beside the studio's own). */
export function rriArtFile(path) {
  const match = RRI_FILE.exec(String(path ?? ''));
  return match && Object.hasOwn(RRI_SPRITES, match[1]) ? { path: String(path), name: match[1], key: `rri:${match[1]}` } : null;
}
