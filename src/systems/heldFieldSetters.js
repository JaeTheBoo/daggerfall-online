// @ts-check
// The page fields a held group makes the server's (net/realm/ownedFields.js OWN_HELD_GROUPS), written into the live
// character as the save's restore reads them (save/save.js), so an answer of the home's lands as a load would land it.
import { restoreFactionRep } from './save/save.js';

/** How each held page field is written. @type {Readonly<Record<string, (entity: any, v: any) => void>>} */
export const HELD_SETTERS = Object.freeze({
  guildMemberships: (entity, v) => {
    entity.guildMemberships = v && typeof v === 'object' && !Array.isArray(v) ? structuredClone(v) : {};
  },
  // a store not built yet keeps the columns, which the first store built replays (factionRep.js attachFactionRep)
  factionRep: (entity, v) => {
    if (!v || typeof v !== 'object') return;
    if (entity.factionRep) restoreFactionRep(entity.factionRep, v);
    else entity.savedFactionRep = structuredClone(v);
  },
  pendingFactionRep: (entity, v) => {
    entity.pendingFactionRep = Array.isArray(v) ? v.filter((r) => r && typeof r === 'object').map((r) => ({ ...r })) : [];
  },
});
