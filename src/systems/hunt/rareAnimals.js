// @ts-check
// Rare spawns on an equipped Skinning Knife: more of the animals the wild sends are rare ones. The wild's own table picks
// as it always did. A pick that is no rare animal is drawn once more by the knife's chance, and the second is kept only if
// it is rare. So the knife raises a rare animal's odds by about its share of what they were, and the count of foes stays.
import { hideOfFoe } from '../../net/professionLaw.js';

/** The lowest tier of hide that makes its animal a rare one: a Giant Scorpion's, a Harpy's, a Dragonling's. */
export const RARE_ANIMAL_TIER = 4;

/** Whether a foe is a rare animal. @param {number} mobileType */
export const isRareAnimal = (mobileType) => (hideOfFoe(mobileType)?.tier ?? 0) >= RARE_ANIMAL_TIER;

/**
 * The wild's pick, or a rare animal in its place. No die is drawn without a share.
 * @param {() => number} pick draws one foe of the wild's table, by its mobile type @param {number} share the knife's
 * @param {() => number} rolls @returns {number}
 */
export function pickFavouringRare(pick, share, rolls) {
  const first = pick();
  if (!(share > 0) || isRareAnimal(first) || rolls() >= share) return first;
  const second = pick();
  return isRareAnimal(second) ? second : first;
}
