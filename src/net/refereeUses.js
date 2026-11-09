// @ts-check
// The skill uses a swing earns where a server judges it: the weapon's skill and Critical Strike, as the page's
// tallySwingSkills counts a swing (src/scenes/hostCombat.js), at most one credit a SWING_FLOOR_S, two banked for the two
// hands. The game server paces each seat's swings across all its foes (game-server/src/seatEvents.js); the relay paces
// each striker's believed blows per target (server/src/refereeCredit.js). Pure: no clock, no network, no game files, so
// the relay can hold it. The weapons' skills are pinned to characters/weapons.js weaponSkillUsed by test.
import { SWING_FLOOR_S } from '../characters/weaponStates.js';

export { SWING_FLOOR_S };
/** Swing credits a striker banks: one in each hand. */
export const SWING_CREDIT_BANK = 2;
/** The targets a striker's credits are kept for; past it the one struck least lately is let go. */
export const CREDIT_TARGETS_MAX = 16;
/** The skills a swing counts, as src/systems/skills.js SKILLS numbers them (pinned by test). */
export const SWING_SKILLS = Object.freeze({ ShortBlade: 28, LongBlade: 29, HandToHand: 30, Axe: 31, BluntWeapon: 32, Archery: 33, CriticalStrike: 34 });
const S = SWING_SKILLS;
/** Each weapon template's skill: DFU's weapons, Roleplay Realism's two, the port's Thunderlock and Pistolet (fired), and
 *  its hand wraps. */
export const WEAPON_SKILLS = Object.freeze({
  113: S.ShortBlade,
  114: S.ShortBlade,
  115: S.BluntWeapon,
  116: S.ShortBlade,
  117: S.ShortBlade,
  118: S.LongBlade,
  119: S.LongBlade,
  120: S.LongBlade,
  121: S.LongBlade,
  122: S.LongBlade,
  123: S.LongBlade,
  124: S.BluntWeapon,
  125: S.BluntWeapon,
  126: S.BluntWeapon,
  127: S.Axe,
  128: S.Axe,
  129: S.Archery,
  130: S.Archery,
  513: S.Axe,
  514: S.BluntWeapon,
  560: S.Archery,
  562: S.Archery,
  563: S.HandToHand,
});

/** The skill a weapon template swings with: Hand-to-Hand for none (-1), null for one this table does not know. */
export const swingSkillOf = (/** @type {number | null | undefined} */ w) =>
  w === -1 ? S.HandToHand : w == null ? null : (/** @type {Record<number, number>} */ (WEAPON_SKILLS)[w] ?? null);

/**
 * A token bucket: `bank.n` credits, refilled at one a SWING_FLOOR_S up to SWING_CREDIT_BANK. Takes one and answers true,
 * or answers false. `now` is in ms.
 * @param {{ n: number, at: number }} bank @param {number} now
 */
export function takeSwingCredit(bank, now) {
  bank.n = Math.min(SWING_CREDIT_BANK, bank.n + Math.max(0, now - bank.at) / 1000 / SWING_FLOOR_S);
  bank.at = now;
  if (bank.n < 1) return false;
  bank.n -= 1;
  return true;
}

/**
 * The uses one believed blow on `target` earns its striker, whose credits by target are `credits`: Critical Strike, and
 * `skill` (swingSkillOf) where it is known. Null when that target's bucket is spent.
 * @param {Map<string, { n: number, at: number }>} credits @param {string} target @param {number | null} skill
 * @param {number} now
 * @returns {Record<number, number> | null}
 */
export function refereeUses(credits, target, skill, now) {
  let bank = credits.get(target);
  if (bank) credits.delete(target);
  else {
    bank = { n: SWING_CREDIT_BANK, at: now };
    if (credits.size >= CREDIT_TARGETS_MAX) credits.delete(/** @type {string} */ (credits.keys().next().value));
  }
  credits.set(target, bank);
  if (!takeSwingCredit(bank, now)) return null;
  /** @type {Record<number, number>} */
  const u = { [S.CriticalStrike]: 1 };
  if (skill != null) u[skill] = 1;
  return u;
}
