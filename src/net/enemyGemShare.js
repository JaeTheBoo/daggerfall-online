// @ts-check
// How often an enemy, a pile or a chest holds a gem, against the odds as they were before gem veins: a share an Admin
// sets (jewelParts.js, the enemies' part). The account service says it with the gathering tables, so this holds the last
// one heard: the page's, and each of the game server's threads its own. The release's own share stands until one is.
import { ENEMY_GEM_SHARE_MAX, ENEMY_GEM_SHARE_PART, JEWEL_PARTS, jewelPartValueOf } from './jewelParts.js';

/** The release's own share, in per cent. */
export const ENEMY_GEM_SHARE_FIRST = Number(JEWEL_PARTS[ENEMY_GEM_SHARE_PART]);
let share = ENEMY_GEM_SHARE_FIRST;

/** The share in force here, 0 to 1. */
export const enemyGemShare = () => share / ENEMY_GEM_SHARE_MAX;

/** Takes the share the service said, in per cent; one the switch does not take is let go, and the last stands.
 *  @param {unknown} said */
export function setEnemyGemShare(said) {
  const value = jewelPartValueOf(ENEMY_GEM_SHARE_PART, said);
  if (value !== null) share = Number(value);
}
