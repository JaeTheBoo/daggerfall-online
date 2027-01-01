// @ts-check
// The bigger packs of a dungeon the server runs (src/characters/foeCompanions.js), as its page stands them: the
// companions its enemies bring at the room's pack level (packLead.js) after the layout's own foes, and a champion for
// each large pack without a leader.
import { companionCount, layoutCompanions, packLeaders, pairWith } from '../../src/characters/foeCompanions.js';
import { eliteCopyRays } from '../../src/characters/dungeonEnemies.js';

/**
 * `records`, the layout's own foes with their marks picked, and the companions that stand with them after.
 * @param {any[]} records
 * @param {{ seed: number | string, level: number, packLevel: number, collider: any, loot: any,
 *   allows?: ((id: number) => boolean) | null }} room `level` the one its foes were rolled at, `loot` holds its marks
 * @returns {any[]}
 */
export function standRoomPacks(records, { seed, level, packLevel, collider, loot, allows = null }) {
  if (!packLevel) return records;
  const possible = layoutCompanions(records, { seed, level, allows, ground: eliteCopyRays(collider) });
  const standing = possible.slice(0, companionCount(possible.length, packLevel));
  for (const companion of standing) {
    pairWith(records[companion.pack], companion);
    loot.standCompanion(companion);
  }
  const all = [...records, ...standing];
  const isMarked = (/** @type {any} */ record) => loot.isMarked(record);
  for (const { record, champion } of packLeaders(all, { seed, isMarked })) loot.markChampion(record, champion);
  return all;
}
