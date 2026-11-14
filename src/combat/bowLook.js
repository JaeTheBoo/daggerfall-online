// @ts-check
// The bow in first person: each bow type in each metal its own bow, and the hands over it in the gauntlets worn
// (tools/sprite-forge/fpbowlayers.py). Daggerfall draws one bow for every bow and metal; the forge draws each type
// (fpbow.py BOW_TYPES: the long bow as Daggerfall's frames are, the short bow shorter and recurved) in each metal's
// own shape (bows.py), and the arms that hold it in each armour set's gauntlets, as the fists wear them. A frame is two
// layers: the bow (`_LongIron`), dyed by its metal, and the hands over it (`_Hands`, `_HandsDaedric`), cut where the
// bow lies in front of them and dyed by the gauntlets' metal.

import { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';
import { MATERIAL_NAMES } from '../systems/item/itemInfo.js';
import { GUILD_SETS } from '../systems/guildSets.js';
import { fistRecordLook } from './fistArmour.js';

/** Each bow template's type, as its layers are named. */
export const BOW_TYPES = Object.freeze({ [WEAPONS.Long_Bow]: 'Long', [WEAPONS.Short_Bow]: 'Short' });
/** The hands' layer: alone, the leather glove with nothing worn over it; with a set's name after it, that set's. */
export const HANDS_LAYER = 'Hands';
/** The armour sets the hands are drawn in (fistArmour.js armourSetOf's names), and the guilds' own. */
export const HAND_SETS = Object.freeze(['Leather', 'Chain', ...MATERIAL_NAMES, ...GUILD_SETS]);
/** Every layer of the bow's frames, as the studio lists them: each type in each metal, and the hands in each set. */
export const BOW_LAYERS = Object.freeze([
  ...Object.values(BOW_TYPES).flatMap((type) => MATERIAL_NAMES.map((metal) => `${type}${metal}`)),
  HANDS_LAYER, ...HAND_SETS.map((set) => `${HANDS_LAYER}${set}`),
]);

/** A bow item's own layer (`LongIron`), or null for anything not a bow (and a metal past the forge's). */
export function bowLayerOf(item) {
  const type = item ? BOW_TYPES[item.templateIndex] : null;
  const metal = MATERIAL_NAMES[item?.material ?? 0];
  return type && metal ? `${type}${metal}` : null;
}

/**
 * The first-person loader's look for a bow (fpsWeapon.js loadFpsWeaponArt `look`): the bow's own layer and its metal's
 * dye (none for steel, the files' own colour), and over it the hands in the gauntlets of `armour` (fistArmour.js
 * fistArmourOf) with their dye - the leather glove's with none worn. Null for anything not a bow.
 * @param {any} item @param {any} [armour]
 * @returns {((record: number) => { set: string, dye: number | null, over: { set: string, dye: number | null } }) | null}
 */
export function bowLookOf(item, armour = null) {
  const set = bowLayerOf(item);
  if (!set) return null;
  const material = item.material ?? 0;
  const dye = material === WEAPON_MATERIALS.Steel ? null : weaponDyeColor(material);
  const hand = armour ? fistRecordLook(armour, 0) : null;   // a punch's record: the gauntlets', never the boots'
  const over = { set: `${HANDS_LAYER}${hand?.set ?? ''}`, dye: hand?.dye ?? null };
  return () => ({ set, dye, over });
}

/** What a bow's atlas is cached by beyond its metal: its own layer and the hands' set, so two bows of one metal, or one
 *  bow in two pairs of gauntlets, never share frames. @param {any} item @param {any} [armour] */
export const bowLookKey = (item, armour = null) => {
  const look = bowLookOf(item, armour)?.(0);
  return look ? `:${look.set}/${look.over.set}` : '';
};
