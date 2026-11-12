// @ts-check
// The pieces a character left standing in the world: a pitched camp's gear, a campfire's kit, a light set down. Each
// is the character's still and comes back to the pack as itself, so the pools that stand them hand them here, and the
// pack watch tells their wear with the pack's (packWatch.js). A pool is listed while it has something standing.

/** @type {Set<() => any[]>} */
const pools = new Set();

/** `hand` answers a pool's standing pieces from now on. @param {() => any[]} hand */
export function standingListed(hand) {
  pools.add(hand);
}
/** A pool that stands nothing more: its hand is asked no longer. @param {() => any[]} hand */
export function standingUnlisted(hand) {
  pools.delete(hand);
}
/** Every piece standing now. A pool that fails hands none. */
export function standingPieces() {
  /** @type {any[]} */
  const out = [];
  for (const hand of pools) {
    try {
      for (const it of hand() ?? []) if (it && typeof it === 'object') out.push(it);
    } catch {
      // a pool torn down mid-read stands nothing
    }
  }
  return out;
}
