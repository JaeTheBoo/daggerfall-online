// @ts-check
// A special gem in a piece's socket. The socket's word is the gem's id and the id of its record ('fire-opal:<16 hex>'),
// so a set gem still names the one record the account service keeps of it, and a copied one names it twice. A leaf: the
// ladder, the item law, the judge and every reader of an effect ask here.
import { PROVENANCE_RE } from '../../net/recipeLaw.js';
import { specialGemById } from '../../net/specialGemLaw.js';

/** @typedef {import('../../net/specialGemLaw.js').SpecialGem} SpecialGem */
/** A special gem set in a piece: the gem, its record's id, and the place of its socket.
 *  @typedef {{ gem: SpecialGem, record: string, at: number }} SetGem */

/** Between the gem and its record in a socket's word. */
const MARK = ':';

/** A socket's word for a gem and its record. @param {string} id the gem's id @param {string} record */
export const setGemValue = (id, record) => `${id}${MARK}${record}`;

/** The gem and the record a socket's word names, or null for an empty socket, an ordinary gem and no word of ours.
 *  @param {unknown} value @returns {{ gem: SpecialGem, record: string } | null} */
export function readSetGem(value) {
  if (typeof value !== 'string') return null;
  const mark = value.indexOf(MARK);
  const gem = mark > 0 ? specialGemById(value.slice(0, mark)) : null;
  const record = value.slice(mark + 1);
  return gem && PROVENANCE_RE.test(record) ? { gem, record } : null;
}

/** The special gems set in a piece, in its sockets' order. @param {any} item @returns {SetGem[]} */
export const setGemsIn = (item) =>
  (Array.isArray(item?.sockets) ? item.sockets : []).flatMap(
    (/** @type {unknown} */ value, /** @type {number} */ at) => {
      const held = readSetGem(value);
      return held ? [{ ...held, at }] : [];
    },
  );
