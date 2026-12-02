// @ts-check
// A kill's Renown as the game server tells it to a character's home (game-server/src/seatEvents.js tellKill,
// tellAssists): the foe's level, the party it paid for, and whether the seat fought the foe without the last blow.
// The home tells the vault each one while it holds every skill (server/src/homeSkills.js renownKills), and the account
// service prices it (server-account/src/renownServed.js). Pure: the relay, the game server and the service read it.
import { RENOWN_PARTY_COUNT_MAX } from '../renown.js';
import { seatRegionOk } from '../townSeatLaw.js';

/**
 * Whether a kill event's Renown fields have their shape: `p` the party it paid for (2 up to a party's most; none for
 * one), `as` 1 for a kill the seat fought but did not fell, which carries no world event's tag and is no death's, and
 * `rg` the region it was earned in. @param {any} ev
 */
export function killRenownOk(ev) {
  if (ev.p !== undefined && !(Number.isSafeInteger(ev.p) && ev.p >= 2 && ev.p <= RENOWN_PARTY_COUNT_MAX)) return false;
  if (ev.rg !== undefined && !seatRegionOk(ev.rg)) return false;
  return ev.as === undefined || (ev.as === 1 && ev.e === undefined && ev.nb === undefined);
}

/** The Renown a kill event pays: the foe's level, the party and the region (-1 for none), or null for a death no blow
 *  of the seat's made. @param {any} ev */
export const killRenownOf = (ev) =>
  ev?.k === 'kill' && ev.nb !== 1 ? { l: ev.l, p: ev.p ?? 1, g: ev.rg ?? KILL_REGION_NONE } : null;

/** A kill's region where none was known. */
export const KILL_REGION_NONE = -1;

/** A telling's regions as the vault takes them: one for each kill, each a seat's region or none. @param {unknown} g @param {number} n */
export const killRegionsOk = (g, n) =>
  g === undefined || (Array.isArray(g) && g.length === n && g.every((v) => v === KILL_REGION_NONE || seatRegionOk(v)));

/** A telling's parties as the vault takes them: one for each kill's level, each 1 to a party's most. @param {unknown} p @param {number} n */
export const killPartiesOk = (p, n) =>
  p === undefined ||
  (Array.isArray(p) &&
    p.length === n &&
    p.every((v) => Number.isSafeInteger(v) && v >= 1 && v <= RENOWN_PARTY_COUNT_MAX));
