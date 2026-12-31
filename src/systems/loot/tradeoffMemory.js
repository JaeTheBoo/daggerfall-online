// @ts-check
// What the page remembers of its player's trade-offs: the parts of enemies' hits Long Fuse still owes, and until when
// the broken Blood Oath takes health. A leaf, so the save's reader can forget it all; what is done with it is
// tradeoffPowers.js's. While a game server counts the player's health the parts run on the wall clock, as the server's
// own do. Elsewhere they wait with the enemies.
import { tacticsNow } from '../../ai/tacticsClock.js';

/**
 * A part of a hit Long Fuse holds back: its points, when it is due, on which clock, and the enemy that struck.
 * @typedef {{ points: number, at: number, wall: boolean, foe: any }} FuseDebt
 */

/** @type {FuseDebt[]} */
let debts = [];
/** When the Blood Oath's price ends, in seconds of the wall clock. */
let oathBrokenUntil = -Infinity;

const wallNow = () => performance.now() / 1000;
const nowOf = (/** @type {boolean} */ wall) => (wall ? wallNow() : tacticsNow());

/**
 * Owes `parts`, one each second from now.
 * @param {number[]} parts whole points @param {boolean} wall whether a game server counts the health @param {any} foe
 */
export function oweFuse(parts, wall, foe) {
  const now = nowOf(wall);
  parts.forEach((points, index) => {
    if (points > 0) debts.push({ points, at: now + index + 1, wall, foe });
  });
}

/** Takes the parts due by now, each with how long ago it was due, in seconds. @returns {(FuseDebt & { late: number })[]} */
export function takeFuseDue() {
  if (!debts.length) return [];
  const due = debts.filter((debt) => debt.at <= nowOf(debt.wall));
  if (due.length) debts = debts.filter((debt) => !due.includes(debt));
  return due.map((debt) => ({ ...debt, late: nowOf(debt.wall) - debt.at }));
}

/** Forgets every part still owed: the debt ends with the player's life. */
export function dropFuse() {
  debts = [];
}

/** The points still owed, and the seconds until the last of them. */
export function fuseOwed() {
  const last = debts[debts.length - 1];
  return {
    points: debts.reduce((total, debt) => total + debt.points, 0),
    seconds: last ? Math.max(1, Math.ceil(last.at - nowOf(last.wall))) : 0,
  };
}

/** The Blood Oath is broken for `seconds` from now. @param {number} seconds */
export function breakOath(seconds) {
  oathBrokenUntil = wallNow() + seconds;
}
/** Seconds left of the Blood Oath's price. */
export const oathLeft = () => Math.max(0, oathBrokenUntil - wallNow());

/** Forgets all of it: another character's hits and oath, or the last game's, are nobody's in this one. */
export function forgetTradeoffMemory() {
  dropFuse();
  oathBrokenUntil = -Infinity;
}
