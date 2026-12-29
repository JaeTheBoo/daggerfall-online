// @ts-check
// The two files of newer affixes as one table for the loot ladder (lootRarity.js), the gems' lists and the Market: the
// ones that add no damage, then the ones that do. The switch `newAffixes` stops new gear rolling them all.
import { DAMAGE_KINDS, DAMAGE_NAMES, DAMAGE_RANGES, DAMAGE_WORTH } from './damageAffixes.js';
import { SUPPORT_KINDS, SUPPORT_NAMES, SUPPORT_RANGES, SUPPORT_WORTH } from './supportAffixes.js';

/** Every newer kind, its values at each rarity, its gold a point and its name in a list, in the ladder's order. */
export const NEWER_KINDS = Object.freeze({ ...SUPPORT_KINDS, ...DAMAGE_KINDS });
export const NEWER_RANGES = Object.freeze({ ...SUPPORT_RANGES, ...DAMAGE_RANGES });
export const NEWER_WORTH = Object.freeze({ ...SUPPORT_WORTH, ...DAMAGE_WORTH });
export const NEWER_NAMES = Object.freeze({ ...SUPPORT_NAMES, ...DAMAGE_NAMES });

/** Whether an affix kind is one of the newer ones, which the switch `newAffixes` stops new gear rolling. @param {string} id */
export const isNewerKind = (id) => Object.hasOwn(NEWER_KINDS, id);
