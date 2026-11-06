// The size the online world gives a dungeon: one seeded draw on its map id, the same on every client and every
// visit. It stands apart from smallerDungeons.js so the relay can draw it too (server/src/gsDungeons.js) without
// the client's dungeon code.
import { seededFirst } from '../systems/wind/wind.js';

/** The online world's sizes and their weights: small 1, medium 2, large (the whole dungeon) 1. */
export const ONLINE_DUNGEON_SIZES = Object.freeze(
  [
    ['small', 1],
    ['medium', 2],
    ['full', 1],
  ].map((row) => Object.freeze(row)),
);
/** The draw's own salt, so a dungeon's size is not any other roll the port makes on its map id. */
export const ONLINE_DUNGEON_SIZE_SALT = 0x5d1e5a2b;

/**
 * The size the online world draws for map id `id` ('small', 'medium' or 'full'), weighted by ONLINE_DUNGEON_SIZES.
 * `^` reads the id as its 32 bits, so a map id read signed is the same dungeon as the unsigned one. The guards that
 * keep a dungeon whole, and a dungeon too small to shrink, are smallerDungeons.js dungeonSizeFor's, not this.
 */
export function onlineSizeOfId(id) {
  if (!Number.isFinite(id)) return 'full';
  const total = ONLINE_DUNGEON_SIZES.reduce((sum, [, w]) => sum + w, 0);
  let roll = seededFirst(id ^ ONLINE_DUNGEON_SIZE_SALT) * total;
  for (const [size, w] of ONLINE_DUNGEON_SIZES) {
    if (roll < w) return size;
    roll -= w;
  }
  return 'full';
}
