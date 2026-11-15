// @ts-check
// Every faction's regard as the server's (`standing:server`, ownedFields.js OWN_HELD_GROUPS), beside the guilds' hold
// (`guilds:server`), which holds the faction store's field and twenty-two of its factions (guildReps.js). With both
// held, the home's regard of every faction stands over the page's: a quest's end and its repute lines, a raid's cleanse
// the relay saw, the court's acts and the vault's lines move it on the judge (homeQuests.js questStanding), and a week of
// the world's calendar gives a standing below zero a point back, as the page's own clock does. The store's other
// columns (flags, power) move with the world on the page. Alone, `standing` holds nothing: its causes ride the guilds'.
import { guildRepsOver } from './guildReps.js';
import { MIN_REPUTATION, MAX_REPUTATION } from '../../systems/guild/guildFactions.js';

/** Whether the server holds every faction's regard: heldGroups.js says it as it holds the groups, so this file
 *  imports none of the save's law. */
let held = false;
/** @param {boolean} on */
export const holdStanding = (on) => {
  held = on === true;
};
/** Whether the server holds every faction's regard now. */
export const standingHeld = () => held;

/** A store's saved shape (save.js snapshotFactionRep): its ids and their regard, one to one. @param {unknown} v */
const columns = (v) => {
  const s = /** @type {any} */ (v);
  return !!s && typeof s === 'object' && Array.isArray(s.ids) && Array.isArray(s.rep) && s.ids.length === s.rep.length;
};

/**
 * Saved store `base` with every faction's regard read from saved store `from`: `base` itself where they agree, or where
 * either is no saved store. A faction `from` lacks keeps `base`'s. @param {unknown} base @param {unknown} from
 */
export function allRepsOver(base, from) {
  if (!columns(base) || !columns(from)) return base;
  const b = /** @type {any} */ (base);
  const f = /** @type {any} */ (from);
  const theirs = new Map();
  for (let i = 0; i < f.ids.length; i++) if (Number.isSafeInteger(f.rep[i])) theirs.set(f.ids[i], f.rep[i]);
  let rep = null;
  for (let i = 0; i < b.ids.length; i++) {
    if (!theirs.has(b.ids[i]) || theirs.get(b.ids[i]) === b.rep[i]) continue;
    rep ??= [...b.rep];
    rep[i] = theirs.get(b.ids[i]);
  }
  return rep ? { ...b, rep } : base;
}

/** Saved store `base` with the held regard read from `from`: every faction's where standing is held, else the
 *  guilds'. @param {unknown} base @param {unknown} from */
export const heldRepsOver = (base, from) => (standingHeld() ? allRepsOver(base, from) : guildRepsOver(base, from));

/** The recovery's week and the full walk's 112 days (court.js RECOVERY_INTERVAL_MINUTES and
 *  NORMALIZE_INTERVAL_MINUTES, pinned equal by test). */
export const STANDING_RECOVERY_MINUTES = 7 * 1440;
export const STANDING_WALK_MINUTES = 112 * 1440;
/** The boundaries of `every` minutes crossed from `from` to `to`, as worldTick.js counts them. */
const crossed = (/** @type {number} */ from, /** @type {number} */ to, /** @type {number} */ every) =>
  Math.max(0, Math.floor((to - 1) / every) - Math.floor((from - 1) / every));

/**
 * Saved store `store` after the drift from the world's minute `from` to `to` (court.js normalizeReputations): each
 * week a regard below zero gains a point, and each 112 days a regard above zero loses one. Answers `store` itself when
 * nothing moved. @param {unknown} store @param {number} from @param {number} to
 */
export function standingDrift(store, from, to) {
  if (!columns(store) || !(to > from)) return store;
  const up = crossed(from, to, STANDING_RECOVERY_MINUTES);
  const down = crossed(from, to, STANDING_WALK_MINUTES);
  if (!up && !down) return store;
  const s = /** @type {any} */ (store);
  let rep = null;
  for (let i = 0; i < s.rep.length; i++) {
    const v = s.rep[i];
    if (!Number.isSafeInteger(v)) continue;
    const next = v < 0 ? Math.min(0, v + up) : v > 0 ? Math.max(0, v - down) : v;
    if (next === v) continue;
    rep ??= [...s.rep];
    rep[i] = Math.min(MAX_REPUTATION, Math.max(MIN_REPUTATION, next));
  }
  return rep ? { ...s, rep } : store;
}

/**
 * A fold's save and held clock (`f`) with the regard's drift paid where the server holds it, the held clock's `sd`
 * the world's minute it was paid to. The first fold only marks the minute. Answers whether the regard moved.
 * @param {{ save: any, held: any }} f @param {number} now the world's minute
 */
export function standingDrifted(f, now) {
  if (!standingHeld() || !f?.held || !f.save || typeof f.save !== 'object') return false;
  const was = Number.isSafeInteger(f.held.sd) ? f.held.sd : null;
  f.held = { ...f.held, sd: now };
  if (was === null || !f.save.factionRep) return false;
  const after = standingDrift(f.save.factionRep, was, now);
  if (after === f.save.factionRep) return false;
  f.save = { ...f.save, factionRep: after };
  return true;
}
