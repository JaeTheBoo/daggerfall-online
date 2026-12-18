// @ts-check
// A short blade cuts more often and lighter than a long one: each blow that lands at a foe lands again for a share of
// its damage, once or twice by the blade's size. The swing floor holds every weapon to one pace, so a small blade's
// speed shows as these follow-up hits instead of a faster swing.
import { WEAPONS } from '../characters/weapons.js';
import { isOnlinePage } from '../systems/online/onlineLane.js';
import { ownPowers, servedRecord } from '../systems/ownPowers.js';
import { t } from '../systems/textManager.js';

/**
 * Each short blade's follow-up hits after a blow that landed: how many, and each one's share of the blow's damage.
 * The smaller the blade, the more hits: a Dagger's blow lands three times in all, the others' twice.
 * @type {Readonly<Record<number, Readonly<{ hits: number, share: number }>>>}
 */
export const SHORT_BLADE_FOLLOW_UPS = Object.freeze({
  [WEAPONS.Dagger]: Object.freeze({ hits: 2, share: 0.15 }),
  [WEAPONS.Tanto]: Object.freeze({ hits: 1, share: 0.3 }),
  [WEAPONS.Shortsword]: Object.freeze({ hits: 1, share: 0.3 }),
  [WEAPONS.Wakazashi]: Object.freeze({ hits: 1, share: 0.25 }),
});

/** The least a follow-up hit deals: a smaller share is left out, so the whole-point rounding never raises a weak blow. */
export const SHORT_BLADE_FOLLOW_UP_LEAST = 1;

/** The word a short blade's follow-up hit shows beside its number. @returns {string} */
export const shortBladeFollowUpWord = () => t('combat.quickCut', 'Quick Cut');

/**
 * The follow-up hits a blow of `attacker`'s with `weapon` gives after it landed for `damage`: one amount a hit, none
 * for a weapon that is no short blade. Only a player's own blow online gives them, and a game server's roll from the
 * player's record is online. The caller lands them, and never at a player.
 * @param {any} attacker the blow's player @param {any} weapon the hand's weapon, null for a fist
 * @param {number} damage what the blow landed @param {{ online?: boolean }} [options] whether the blow is online
 * @returns {number[]} each follow-up hit's damage
 */
export function shortBladeFollowUps(attacker, weapon, damage, { online = isOnlinePage() || servedRecord(attacker) } = {}) {
  const followUps = weapon ? SHORT_BLADE_FOLLOW_UPS[weapon.templateIndex] : undefined;
  if (!followUps || !online || !ownPowers(attacker) || !(damage > 0)) return [];
  const amount = damage * followUps.share;
  if (amount < SHORT_BLADE_FOLLOW_UP_LEAST) return [];
  return Array.from({ length: followUps.hits }, () => amount);
}
