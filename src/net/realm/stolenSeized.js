// @ts-check
// The court's confiscation of stolen goods (systems/court.js confiscateStolen) on a save the home holds: every piece
// the theft's mark rides is taken from the pack and the bag, the lit light's index kept on the record it names, and
// the bag's goods put in the pack, stacked as the page stacks them, when no bag is left to carry them. A worn piece
// goes with its slot, which rides the piece itself. Pure: the home (server/src/homeLaw.js lawSeized) and the tests
// run it.
import { isStolen } from '../../systems/stolenGoods.js';
import { hasBag } from '../bagLaw.js';
import { addItem } from '../../systems/inventory.js';
import { PIECE_UID_RE } from './pieceBookShape.js';

/**
 * Save `save`, in place, with its stolen pieces taken. Answers the ids of the pieces taken that carry one, and how many
 * records were taken. @param {any} save @returns {{ ids: string[], n: number }}
 */
export function stolenSeized(save) {
  /** @type {string[]} */
  const ids = [];
  let n = 0;
  if (!save || typeof save !== 'object') return { ids, n };
  for (const key of ['items', 'bagItems']) {
    const list = save[key];
    if (!Array.isArray(list)) continue;
    const at = ids.length;
    for (let i = list.length - 1; i >= 0; i--) {
      if (!isStolen(list[i])) continue;
      const lit = Number.isSafeInteger(save.lightSourceIndex) ? save.lightSourceIndex : -1;
      if (key === 'items' && lit === i) save.lightSourceIndex = -1;
      else if (key === 'items' && lit > i) save.lightSourceIndex = lit - 1;
      const [it] = list.splice(i, 1);
      n++;
      if (typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid)) ids.splice(at, 0, it.uid);
    }
  }
  if (n && Array.isArray(save.bagItems) && save.bagItems.length && !hasBag(save.items)) {
    if (!Array.isArray(save.items)) save.items = [];
    for (const it of save.bagItems.splice(0)) addItem(save.items, it, 'back');
  }
  return { ids, n };
}
