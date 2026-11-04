// @ts-check
// WG2 SETTLEMENT 2.0: THE RMB ADAPTER - a Daggerfall town's
// buildings read as building records, their keys kept. A town's buildings come from its blocks' records
// (world/buildingSummaries.js); each becomes a record whose id is its map id, its key and its layout's stamp
// (systems/layoutPins.js - a pack's layout gives a key to another building, so the stamp is part of the name). Nothing is
// moved, renamed or re-keyed: the record points back at the block and the record it stands for, and the game's doors,
// interiors, homes and quests keep reading the block as they always have.
import { legacyBuildingId, roleOfType, BUILDING_ROLES } from './buildingRecord.js';

/**
 * A town's buildings as records. `summaries` are buildingSummaries' rows for the town (its layout as served).
 * @param {{ mapId: number, layout?: string }} town @param {ReturnType<typeof import('../../buildingSummaries.js').buildingSummaries>} summaries
 * @returns {import('./buildingRecord.js').Building[]}
 */
export function legacyBuildings(town, summaries) {
  const layout = town.layout || 'classic', settlement = `rmb-${town.mapId >>> 0}`;
  return summaries.map((summary) => {
    const role = roleOfType(summary.buildingType);
    return /** @type {any} */ ({
      id: legacyBuildingId(town.mapId, summary.buildingKey, layout), settlement, role, type: summary.buildingType, prefab: 'rmb',
      legacy: { mapId: town.mapId >>> 0, key: summary.buildingKey, layout },
      local: { blockX: summary.blockX, blockY: summary.blockY, recordIndex: summary.recordIndex, position: summary.position, rotationY: summary.rotationY },
      doors: [], services: BUILDING_ROLES[role].services, access: summary.isResidence ? 'private' : BUILDING_ROLES[role].access,
      interior: summary.hasInterior ? { kind: 'rmb', ref: { blockX: summary.blockX, blockY: summary.blockY, recordIndex: summary.recordIndex } } : { kind: 'none' },
      name: summary.name, factionId: summary.factionId, quality: summary.quality,
    });
  });
}
