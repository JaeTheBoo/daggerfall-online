// @ts-check
// The part of the faction store a held `guilds` group makes the server's (heldGroups.js): the regard of the
// twenty-two factions a guild's rank reads, the guilds, the Divines and the orders (guildFactions.js). The rest of the
// store (every other faction's regard, the regions' power, the flags) moves with the world on the page, so a
// checkpoint takes it from the page and the home's twenty-two over it, and an answer writes the twenty-two alone.
import { GUILD_FACTION_IDS, DIVINES, ORDERS } from '../../systems/guild/guildFactions.js';

/** The factions whose regard the server holds where it holds the guilds. */
export const GUILD_REP_FACTIONS = Object.freeze([
  ...Object.values(GUILD_FACTION_IDS),
  ...Object.values(DIVINES),
  ...Object.values(ORDERS),
]);
const HELD = new Set(GUILD_REP_FACTIONS);

/** A store's saved shape (save.js snapshotFactionRep): its ids and their regard, one to one. @param {unknown} v */
const columns = (v) => {
  const s = /** @type {any} */ (v);
  return !!s && typeof s === 'object' && Array.isArray(s.ids) && Array.isArray(s.rep) && s.ids.length === s.rep.length;
};

/**
 * Saved store `base` with the held factions' regard read from saved store `from`: `base` itself where they agree, or
 * where either is no saved store. A faction `from` lacks keeps `base`'s. @param {unknown} base @param {unknown} from
 */
export function guildRepsOver(base, from) {
  if (!columns(base) || !columns(from)) return base;
  const b = /** @type {any} */ (base);
  const f = /** @type {any} */ (from);
  const theirs = new Map();
  for (let i = 0; i < f.ids.length; i++)
    if (HELD.has(f.ids[i]) && Number.isSafeInteger(f.rep[i])) theirs.set(f.ids[i], f.rep[i]);
  let rep = null;
  for (let i = 0; i < b.ids.length; i++) {
    if (!theirs.has(b.ids[i]) || theirs.get(b.ids[i]) === b.rep[i]) continue;
    rep ??= [...b.rep];
    rep[i] = theirs.get(b.ids[i]);
  }
  return rep ? { ...b, rep } : base;
}
