// @ts-check
// The species a fishing haul names (scenes/fishHost.js): Deep Waters' draw for its water, from the haul's own key, so
// every answer to one haul names the same fish. The judge mints a haul's trophy by it (game-server/src/madeMints.js).
import { PASSIVE_FISH_SPECIES, pickSpecies } from './passiveFish.js';

/** A seeded draw from a key: the same key, the same fish (mulberry32 over the key's FNV-1a). @param {string} key */
export function keyRng(key) {
  let h = 2166136261;
  for (let i = 0; i < key.length; i++) {
    h ^= key.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  let a = h >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
/** THE SPECIES a haul names: Deep Waters' draw for the pixel's water (its climate by climateToBiome), half-way down the
 *  water column, from the haul's own key. */
export const speciesOfHaul = (/** @type {string} */ key, /** @type {unknown} */ climate) =>
  pickSpecies(PASSIVE_FISH_SPECIES, Number(climate) || 0, 0.5, keyRng(String(key)));
