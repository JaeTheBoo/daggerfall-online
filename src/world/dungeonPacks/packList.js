// @ts-check
// The dungeon packs this build ships, each a folder `vendor/<slug>/DungeonPack/` written by Daggerfall Dungeon Maker's
// Export to Daggerfall Online. The page and the game server both read this list, so both lay the same dungeons.
import { LENT_DWEMER_BLOCKS } from './dwemerCells.js';
import { BLOCKS_WITH_PEOPLE, DWEMER_FOES } from './dwemerFoes.js';
import { DWEMER_ZONE_RATES } from './dwemerZones.js';

/** How a pack's dungeons are named: a start, a middle and an end put together, then one of the frames round it.
 *  @typedef {{ starts: readonly string[], middles: readonly string[], ends: readonly string[], frames: readonly string[] }} PackNames */

/** The dwarven names a random Dwemer dungeon takes, and what stands round them. */
const DWEMER_NAMES = Object.freeze({
  starts: Object.freeze(['Bth', 'Mz', 'Nch', 'Dzh', 'Rkh', 'Alft', 'Kth', 'Grz', 'Vz', 'Chz']),
  middles: Object.freeze(['a', 'u', 'ar', 'un', 'al', 'or', 'uan', 'era', 'and', 'umz']),
  ends: Object.freeze(['zak', 'thumz', 'gthand', 'nzel', 'rkand', 'zoth', 'ndur', 'lchak', 'ftaz', 'mzar']),
  frames: Object.freeze(['%s', 'Ruins of %s', 'Halls of %s', 'Depths of %s']),
});

/** The UTC day a pack is first drawn on, counted as a day's roll counts its own. @param {string} date year-month-day */
const firstDay = (date) => Date.parse(`${date}T00:00:00Z`) / 86_400_000;

/**
 * Who and what a pack's dungeons hold. `lends` is how often a regular dungeon where the pack is drawn holds one cell of
 * it, and which cells. `foes` is who stands where its dungeons roll an enemy, in the shape of an encounter table: with
 * none, the dungeon type's own. `neverKept` is Daggerfall's blocks that always give way to a cell of the pack.
 * @typedef {{ lends?: Readonly<{ chance: number, blocks: readonly string[] }>, foes?: readonly number[],
 *   neverKept?: readonly string[], names?: PackNames }} PackHoldings
 */

/** How often a regular dungeon in the ruins' zones holds one Dwemer cell. */
const DWEMER_CELL_CHANCE = 1 / 50;

/**
 * One shipped pack. `number` is its own for good. `room`, 1 to 99, is its rooms' word: a new one when its files change.
 * `fromDay` comes after the release, as a day already begun keeps its dungeons. `zones` is the share of the dungeons it
 * takes in each zone of the land, by key. With none, `share` and `provinces` do, or the pack's own.
 * @typedef {PackHoldings & { slug: string, number: number, room: number, fromDay: number,
 *   zones?: Readonly<Record<string, number>>, share?: number, provinces?: readonly string[] }} PackEntry
 */
/** @type {ReadonlyArray<PackEntry>} */
export const DUNGEON_PACKS = Object.freeze([
  Object.freeze({
    slug: 'dwemer-ruin',
    number: 1,
    room: 1,
    fromDay: firstDay('2027-01-02'),   // for the beta alone: never merge this line
    zones: DWEMER_ZONE_RATES,
    lends: Object.freeze({ chance: DWEMER_CELL_CHANCE, blocks: LENT_DWEMER_BLOCKS }),
    foes: DWEMER_FOES,
    neverKept: BLOCKS_WITH_PEOPLE,
    names: DWEMER_NAMES,
  }),
]);
