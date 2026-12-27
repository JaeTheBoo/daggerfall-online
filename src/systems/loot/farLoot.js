// @ts-check
// The loot of a dungeon far from a city: the higher its far grade (systems/dungeon/farDungeon.js), the likelier each
// item drops, the likelier it is a rare one, and the more gold lies with it. It grows with the character's level by the
// share the far foes stand by, so a dungeon pays more only where it is harder. Online only. Not a DFU member.
import { farShareAt } from '../../characters/farFoes.js';

/** How much a dungeon's loot is multiplied by at its whole, by far grade. */
export const FAR_LOOT = Object.freeze([1, 1.15, 1.3, 1.5]);

/**
 * The multiplier of a dungeon's drop chance, rarity odds and gold at far grade `grade` for loot rolled at `level`.
 * @param {number} grade 0 to FAR_GRADE_MAX @param {number} level
 * @returns {number} 1 for a dungeon near a city, and under the level the far foes start at
 */
export function farLootAt(grade, level) {
  const whole = FAR_LOOT[grade] ?? 1;
  return whole === 1 ? 1 : 1 + (whole - 1) * farShareAt(level);
}
