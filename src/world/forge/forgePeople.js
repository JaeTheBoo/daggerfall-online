// @ts-check
// THE FORGE'S PEOPLE: the people a forged dungeon's own blocks stood, stood again in its Forge blocks - Medora, Gortwog,
// Nulfaga, the King of Worms and his necromancers. Measured once off the freeware's BLOCKS.BSA by
// tools/forgePeople.mjs, which forge_arena2.test.js holds equal, so the game never reads the block file for them. Each
// keeps Daggerfall's flat, flags, faction and action, and its name's seed. Its lift is half its height: an RDB flat's
// y is its centre.

/** @typedef {{ flat: number[], flags: number, magnitude: number, sound: number, faction: number, action: number, seed: number, lift: number }} ForgePerson */

/** @type {Readonly<Record<string, ReadonlyArray<ForgePerson>>>} */
export const FORGE_PEOPLE = Object.freeze({
  'S0000020.RDB': [
    { flat: [183, 19], flags: 18, magnitude: 101, sound: 1, faction: 357, action: 29, seed: 23932, lift: 1.05 },
  ],
  'S0000070.RDB': [
    { flat: [183, 17], flags: 50, magnitude: 47, sound: 1, faction: 303, action: 29, seed: 18206, lift: 1.03 },
  ],
  'S0000180.RDB': [
    { flat: [183, 14], flags: 50, magnitude: 107, sound: 1, faction: 363, action: 29, seed: 19656, lift: 1 },
  ],
  'S0000205.RDB': [
    { flat: [178, 5], flags: 34, magnitude: 50, sound: 1, faction: 306, action: 29, seed: 20792, lift: 1.35 },
    { flat: [178, 3], flags: 2, magnitude: 50, sound: 1, faction: 306, action: 29, seed: 20756, lift: 1.03 },
    { flat: [178, 2], flags: 2, magnitude: 50, sound: 1, faction: 306, action: 29, seed: 20720, lift: 0.76 },
    { flat: [178, 1], flags: 18, magnitude: 50, sound: 1, faction: 306, action: 29, seed: 20684, lift: 1.36 },
    { flat: [178, 6], flags: 34, magnitude: 50, sound: 1, faction: 306, action: 29, seed: 20828, lift: 1.26 },
    { flat: [178, 0], flags: 50, magnitude: 50, sound: 1, faction: 306, action: 29, seed: 20648, lift: 1.1 },
    { flat: [178, 4], flags: 18, magnitude: 49, sound: 1, faction: 305, action: 29, seed: 20612, lift: 1.18 },
  ],
});

/** The people the block of this name stood, or none. */
export const forgePeopleOf = (blockName) => FORGE_PEOPLE[String(blockName ?? '').toUpperCase()] ?? [];
