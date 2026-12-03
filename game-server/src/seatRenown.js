// @ts-check
// A Renown level that rose while its player stands in a room. The account service signs it as a renown order, and the
// page carries it down its socket (src/net/gsRenownUp.js), as it does to the relay's rooms. The main thread holds the
// identity key, so it reads this one frame after the hello: it checks the order's signature, that it names the seat's
// own account and that its level rises, and hands the level to the seat's thread (seatWords.js renowned). Every other
// frame goes to the seat's thread unread.
import { verifyOrder } from '../../src/net/identityToken.js';
import { layerLevel } from './seatLayer.js';

/** How a page's renown frame begins, as it writes it (JSON.stringify of `{ t: 'renown', order }`). */
export const RENOWN_HEAD = '{"t":"renown",';
/** The longest renown frame read: an order the page holds is at most 1024 characters (net/online.js sendRenownOrder). */
export const RENOWN_FRAME_MAX = 1100;

/**
 * The renown frames' reader for one socket, whose hello's token signed `who`: `hear(text)` answers whether `text` was a
 * renown frame, taken here; a level its order signs above the one the seat stands at is handed to `word`. One order is
 * checked at a time, and one that comes while another is checked is let go: its page sends its order again.
 * @param {{ who: any, publicKey: any, subtle: any, nowS: () => number, word: (word: { k: 'renown', lv: number }) => void }} deps
 */
export function renownHearer({ who, publicKey, subtle, nowS, word }) {
  let lv = layerLevel(who) ?? 0;
  let busy = false;
  return (/** @type {string} */ text) => {
    if (!text.startsWith(RENOWN_HEAD)) return false;
    if (busy || !publicKey || text.length > RENOWN_FRAME_MAX) return true;
    let m = null;
    try {
      m = JSON.parse(text);
    } catch {
      m = null;
    }
    if (typeof m?.order !== 'string') return true;
    busy = true;
    verifyOrder(m.order, publicKey, { subtle, nowS: nowS(), kind: 'renown' }).then(
      (r) => {
        busy = false;
        const c = r.ok ? r.claims : null;
        if (!c || c.s !== who?.s || !(c.lv > lv)) return;
        lv = c.lv;
        word({ k: 'renown', lv });
      },
      () => {
        busy = false;
      },
    );
    return true;
  };
}
