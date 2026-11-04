// @ts-check
// The bow's type in first person. Daggerfall draws one bow for both of its bows; the forge draws each its own
// (tools/sprite-forge/fpbow.py BOW_TYPES): the long bow as Daggerfall's frames are, the short bow shorter and recurved,
// its frames named for it (`_Short`). Either's grip is dyed by its metal, as Daggerfall dyes the one bow's.

import { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';

/** The forge's frames a bow template wears beside the long bow's (which are the archive's own, no suffix). */
export const BOW_SETS = Object.freeze({ [WEAPONS.Short_Bow]: 'Short' });

/** The set a bow item's frames are named for, or null for the long bow's (and anything not a bow). */
export const bowSetOf = (item) => (item ? BOW_SETS[item.templateIndex] ?? null : null);

/**
 * The first-person loader's look for a bow (fpsWeapon.js loadFpsWeaponArt `look`): each record its type's frames and
 * its metal's dye, as the classic frame takes it (none for steel). Null keeps the loader's own ask: the long bow's.
 * @param {any} item
 * @returns {((record: number) => { set: string, dye: number | null }) | null}
 */
export function bowLookOf(item) {
  const set = bowSetOf(item);
  if (!set) return null;
  const material = item.material ?? 0;
  const dye = material === WEAPON_MATERIALS.Steel ? null : weaponDyeColor(material);
  return () => ({ set, dye });
}

/** What a bow's atlas is cached by beyond its metal: its type's set, so two bows of one metal never share frames. */
export const bowLookKey = (item) => {
  const set = bowSetOf(item);
  return set ? `:${set}` : '';
};
