// @ts-check
// The Arena places' map ids, alone: their lane and the test of one, with no import, so a reader that keys by a map id
// asks it without the places' templates. world/arenaLocations.js re-exports all three.

/** The places' lane in the id's high 12 bits. */
export const ARENA_PLACE_SALT = 0xa7;
/** The first low number a place takes, past every pixel id the Bay has. */
export const ARENA_PLACE_BASE = 500000;
/** Is a map id a place's of this lane? @param {unknown} id */
export const isArenaPlaceId = (id) =>
  ((Number(id) >>> 20) & 0xfff) === ARENA_PLACE_SALT && ((Number(id) >>> 0) & 0xfffff) >= ARENA_PLACE_BASE;
