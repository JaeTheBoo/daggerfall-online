// @ts-check
// The dungeon packs this build ships, each a folder `vendor/<slug>/DungeonPack/` written by Daggerfall Dungeon Maker's
// Export to Daggerfall Online. The page and the game server both read this list, so both lay the same dungeons.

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
 * One shipped pack. `number` is its own for good. `room`, 1 to 99, is its rooms' word: a new one when its files change.
 * `fromDay` comes after the release, as a day already begun keeps its dungeons. `share` and `provinces` stand in for the
 * pack's own, and `triangles` and `monsters` for the most its random dungeons hold.
 * @typedef {{ slug: string, number: number, room: number, fromDay: number, share?: number, provinces?: readonly string[],
 *   triangles?: number, monsters?: number, names?: PackNames }} PackEntry
 */
/** @type {ReadonlyArray<PackEntry>} */
export const DUNGEON_PACKS = Object.freeze([
  // its fullest cell holds 48 monsters and its borders 11 or more each: below 92 that cell would never be laid
  Object.freeze({ slug: 'dwemer-ruin', number: 1, room: 1, fromDay: firstDay('2027-01-15'), monsters: 95, names: DWEMER_NAMES }),
]);
