// @ts-check
// The game server's events that lay a piece, or a mark on one, in the save a character's home holds
// (server/src/homeServedPieces.js): a soul its trap took as the foe fell (`soul`), and a Create Item's piece picked
// for a cast the server saw land (`conj`). The game server rolled or saw each, so the home lays what the event says and
// the page shows it; a page's own copy of the same is a change of power or a piece from nothing, put back. Pure, so
// the relay's door, the game server's feed, the home and the page read one law.
import { CREATE_ITEM_ROWS } from '../../systems/createItemRows.js';

/** The kinds of served-piece event. */
export const SERVED_PIECE_KINDS = Object.freeze(['soul', 'conj']);

/** The highest foe kind a soul may name: past every mobile id the item law knows (itemLaw.js soulLawful). */
export const SOUL_KIND_MAX = 1023;

const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;

/**
 * Whether `ev` is a served-piece event: a soul names the foe's kind and whether the trap's roll took it; a conjured
 * piece its row (`x`) and the rounds it lasts (`r`).
 * @param {any} ev
 */
export function servedPieceValid(ev) {
  if (!ev || typeof ev !== 'object' || !SERVED_PIECE_KINDS.includes(ev.k)) return false;
  if (ev.k === 'soul') return whole(ev.t) && ev.t <= SOUL_KIND_MAX && (ev.ok === 0 || ev.ok === 1);
  if (ev.k === 'conj') return whole(ev.x) && ev.x < CREATE_ITEM_ROWS.length && whole(ev.r);
  return false;
}

const UID_RE = /^[0-9a-f]{16}$/;

/**
 * The pieces a change adds (`m`) put in `target`'s pack, in place: each the home minted, by its id, once. Answers how
 * many went in. @param {any} target @param {any} ch
 */
export function servedPiecesAdded(target, ch) {
  if (!Array.isArray(ch?.m) || !target || typeof target !== 'object') return 0;
  const items = Array.isArray(target.items) ? target.items : (target.items = []);
  let n = 0;
  for (const it of ch.m) {
    if (!it || typeof it !== 'object' || typeof it.uid !== 'string' || !UID_RE.test(it.uid)) continue;
    if (items.some((x) => x?.uid === it.uid)) continue;
    items.push(JSON.parse(JSON.stringify(it)));
    n++;
  }
  return n;
}
