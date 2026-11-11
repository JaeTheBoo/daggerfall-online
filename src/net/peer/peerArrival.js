// @ts-check
// A crowd met all at once - a city walked into, a room joined - had every player's figure built in the one frame, and
// the screen stood still for it. The newcomers are let onto the screen a few a frame, the nearest first. One not yet
// let in stands nowhere on this screen, as a player past the draw distance does. A frame with no more newcomers than
// the count lets every one in at once, so a street's comings and goings are as they were.

/** The newcomers a frame lets onto the screen. */
export const ARRIVALS_A_FRAME = 8;
/** The spreading's switch and its count, a measurement's to turn. */
export const PEER_ARRIVAL = { on: true, aFrame: ARRIVALS_A_FRAME };

/**
 * THE DOOR - `admit(list, me, at, gone)`: of the frame's `list` (each `{ id }`, standing at `at(peer)` - [x, y, z], or
 * null), those on the screen: every one let in before and, of the newcomers, the count nearest `me` on the ground - a
 * tie, or no place of mine, by the list's order. `list` itself when nobody waits, else a list refilled each frame, in
 * the list's order; the ids of those left waiting are added to `gone`. One gone from the list is a newcomer when they
 * come back.
 */
export function createPeerArrival() {
  /** @type {Set<any>} */
  const here = new Set();
  /** @type {Set<any>} */
  const now = new Set();
  /** @type {any[]} */
  const late = [];
  /** @type {any[]} */
  const out = [];
  /** @type {Map<any, number>} */
  const far = new Map();
  return {
    /**
     * @template {{ id: any }} P
     * @param {P[]} list
     * @param {ArrayLike<number>|null} me
     * @param {(p: P) => ArrayLike<number>|null} at
     * @param {Set<any>} [gone]
     * @returns {P[]}
     */
    admit(list, me, at, gone) {
      if (!PEER_ARRIVAL.on) {
        here.clear();
        return list;
      }
      late.length = 0;
      let known = 0;
      for (const p of list) {
        if (here.has(p.id)) known++;
        else late.push(p);
      }
      if (!late.length && known === here.size) return list;
      const room = Math.max(1, PEER_ARRIVAL.aFrame | 0);
      if (late.length <= room) {
        const left = known !== here.size;
        if (left) here.clear();
        for (const p of left ? list : late) here.add(p.id);
        late.length = 0;
        return list;
      }
      far.clear();
      for (const p of late) {
        const f = me ? at(p) : null;
        far.set(p, !me ? 0 : f ? (f[0] - me[0]) ** 2 + (f[2] - me[2]) ** 2 : Number.MAX_VALUE);
      }
      late.sort((a, b) => /** @type {number} */ (far.get(a)) - /** @type {number} */ (far.get(b)));
      now.clear();
      for (let i = 0; i < room; i++) now.add(late[i].id);
      out.length = 0;
      for (const p of list) {
        if (here.has(p.id) || now.has(p.id)) out.push(p);
        else gone?.add(p.id);
      }
      here.clear();
      for (const p of out) here.add(p.id);
      late.length = 0;
      far.clear();
      return out;
    },
    /** How many are on the screen by the last frame's word (the tests' window). */
    get size() {
      return here.size;
    },
  };
}
