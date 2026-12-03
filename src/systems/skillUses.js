// The page's rules for the skill uses the game server counts too (game-server/src/seatEvents.js and seatSenses.js),
// kept here so that the page and the server run one rule.
import { SKILLS } from './skills.js';

/** Whether a blow on a foe that faces away teaches Backstabbing. A watchful revenant turns to every blow. */
export function backstabCounts(/** @type {boolean} */ facingAway, /** @type {any} */ foe = null) {
  return !!facingAway && foe?.entity?.revenant?.edge?.watchful !== true;
}

/**
 * The uses a language check teaches (EnemySenses.cs:504-528): 3 for a foe talked down (DFU's raise over classic's
 * 1), 1 for a failed monster tongue, and none for a failed Etiquette or Streetwise.
 */
export function tongueUses(/** @type {boolean} */ pacified, /** @type {number} */ lang) {
  if (pacified) return 3;
  return lang !== SKILLS.Etiquette && lang !== SKILLS.Streetwise ? 1 : 0;
}

/** A jump's air time on flat ground, 2 x JUMP_SPEED / GRAVITY (motor.js): a jump's use comes at most once in it. */
export const JUMP_FLOOR_S = 0.45;
/** Jump credits banked, so two quick jumps after a rest both count. */
export const JUMP_CREDIT_BANK = 2;

/**
 * The jump's pace on the page and the server alike: `bank` (`{ n }`) gains a credit each JUMP_FLOOR_S of the motor's
 * clock, up to JUMP_CREDIT_BANK. After `s` seconds a jump takes one; true when it counts.
 */
export function paceJump(/** @type {{ n: number }} */ bank, /** @type {number} */ s, jumped = true) {
  bank.n = Math.min(JUMP_CREDIT_BANK, bank.n + Math.max(0, s) / JUMP_FLOOR_S);
  if (!jumped || bank.n < 1) return false;
  bank.n -= 1;
  return true;
}
