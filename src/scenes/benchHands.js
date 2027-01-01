// @ts-check
// What the hosts of the jeweler's bench share (scenes/socketBenchHost.js, scenes/refineBenchHost.js): whether the same
// character still plays when an answer comes, and pieces out of the pack while the service is asked for them.
import { characterIdOf } from '../systems/characterId.js';

/** Remembers whose hands these are. The answer says whether the same character still plays, with the same pack.
 *  @param {any} player @returns {() => boolean} */
export function sameHands(player) {
  const pack = player.items;
  const owner = characterIdOf(player);
  return () => pack === player.items && owner === characterIdOf(player);
}

/** Pieces that leave the pack while an act is asked, and come back to their places if it is refused. Each of the two may
 *  be called again and then does nothing.
 * @param {any[]} pack @param {readonly any[]} items @returns {{ takeOut: () => void, putBack: () => void }} */
export function packHold(pack, items) {
  /** @type {{ item: any, from: number }[]} */
  let out = [];
  return {
    takeOut() {
      if (out.length) return;
      for (const item of items) {
        const from = pack.indexOf(item);
        if (from < 0) continue;
        pack.splice(from, 1);
        out.push({ item, from });
      }
    },
    putBack() {
      for (const { item, from } of out.reverse()) pack.splice(Math.min(from, pack.length), 0, item);
      out = [];
    },
  };
}
