// @ts-check
// How enemy packs grow with a player's level: as they were up to level 10, half as many again at 20 and twice as many
// from 30. Outdoors a group is stood larger; in a dungeon an enemy brings a companion (characters/foeCompanions.js).
// The rewards are shared over the pack: each enemy added brings half of one enemy's pay with it, and the whole pack
// splits what it has evenly, so a doubled pack is worth one and a half and each of it three quarters. A pack that did
// not grow pays in full. The party's leader sets the level a pack grows by. Pure: the page and the servers read it.
// Not a DFU member.
import { mentorWorldLevel } from './mentorMode.js';

/** The last level a pack stands as it was, the level it is twice as large from, and how many times larger that is. */
export const PACK_GROWTH = Object.freeze({ from: 10, to: 30, most: 2 });
/** What one added enemy brings to the pack's rewards, as a share of one enemy's own. */
const ADDED_PAY = 0.5;
/** The enemies a grown pack has before one of them leads it, as a champion where no elite or champion stands. */
export const PACK_LEADER_SIZE = 5;

/** How far a level has come from PACK_GROWTH's first to its last, 0 to 1. @param {number} level */
const growthShare = (level) =>
  Number.isFinite(level)
    ? Math.max(0, Math.min(1, (level - PACK_GROWTH.from) / (PACK_GROWTH.to - PACK_GROWTH.from)))
    : 0;

/** How many times its size a pack is at `level`: 1 up to level 10, 1.5 at 20, 2 from 30. @param {number} level */
export const packSize = (level) => 1 + (PACK_GROWTH.most - 1) * growthShare(level);

/**
 * How many a pack of `count` stands at `level`. A part of an enemy is one more as often as the part says, by `roll`.
 * @param {number} count @param {number} level @param {number} roll 0 to 1
 */
export function grownCount(count, level, roll) {
  const grown = count * packSize(level);
  const whole = Math.floor(grown);
  return whole + (roll < grown - whole ? 1 : 0);
}

/**
 * What each enemy of a pack pays of an enemy's own rewards: `grown` stand where `count` would have. 1 for a pack that
 * did not grow.
 * @param {number} count @param {number} grown
 */
export const packPay = (count, grown) =>
  grown > count && count > 0 ? (count + (grown - count) * ADDED_PAY) / grown : 1;

/** What each of a pair pays: an enemy and the companion it brought. */
export const PAIR_PAY = packPay(1, 2);

/** An enemy's share of its own rewards as it was stood with, or whole for one that names none.
 *  @param {unknown} share */
export const packPayOf = (share) => (typeof share === 'number' && share > 0 && share < 1 ? share : 1);

/** Gives a foe the share of its rewards that the record it is built from names.
 *  @param {{ packPay?: number }} entity @param {{ packPay?: number } | null | undefined} record */
export function wearPackShare(entity, record) {
  if (packPayOf(record?.packPay) < 1) entity.packPay = record?.packPay;
}

/** A share of a whole reward, which is at least 1 of whatever there was. @param {number} amount @param {number} share */
export const sharedReward = (amount, share) =>
  share < 1 && amount > 0 ? Math.max(1, Math.round(amount * share)) : amount;

/**
 * A group's members at `level`, more drawn from its own in order: a gang grows by its own kinds.
 * @param {number[]} types @param {number} level @param {number} [roll] 0 to 1
 * @returns {number[]}
 */
export function grownMembers(types, level, roll = Math.random()) {
  const grown = types.length ? grownCount(types.length, level, roll) : 0;
  return Array.from({ length: grown }, (_, place) => types[place % types.length]);
}

/**
 * The level a party's packs grow by: its leader's, as the world is built around the leader, which is the group's own
 * level while the leader mentors it. Null where the leader's is not known.
 * @param {number | null | undefined} leaderLevel @param {number[]} [memberLevels] the other members', as far as known
 * @returns {number | null}
 */
export function leaderPackLevel(leaderLevel, memberLevels = []) {
  if (!(typeof leaderLevel === 'number' && leaderLevel >= 1)) return null;
  return mentorWorldLevel(leaderLevel, memberLevels) ?? leaderLevel;
}
