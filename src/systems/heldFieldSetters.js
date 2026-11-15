// @ts-check
// The page fields a held group makes the server's (net/realm/ownedFields.js OWN_HELD_GROUPS), written into the live
// character as the save's restore reads them (save/save.js), so an answer of the home's lands as a load would land it.
// Of the faction store only the held regard is the server's (net/realm/standingReps.js): the rest stays as it stands.
import { restoreFactionRep, snapshotFactionRep } from './save/save.js';
import { heldRepsOver } from '../net/realm/standingReps.js';

/** How each held page field is written. @type {Readonly<Record<string, (entity: any, v: any) => void>>} */
export const HELD_SETTERS = Object.freeze({
  guildMemberships: (entity, v) => {
    entity.guildMemberships = v && typeof v === 'object' && !Array.isArray(v) ? structuredClone(v) : {};
  },
  // a store not built yet keeps the columns, which the first store built replays (factionRep.js attachFactionRep)
  factionRep: (entity, v) => {
    if (!v || typeof v !== 'object') return;
    if (entity.factionRep) restoreFactionRep(entity.factionRep, heldRepsOver(snapshotFactionRep(entity.factionRep), v));
    else entity.savedFactionRep = structuredClone(entity.savedFactionRep ? heldRepsOver(entity.savedFactionRep, v) : v);
  },
  // each region's legal standing, whole, as the save's restore writes it
  legalRep: (entity, v) => {
    if (!v || typeof v !== 'object' || Array.isArray(v)) return;
    entity.legalRep = Object.fromEntries(Object.entries(v).filter(([, n]) => Number.isFinite(n)));
  },
});
