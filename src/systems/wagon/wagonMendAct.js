// @ts-check
// The Wagon Yard's mend as a realm act (net/realm/actKinds.js `wagonMend`), judged on the server's copy of the
// character: `u` names a wagon in the save's pack that is short of whole, and `g` is the price the yard asked. That
// price may be no less than the wright's own for that wagon at the yard (wagonUpkeep.js mendPrice), which reads the
// wagon alone; a wright sent out asks more. The price is taken from the save's own gold. The home then lets the wagon
// rise to whole once (pieceBook.js mendsPaid), and the page's half mends it. Pure.
import { totalGoldAmount, deductGold } from '../court.js';
import { actPlaceOf } from '../actPlace.js';
import { isWagonItem } from './wagonKinds.js';
import { mendPrice } from './wagonUpkeep.js';
import { t } from '../textManager.js';

const no = (/** @type {string} */ text) => ({ ok: false, text });
const refusedText = () => t('realm.act.refused', 'The realm refused this change. Try again later.');
const unheldText = () =>
  t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.');
const cheapText = () => t('realm.service.cheap', 'The realm refused that price for this work.');
const poorText = () => t('realm.service.poor', 'You do not have enough gold.');

/** The yard's mend: the wagon named, its want of mending, the price's floor, then the gold. @param {any} entity @param {any} a */
export function wagonMendRule(entity, a) {
  // the seat is a street's (actKinds.js SEAT_OF): a yard stands in a town's street, which the world seats in the
  // road's cell, and no dungeon holds one. A place the judge cannot read is refused
  if (actPlaceOf(a) === false) return no(refusedText());
  const w = (entity.items ?? []).find((/** @type {any} */ it) => typeof it?.uid === 'string' && it.uid === a.u);
  if (!w) return no(unheldText());
  // a wagon the save holds whole has nothing to pay for: no mend is owed it
  const floor = isWagonItem(w) ? mendPrice(w) : 0;
  if (!(floor > 0)) return no(refusedText());
  if (a.g < floor) return no(cheapText());
  if (totalGoldAmount(entity) < a.g) return no(poorText());
  deductGold(entity, a.g);
  return { ok: true, text: '' };
}

/** The yard's rules (realmActRules.js ACT_RULES). */
export const WAGON_MEND_RULES = Object.freeze({ wagonMend: wagonMendRule });
