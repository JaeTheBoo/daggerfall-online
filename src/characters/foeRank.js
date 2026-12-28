// @ts-check
// How strong a kind of foe is by its own level: common, strong or high-end. Far dungeons turn foes by it
// (farFoes.js), and a strong foe of a hard ground takes no instant death (systems/eliteFoes.js). Not a DFU member.
import { ENEMY_BASICS, isClassEnemyId } from './enemy/enemyBasics.js';

/** A creature of this level or more is strong. */
export const STRONG_FOE_LEVEL = 13;
/** A creature of this level or more is high-end: a lich, a vampire, a Daedra Lord. */
export const HIGH_FOE_LEVEL = 19;

/** A kind's rank, weakest first. */
export const FOE_RANK = Object.freeze({ common: 0, strong: 1, high: 2 });

/** A foe's rank by its own level. A class foe stands at the player's level, so it is strong. @param {number} type */
export function foeRankOf(type) {
  if (isClassEnemyId(type)) return FOE_RANK.strong;
  const level = ENEMY_BASICS[type]?.level ?? 0;
  if (level >= HIGH_FOE_LEVEL) return FOE_RANK.high;
  return level >= STRONG_FOE_LEVEL ? FOE_RANK.strong : FOE_RANK.common;
}
