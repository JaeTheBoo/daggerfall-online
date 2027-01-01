// @ts-check
// A node that grew back (a gathering tool's Regrowth), on the page: said at once, and stood again when its fall or its
// picking has played, so a tree is never seen to stand over its own fall.
import { t } from '../systems/textManager.js';

/** How long after its harvest is answered a node stands again, in seconds: a tree lies flat by then. */
export const REGROW_S = 2.5;

/**
 * The nodes growing back. `say` shows a line, and `restand` stands a node's place again by its key.
 * @param {{ say: (text: string) => void, restand: (key: string) => void }} host
 */
export function createNodeRegrowth({ say, restand }) {
  /** @type {{ key: string, left: number }[]} */
  let growing = [];
  return {
    /** A harvest was answered with its node grown back. @param {string} key */
    grewBack(key) {
      say(t('gather.regrown', 'It grew back. You can harvest it once more.'));
      growing.push({ key, left: REGROW_S });
    },
    /** Every frame. @param {number} dt */
    step(dt) {
      if (!growing.length) return;
      growing = growing.map(({ key, left }) => ({ key, left: left - dt }));
      const ready = growing.filter(({ left }) => left <= 0);
      growing = growing.filter(({ left }) => left > 0);
      for (const { key } of ready) restand(key);
    },
  };
}
