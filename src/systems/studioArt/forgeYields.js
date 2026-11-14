// @ts-check
// Where the forge's people step aside. A picture the player chose on the Replacements pane, the player's loose texture
// pack and a mod the player attached all outrank the forge's art, which stands in only for the pictures the game
// ships. A placed person keeps the flat it is drawn as where one of those draws that flat. A class foe, and a player
// drawn as a class, keeps its class archive, its moves and its fall where one of those draws a picture of the archive.
import { hasPlayerReplacement, hasTextureReplacement, textureTierEpoch } from '../textureReplacement.js';
import { hasDfmodGround } from '../dfmodTextures.js';
import { LAST_CLASSIC_TEXTURE_ARCHIVE } from '../../formats/textureFile.js';

/** The records and frames of a mobile's archive asked: past every class's and monster's own. */
export const MOBILE_RECORDS = 48;
export const MOBILE_FRAMES = 16;

/**
 * Whether the player's own art or a mod draws flat `archive` `record` (frame `frame`): the Replacements pane's picture,
 * a loose pack's or an attached mod's. The game ships no picture over Daggerfall's for a person's flat or a body's, so
 * any picture the texture door holds for one is the player's or a mod's.
 * @param {number} archive @param {number} record @param {number} [frame]
 */
export const ownArtDraws = (archive, record, frame = 0) => hasTextureReplacement(archive, record, frame);

/** Each mobile archive's answer, with the texture door's state it was read in. @type {Map<number, { at: string, covered: boolean }>} */
const _covered = new Map();

/**
 * Whether the player's own art or a mod draws any picture of mobile archive `archive` (a class's, a monster's): a
 * picture chosen on the Replacements pane, or a loose pack's or a mod's record. The mods' door names any archive's
 * records, frame 0, not only the ground's (dfmodTextures.js hasDfmodGround). Read again when the door's tiers move.
 * @param {number | null | undefined} archive
 */
export function ownArtCovers(archive) {
  if (!Number.isInteger(archive) || /** @type {number} */ (archive) <= 0 || /** @type {number} */ (archive) > LAST_CLASSIC_TEXTURE_ARCHIVE) return false;
  const a = /** @type {number} */ (archive);
  const at = textureTierEpoch(a);
  const held = _covered.get(a);
  if (held?.at === at) return held.covered;
  const covered = playerCovers(a) || hasDfmodGround(a, MOBILE_RECORDS);
  _covered.set(a, { at, covered });
  return covered;
}

/** Whether the player chose a picture of any record and frame of `archive`. @param {number} archive */
function playerCovers(archive) {
  for (let record = 0; record < MOBILE_RECORDS; record++)
    for (let frame = 0; frame < MOBILE_FRAMES; frame++) if (hasPlayerReplacement(archive, record, frame)) return true;
  return false;
}

/** Test seam: every answer read again. */
export function _resetForgeYields() {
  _covered.clear();
}
