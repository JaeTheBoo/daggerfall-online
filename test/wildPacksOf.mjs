// The outdoor packs (src/scenes/wildPacks.js) for a test that mounts a slice of a host that stands them.
import { createWildPacks } from '../src/scenes/wildPacks.js';

/**
 * The packs a party of `players` meets, up to `cap` foes each: grown by the party alone, at a level that adds none.
 * @param {number} [players] @param {number} [cap]
 */
export const wildPacksOf = (players = 1, cap = 8) =>
  createWildPacks({ partySize: () => players, level: () => 0, cap: () => cap });
