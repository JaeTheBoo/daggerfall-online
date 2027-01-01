// @ts-check
// Which pieces of a move a character's record may not give. prepareRealmRecord (realm.js) refuses a whole move with one
// word; a move of many pieces asks here which of them that word is about, so the rest can go without them.
import { unprovedOf } from '../../src/net/realm/handOverLaw.js';
import { ledgerKeysOf } from '../../src/systems/item/itemIds.js';
import { classicPiece } from '../../src/systems/item/itemLaw.js';
import { gemsUnrecorded } from './gemRecords.js';
import { ledgerPieces, ledgerPiecesOf } from './judge.js';
import { piecesBarred } from './ledger.js';

/** The pieces of a move, and what the save said of them before they left it.
 *  @typedef {{ items: any[], twice: ReadonlySet<string>, unproved: ReadonlySet<string> }} Move */

/**
 * The pieces a move is to take out of `save`, read before it changes anything: the ledger's keys the save shows more
 * than once, and the pieces its home took in on the page's word alone.
 * @param {any} save @param {any[]} items @returns {Move}
 */
export function moveOf(save, items) {
  const seen = new Set();
  const twice = new Set();
  for (const { key } of ledgerPieces(save)) (seen.has(key) ? twice : seen).add(key);
  return { items, twice, unproved: unprovedOf(save).un };
}

/**
 * The pieces of `move` that the record's refusal `error` is about; none for a refusal of the act itself.
 * @param {any} db @param {string} char @param {string | undefined} error @param {Move} move @returns {Promise<any[]>}
 */
export async function piecesMeant(db, char, error, { items, twice, unproved }) {
  const holding = (/** @type {ReadonlySet<string>} */ keys) =>
    items.filter((item) => ledgerKeysOf(item).some((key) => keys.has(key)));
  const keys = items.flatMap(ledgerKeysOf);
  switch (error) {
    case 'piece-dupe':
    case 'piece-claimed':
      return holding(new Set([...twice, ...(await piecesBarred(db, char, keys))]));
    case 'prof-gem-new':
      return holding(new Set(await gemsUnrecorded(db, items.flatMap(ledgerPiecesOf), keys)));
    case 'piece-legacy':
      return items.filter(classicPiece);
    case 'piece-unproved':
      return items.filter((item) => unproved.has(item.uid));
    default:
      return [];
  }
}
