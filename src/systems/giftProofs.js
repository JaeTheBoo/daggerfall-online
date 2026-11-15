// @ts-check
// The page's half of the load gifts (net/realm/giftBook.js). A save restored from before a gift is given it once, and
// the gift's mark set (save.js restorePlayer). Each piece a gift put in the pack is told here by the gift's name, so the
// pack watch asks the home for it under the kind `gift` (proofTold.js), and the home takes it in while the gift is owed.
import { GIFTS, GIFT_KIND, GIFT_GROUP, GIFT_TEMPLATES } from '../net/realm/giftBook.js';
import { proofTold } from './proofTold.js';

/** Each gift's mark as `entity` holds it now. @param {any} entity @returns {Record<string, number>} */
export function giftMarksOf(entity) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const [name, g] of Object.entries(GIFTS)) out[name] = Number.isSafeInteger(entity?.[g.mark]) ? entity[g.mark] : 0;
  return out;
}

/** The templates each gift's pieces are of. @type {Readonly<Record<string, number[]>>} */
const PIECES = Object.freeze({
  wallet: [GIFT_TEMPLATES.wallet],
  binder: [GIFT_TEMPLATES.binder, GIFT_TEMPLATES.card],
  picks: [GIFT_TEMPLATES.picks],
  stones: [GIFT_TEMPLATES.stones],
  book: [GIFT_TEMPLATES.book],
});

/**
 * The pieces of each gift whose mark rose since `before` (giftMarksOf), told by the gift's name: every record in the pack
 * of the gift's templates. A record the home holds already answers that it has it, whatever its proof says.
 * @param {any} entity @param {Record<string, number>} before
 */
export function giftsTold(entity, before) {
  const now = giftMarksOf(entity);
  const items = Array.isArray(entity?.items) ? entity.items : [];
  for (const name of Object.keys(GIFTS)) {
    if (!(now[name] > (before?.[name] ?? 0))) continue;
    for (const it of items)
      if (it?.group === GIFT_GROUP && PIECES[name].includes(it.templateIndex)) proofTold(it, GIFT_KIND, name);
  }
}
