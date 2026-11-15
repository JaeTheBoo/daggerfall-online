// @ts-check
// The crimes a game server sees a seat do, told to its character's home as `crime` events (src/net/realm/lawBook.js):
// a townsperson's pocket that failed (seatDeeds.js, PlayerActivate.Pickpocket's Pickpocketing), a landed blow on a
// watchman it holds and his death by the seat's hand (foes.js, HandleAttackFromSource's Murder). Where the home holds
// the legal standing it keeps them, and the court tries only those; elsewhere they move nothing.
import { CRIMES } from '../../src/systems/crimes.js';
import { isWatchman } from './loot.js';

/** Crime `c` told for the seat's character, `w` when a watchman fell to it. @param {any} seat @param {number} c */
export function tellCrime(seat, c, w = false) {
  const e = seat?.events;
  if (e) e.onEvent({ ci: seat.ci, k: 'crime', c, ...(w ? { w: 1 } : {}) });
}

/** A pocket the server rolled (seatDeeds.js pickPocket): a townsperson's that failed is Pickpocketing. A held foe's is
 *  none, as its page only turns the foe. @param {any} seat @param {{ m?: string }} d @param {{ ok: boolean } | null} r */
export function pocketCrime(seat, d, r) {
  if (d.m !== undefined && r && r.ok === false) tellCrime(seat, CRIMES.Pickpocketing);
}

/**
 * A seat's blow landed on held foe `f`: a watchman struck is Assault, told once a seat a watchman (the home keeps it
 * only where no graver crime stands, as its page does), and one it felled is Murder, with the watchman fallen.
 * @param {any} seat @param {any} f @param {boolean} killed
 */
export function watchStruck(seat, f, killed) {
  if (!seat || !isWatchman(f)) return;
  if (killed) return tellCrime(seat, CRIMES.Murder, true);
  const who = seat.account ?? seat;
  f.struckBy ??= new Set();
  if (f.struckBy.has(who)) return;
  f.struckBy.add(who);
  tellCrime(seat, CRIMES.Assault);
}
