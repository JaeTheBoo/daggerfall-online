// SEED LANES: every random draw a dungeon's own laws make comes from a named lane of the dungeon's ids, so two clients
// draw the same numbers whatever else ran first. DFRandom is one shared generator: a law that seeds it and leaves it
// changes what the next caller draws, and the answer then depends on the order of calls. withDfSeed puts it back.
import { getSeed, setSeed } from '../../../formats/dfRandom.js';
import { hash32 } from '../../blockHash.js';
import { fnv1a } from '../../../formats/fnv1a.js';
import { utf8 } from './sha256.js';

/** Runs `fn` and puts DFRandom's state back as it was, even when `fn` throws. Answers what `fn` answers. */
export function withDfSeed(fn) {
  const saved = getSeed();
  try {
    return fn();
  } finally {
    setSeed(saved);
  }
}

/** A lane's own number from its name, so a new lane never needs a table entry. */
export const laneId = (lane) => fnv1a(utf8(String(lane)));

/**
 * The seed of a named lane for a dungeon: a plan (`plan.id`), or any object with `mapId` and `locationId`. Extra
 * integers split a lane further (a block, a marker).
 */
export function dungeonLaneSeed(dungeon, lane, ...more) {
  const ids = dungeon?.id ?? dungeon ?? {};
  return hash32(ids.mapId >>> 0, ids.locationId >>> 0, laneId(lane), ...more.map((n) => n >>> 0));
}

/** A small generator over a lane: `next()` answers [0, 1). Mulberry32 - fast, and the same on every engine. */
export function laneRandom(seed) {
  let a = seed >>> 0;
  return {
    next() {
      a = (a + 0x6d2b79f5) >>> 0;
      let mixed = a;
      mixed = Math.imul(mixed ^ (mixed >>> 15), mixed | 1);
      mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
      return ((mixed ^ (mixed >>> 14)) >>> 0) / 4294967296;
    },
    /** An integer in [lo, hi]. */
    int(lo, hi) {
      return lo + Math.floor(this.next() * (hi - lo + 1));
    },
    /** One element of a list, or null for none. */
    pick(list) {
      return list?.length ? list[Math.floor(this.next() * list.length)] : null;
    },
  };
}
