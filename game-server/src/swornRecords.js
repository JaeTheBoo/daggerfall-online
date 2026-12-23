// @ts-check
// The sworn revenants a seat's saved record holds, as the server rolls their blows (allyBlows.js). A page says which of
// them swings by its record's id. Its rank, its stars, its loyalty and its kit are read here, from the save, and never
// from the page's frame. A list is read by the page's own law for one (revenant.js mergeRevenants), so a rank, a loyalty
// or a sky past its bounds is held to them here as it is there.
import { REVENANT_VENDOR } from '../../src/net/realm/realmGoldLaw.js';
import { mergeRevenants } from '../../src/systems/revenant/revenant.js';
import { applySwornStrength } from '../../src/systems/revenant/swornStrength.js';

/**
 * What a sworn revenant's blows are rolled from: its record's id, its name and species, and the parts of its record
 * its strength reads.
 * @typedef {{ id: string, name: string, mobileType: number, rank: number, sworn: true,
 *   companion: { loyalty: number, xp: number, stars: string[], gear: Record<string, any> } }} SwornRecord
 */

/**
 * The sworn revenants of a save, the parts their strength reads alone. Empty for a save that holds none.
 * @param {any} snap the parsed save @returns {SwornRecord[]}
 */
export function recordSworn(snap) {
  const list = snap?.modData?.[REVENANT_VENDOR]?.list;
  if (!Array.isArray(list)) return [];
  return mergeRevenants(list, [])
    .filter((revenant) => revenant.sworn && !revenant.defeated && !revenant.gone)
    .map(({ id, name, mobileType, rank, companion: { loyalty, xp, stars, gear } }) => ({
      id,
      name,
      mobileType,
      rank,
      sworn: true,
      companion: { loyalty, xp, stars, gear },
    }));
}

/**
 * Gives a seat the companions of the record it stands on: the species its companions may be, and its sworn revenants.
 * A seat with no record has none of either.
 * @param {any} seat @param {{ companions?: number[], sworn?: SwornRecord[] } | null | undefined} record
 */
export function takeCompanions(seat, record) {
  seat.companions = record?.companions ?? null;
  seat.sworn = record?.sworn ?? null;
}

/**
 * The seat's sworn revenant a companion's blow names (`rv`), or null: a crew hand's blow names none, and one sworn
 * since the record was read is not on it yet. One of another species than the blow's is not the companion that swings.
 * @param {any} seat @param {{ m: number, rv?: string }} blow @returns {SwornRecord | null}
 */
export const swornNamed = (seat, blow) =>
  blow.rv == null
    ? null
    : (seat.sworn?.find((/** @type {SwornRecord} */ record) => record.id === blow.rv && record.mobileType === blow.m) ??
      null);

/**
 * Lays a sworn revenant's strength on its stand-in, by the rule its page's body wears it. The kit is a copy, since a
 * blow wears its weapon and the record outlives the stand-in.
 * @param {any} entity @param {SwornRecord} record
 */
export function standSworn(entity, record) {
  const gear = globalThis.structuredClone(record.companion.gear);
  applySwornStrength(entity, { ...record, companion: { ...record.companion, gear } });
}
