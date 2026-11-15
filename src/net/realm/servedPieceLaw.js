// @ts-check
// The game server's events that lay a piece, or a mark on one, in the save a character's home holds
// (server/src/homeServedPieces.js): a soul its trap took as the foe fell (`soul`). The game server rolled each, so the
// home lays what the event says and the page shows it; a page's own copy of the same is a change of power, put back.
// Pure, so the relay's door, the game server's feed and the home read one law.

/** The kinds of served-piece event. */
export const SERVED_PIECE_KINDS = Object.freeze(['soul']);

/** The highest foe kind a soul may name: past every mobile id the item law knows (itemLaw.js soulLawful). */
export const SOUL_KIND_MAX = 1023;

const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;

/**
 * Whether `ev` is a served-piece event: a soul names the foe's kind and whether the trap's roll took it.
 * @param {any} ev
 */
export function servedPieceValid(ev) {
  if (!ev || typeof ev !== 'object' || !SERVED_PIECE_KINDS.includes(ev.k)) return false;
  if (ev.k === 'soul') return whole(ev.t) && ev.t <= SOUL_KIND_MAX && (ev.ok === 0 || ev.ok === 1);
  return false;
}
