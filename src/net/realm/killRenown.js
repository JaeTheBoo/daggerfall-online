// @ts-check
// A kill's Renown as the game server tells it to a character's home (game-server/src/seatEvents.js tellKill,
// tellAssists): the foe's level, the party it paid for, and whether the seat fought the foe without the last blow.
// The home tells the vault each one while it holds every skill (server/src/homeSkills.js renownKills), and the account
// service prices it (server-account/src/renownServed.js). Pure: the relay, the game server and the service read it.
import { RENOWN_PARTY_COUNT_MAX } from '../renown.js';

/**
 * Whether a kill event's Renown fields have their shape: `p` the party it paid for (2 up to a party's most; none for
 * one), and `as` 1 for a kill the seat fought but did not fell, which carries no world event's tag and is no death's.
 * @param {any} ev
 */
export function killRenownOk(ev) {
  if (ev.p !== undefined && !(Number.isSafeInteger(ev.p) && ev.p >= 2 && ev.p <= RENOWN_PARTY_COUNT_MAX)) return false;
  return ev.as === undefined || (ev.as === 1 && ev.e === undefined && ev.nb === undefined);
}

/** The Renown a kill event pays: the foe's level and the party, or null for a death no blow of the seat's made. @param {any} ev */
export const killRenownOf = (ev) => (ev?.k === 'kill' && ev.nb !== 1 ? { l: ev.l, p: ev.p ?? 1 } : null);

/** A telling's parties as the vault takes them: one for each kill's level, each 1 to a party's most. @param {unknown} p @param {number} n */
export const killPartiesOk = (p, n) =>
  p === undefined ||
  (Array.isArray(p) && p.length === n && p.every((v) => Number.isSafeInteger(v) && v >= 1 && v <= RENOWN_PARTY_COUNT_MAX));
