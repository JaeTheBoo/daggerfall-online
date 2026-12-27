// @ts-check
// The spawned dungeons near the traveller that nobody here has found and whose ground is not built yet, for the
// Overworld to mark each with a "?" (travelDungeons.js nearDungeons). The live index holds a spawn only once its pixel is
// built, and how much ground is built is each player's own land view, so without these a short land view hid most of them.
//
// Working one out the first time reads its ground, which takes about a millisecond. So a call works out a few new pixels,
// nearest first, and `generation` moves while any are owed, for the list built on the answer to be built again.
import { inWorldGrid } from '../../world/worldWide/worldGrid.js';
import { TV_SPAWN_MARK_REACH } from './travelDungeons.js';

/** How many pixels a call works out for the first time. */
export const TV_SPAWN_READS = 4;

/** @typedef {(x: number, y: number) => boolean} PixelTest */

/**
 * @param {{ rolls: PixelTest, listed: PixelTest, stand: (x: number, y: number) => any, reads?: number }} world `rolls`
 *   whether the world's roll puts a spawn on a pixel, `listed` whether the Overworld has the pixel's dungeon already, and
 *   `stand` the dungeon that would stand there or null, its ground read once and kept
 */
export function createTravelSpawns({ rolls, listed, stand, reads = TV_SPAWN_READS }) {
  /** The pixels worked out before: asking again is cheap, and the answer follows the roads, the places and the clocks. */
  const read = new Set();
  let generation = 0;

  /**
   * The unlisted spawns within `reach` (a circle, map pixels) of `at`, nearest first.
   * @param {{ x: number, y: number }} at @param {number} [reach] @returns {{ x: number, y: number, loc: any }[]}
   */
  function spawnsNear(at, reach = TV_SPAWN_MARK_REACH) {
    const pixels = [];
    for (let y = at.y - reach; y <= at.y + reach; y++) {
      for (let x = at.x - reach; x <= at.x + reach; x++) {
        const distance = Math.hypot(x - at.x, y - at.y);
        if (distance <= reach && inWorldGrid(x, y) && rolls(x, y) && !listed(x, y)) pixels.push({ x, y, distance });
      }
    }
    pixels.sort((a, b) => a.distance - b.distance);
    const spawns = [];
    let readsLeft = reads;
    let owed = false;
    for (const { x, y } of pixels) {
      const key = `${x},${y}`;
      if (!read.has(key)) {
        if (readsLeft === 0) {
          owed = true;
          continue;
        }
        readsLeft--;
        read.add(key);
      }
      const loc = stand(x, y);
      if (loc) spawns.push({ x, y, loc });
    }
    if (owed) generation++;
    return spawns;
  }

  return { spawnsNear, generation: () => generation };
}
