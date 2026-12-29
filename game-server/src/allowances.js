// @ts-check
// How often a character is paid for what the server takes on its page's word. Honest play needs that word now and
// then, so it earns while the character has some of its allowance left, and nothing past that. What is left rides the
// character's carries (seatEvents.js), so a new room, a new socket or a restart hands none of it back.
import { take } from './bucket.js';

const MS_PER_SECOND = 1000;

/**
 * @typedef {object} Allowance
 * @property {string} name what it is kept under in the carries
 * @property {number} most how many a character holds at once
 * @property {number} everyMs how long one takes to come back, in milliseconds
 */

/**
 * Takes one of `allowance` from the seat's character, and answers whether it had one. A seat that plays no realm
 * character has no carries and no home that keeps what it earns, so it is never short of one.
 * @param {any} seat @param {Allowance} allowance @param {number} wallMs the wall clock, which every thread shares
 */
export function takeAllowance(seat, { name, most, everyMs }, wallMs) {
  const carry = seat?.events?.carry;
  if (!carry) return true;
  carry.allowances ??= {};
  const bank = (carry.allowances[name] ??= { n: most, at: wallMs });
  return take(bank, wallMs, MS_PER_SECOND / everyMs, most);
}
