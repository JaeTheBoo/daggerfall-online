// A character's sky for a play test: the Firmament's tree packed as the account service keeps it
// (src/net/firmament/firmamentLaw.js packTree), reaching the stars that carry the channels a scenario names.
import { FIRM_NODES, START_KEYS } from '../../src/net/firmament/firmamentTree.js';
import { pathTo, packTree } from '../../src/net/firmament/firmamentLaw.js';

/**
 * A sky packed: from the first sign that reaches them, the nearest star that carries each of `wants`
 * (`[channel, sign]`), one star more each time a channel is named again. Null where no sign reaches them all.
 * @param {[string, number][]} wants
 */
export function skyWith(wants) {
  for (const start of START_KEYS) {
    let tree = { start, keys: /** @type {string[]} */ ([]) };
    let ok = true;
    for (const [want, sign] of wants) {
      let best = null;
      for (const [key, node] of FIRM_NODES) {
        if (!(node.stats?.[want] * sign > 0)) continue;
        const path = pathTo(tree, key);
        if (path.length && (!best || path.length < best.length)) best = path;
      }
      if (!best) {
        ok = false;
        break;
      }
      tree = { start, keys: [...tree.keys, ...best] };
    }
    if (ok) return packTree(tree);
  }
  return null;
}
