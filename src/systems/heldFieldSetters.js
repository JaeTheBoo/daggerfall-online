// @ts-check
// The page fields a held group makes the server's (net/realm/ownedFields.js OWN_HELD_GROUPS), written into the live
// character as the save's restore reads them (save/save.js), so an answer of the home's lands as a load would land it.
// Of the faction store only the guilds' regard is the server's (net/realm/guildReps.js), and of the effects only the
// curses (net/realm/curseBook.js): the rest stays as it stands.
import { restoreFactionRep, snapshotFactionRep } from './save/save.js';
import { guildRepsOver } from '../net/realm/guildReps.js';
import { cursesOver } from '../net/realm/curseBook.js';

/** How each held page field is written. @type {Readonly<Record<string, (entity: any, v: any) => void>>} */
export const HELD_SETTERS = Object.freeze({
  guildMemberships: (entity, v) => {
    entity.guildMemberships = v && typeof v === 'object' && !Array.isArray(v) ? structuredClone(v) : {};
  },
  // a store not built yet keeps the columns, which the first store built replays (factionRep.js attachFactionRep)
  factionRep: (entity, v) => {
    if (!v || typeof v !== 'object') return;
    if (entity.factionRep) restoreFactionRep(entity.factionRep, guildRepsOver(snapshotFactionRep(entity.factionRep), v));
    else entity.savedFactionRep = structuredClone(entity.savedFactionRep ? guildRepsOver(entity.savedFactionRep, v) : v);
  },
  // of the effects only the curses are the server's: the live ones stand, with the curses as told, and the marker
  // the restore rebuilds from them
  activeEffects: (entity, v) => {
    if (!Array.isArray(v)) return;
    entity.activeEffects = structuredClone(cursesOver(entity.activeEffects, v));
    entity.racialOverride = entity.activeEffects.find((/** @type {any} */ a) => a?.kind === 'racialOverride' && !a.ended) ?? null;
  },
  racialOverridePending: (entity, v) => {
    entity.racialOverridePending = v && typeof v === 'object' && !Array.isArray(v) ? { ...v } : null;
  },
});
