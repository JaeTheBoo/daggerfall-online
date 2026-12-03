// @ts-check
// The champion and elite marks of a dungeon's foes where the game server runs them (game-server/src/foes.js). The
// server picks them once for the room, and its foes stream says each foe's marks on its first record and on every
// full frame. A client builds its foes at its own level, so its own picks can differ. A layout foe whose marks differ
// takes the server's into its layout record: a live one stands again from that record (the dungeon's rebuildFoe), so
// its scale and its look are the room's, and its body's loot reads the record too. A foe the stream kills while its
// new body builds keeps its old one, dead, with its corpse and its loot.
import { eliteHash } from '../systems/eliteFoes.js';

/** A record's marks, or null for a record that says none. */
const marksOf = (/** @type {any} */ record) =>
  record && (record.z === 0 || record.z === 1) ? { elite: record.z === 1, champion: Number.isInteger(record.cp) ? record.cp : null } : null;

/**
 * Takes the server's marks off one foes frame. A live foe whose marks changed is built again, and `land` lands its
 * record on the new body, as the stream's own rebuild does. A new body is dropped, and lands nothing, where the old
 * one died or was replaced while it built. Answers the layout indices whose marks changed.
 * @param {any} ctx the dungeon: its `foes`, and `rebuildFoe(i, { keep })`, which stands the new body only where
 *   `keep(old)` does not answer false @param {any} data the frame
 * @param {(record: any) => void} land
 */
export function adoptGsMarks(ctx, data, land) {
  const changed = [];
  const place = String(data?.k ?? '').split(':')[1] ?? '';
  for (const record of Array.isArray(data?.f) ? data.f : []) {
    const marks = marksOf(record);
    // a record past the page's own layout names no foe of it: a quest's foe or a summon stands in that place
    const foe = marks && Number.isInteger(record.i) && record.i < (ctx?._layoutFoes ?? Infinity) ? ctx?.foes?.[record.i] : null;
    if (!foe?.src || (!!foe.src.eliteFoe === marks.elite && (foe.src.champion ?? null) === marks.champion)) continue;
    foe.src.eliteFoe = marks.elite;
    if (marks.elite) foe.src.eliteSeed ??= eliteHash('elite-trait', place, record.i);   // the pick's own seed (eliteFoes.js), every client's alike
    foe.src.champion = marks.champion ?? undefined;
    changed.push(record.i);
    // A record of another species is built again from the record by the stream itself.
    const retyped = record.t != null && record.t !== foe.mobileType;
    if (!foe.dead && record.d !== 1 && !retyped) {
      // The record is the foe alive: stale once a later frame killed it, so its corpse and loot stay.
      const keep = (/** @type {any} */ old) => old === foe && !foe.dead;
      Promise.resolve(ctx.rebuildFoe?.(record.i, { keep }))
        .then((ok) => ok && land(record))
        .catch((e) => console.error('[gs] a foe could not stand with the room\'s marks:', e));
    }
  }
  return changed;
}
