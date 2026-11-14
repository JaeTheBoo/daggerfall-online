// @ts-check
// Whether a weapon file's frames are the player's own or a mod's they attached: their copy of the file or their
// pictures of it (the Replacements pane), an attached texture mod's frames of it, or a copy of Diverse Weapons they
// attached. Each of these outranks the forge's art, which outranks only the art the game ships, so the forge's frames
// step aside wherever this answers.
import {
  hasPlayerFile,
  playerPictureNames,
  parseCifPictureName,
  playerPicturesGeneration,
} from '../systems/replacements/playerPictures.js';
import { hasDfmodCifRciFile } from '../systems/dfmodTextures.js';
import { atlasFileName } from './diverseWeapons/diverseWeapons.js';
import { diverseWeaponsArtAttached } from './diverseWeapons/diverseWeaponsAssets.js';

/** The files the player's pictures are of, read again only when the pictures change. */
let pictured = { generation: -1, files: new Set() };
function picturedFiles() {
  const generation = playerPicturesGeneration();
  if (pictured.generation !== generation) {
    const files = playerPictureNames().map((name) => parseCifPictureName(name)?.file);
    pictured = { generation, files: new Set(files.filter(Boolean)) };
  }
  return pictured.files;
}

/**
 * Whether the player's own art, or a mod they attached, draws `file` (a WEAPON*.CIF), or the name Diverse Weapons asks
 * `item`'s frames by. `doors` are a test's: the player's file and pictures, the attached mods, Diverse Weapons' copy.
 * @param {string | null | undefined} file @param {any} [item]
 * @param {{ ownFile?: (file: string) => boolean, pictures?: () => Set<string>, modFile?: (file: string) => boolean,
 *   modWeapons?: () => boolean }} [doors]
 */
export function ownWeaponArt(
  file,
  item = null,
  { ownFile = hasPlayerFile, pictures = picturedFiles, modFile = hasDfmodCifRciFile, modWeapons = diverseWeaponsArtAttached } = {},
) {
  if (!file) return false;
  if (modWeapons()) return true;
  const names = new Set([file, atlasFileName(item, file)].filter(Boolean).map((name) => String(name).toUpperCase()));
  return [...names].some((name) => ownFile(name) || pictures().has(name) || modFile(name));
}
