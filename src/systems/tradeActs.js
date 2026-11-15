// @ts-check
// A paid repair and a paid identification as realm acts (net/realm/actKinds.js `repair`, `identify`), judged on the
// server's copy of the character: each piece named by its id must stand in the save, damaged for a repair and not
// known for an identification, and the price the counter asked (`g`) is taken from the save's own gold. That price is
// the page's counter law (tradeModes.js tradeCost, getTradePrice), which reads the region's index, the town's and the
// seat's factors and a guild's discount, none of them the save's; so the judge holds it to a floor it reads off the
// pieces themselves at the shop's quality, as the stock holds a shelf's price (game-server/src/stockRolls.js).
import { totalGoldAmount, deductGold } from './court.js';
import { actPlaceOf } from './actPlace.js';
import { calculateItemRepairCost, isBeingRepaired } from './repairService.js';
import { calculateItemIdentifyCost, itemIsIdentified } from './tradeModes.js';
import { calculateTradePrice, ONLINE_HAGGLE_MAX } from './shopStock.js';
import { itemValueOf } from './item/itemTemplates.js';
import { getHolidayId, HOLIDAYS } from './holidays.js';
import { shopMinutes } from './spell/spellPrices.js';
import { t } from './textManager.js';

/** The acts a counter's paid services are, by the trade window's mode. */
export const SERVICE_ACTS = Object.freeze({ Repair: 'repair', Identify: 'identify' });
/** The least a service costs: this share of what the best haggler pays at the shop's quality on the base index. */
export const SERVICE_FLOOR_SHARE = 0.15;
/** The shop's quality where the files name none: the lowest, the cheapest any counter asks. */
const LOWEST_QUALITY = 1;
const DAY_MINUTES = 24 * 60;
const BEST = Object.freeze({ mercantile: ONLINE_HAGGLE_MAX, personality: ONLINE_HAGGLE_MAX });

const DONE = Object.freeze({ ok: true, text: '' });
const no = (/** @type {string} */ text) => ({ ok: false, text });
const refused = () => no(t('realm.act.refused', 'The realm refused this change. Try again later.'));
const unheldText = () => t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.');
const cheapText = () => t('realm.service.cheap', 'The realm refused that price for this work.');
const poorText = () => t('realm.service.poor', 'You do not have enough gold.');

/** Does the Witches Festival free an identification on a day about `minute` in `region`? The page's sky and the
 *  server's may stand either side of midnight. @param {number} minute @param {number} region */
function festival(minute, region) {
  return [-DAY_MINUTES, 0, DAY_MINUTES].some((d) => getHolidayId(minute + d, region) === HOLIDAYS.Witches_Festival);
}

/**
 * The least act `k` costs for `pieces` at a shop of `quality` in `region` at `minute`: each piece's own work, haggled
 * by the best haggler, times SERVICE_FLOOR_SHARE.
 * @param {string} k @param {any[]} pieces @param {number} quality @param {number} region @param {number} minute
 */
export function serviceFloor(k, pieces, quality, region, minute) {
  if (k === 'identify' && festival(minute, region)) return 0;
  let floor = 0;
  for (const it of pieces) {
    const stack = Math.max(1, Math.trunc(Number(it?.stackCount) || 1));
    const cost =
      k === 'repair'
        ? calculateItemRepairCost(itemValueOf(it), quality, it.currentCondition ?? 0, it.maxCondition ?? 0)
        : calculateItemIdentifyCost(Math.max(0, Number(it?.value) || 0));
    // a repair haggles as a purchase; an identification's cost is its price
    const haggled = k === 'repair' ? calculateTradePrice(cost, quality, BEST, false, { online: true }) : cost;
    floor += Math.floor(haggled * SERVICE_FLOOR_SHARE) * stack;
  }
  return floor;
}

/** The pieces the save holds by the ids `u`, each once, in the pack or left at a shop, or null. @param {any} entity @param {unknown} u */
function piecesOf(entity, u) {
  if (!Array.isArray(u) || new Set(u).size !== u.length) return null;
  const held = new Map([...(entity.items ?? []), ...(entity.otherItems ?? [])].filter((it) => typeof it?.uid === 'string').map((it) => [it.uid, it]));
  const out = u.map((id) => held.get(id) ?? null);
  return out.every(Boolean) ? out : null;
}

/** Act `k`'s rule: the pieces it names, their state, the price's floor, then the gold. @param {string} k @param {any} entity @param {any} a */
function serviceRule(k, entity, a) {
  const place = actPlaceOf(a);
  if (place === false || (place && place.kind !== 'interior')) return refused();
  const pieces = piecesOf(entity, a.u);
  if (!pieces) return no(unheldText());
  const open = k === 'repair'
    ? (/** @type {any} */ it) => (it.currentCondition ?? 0) < (it.maxCondition ?? 0) && !isBeingRepaired(it)
    : (/** @type {any} */ it) => !itemIsIdentified(it);
  if (!pieces.every(open)) return refused();
  const quality = place?.building?.quality ?? LOWEST_QUALITY;
  if (a.g < serviceFloor(k, pieces, quality, place?.regionIndex ?? 0, shopMinutes())) return no(cheapText());
  if (totalGoldAmount(entity) < a.g) return no(poorText());
  if (a.g > 0) deductGold(entity, a.g);
  // what an identification buys is the pieces known, laid by the home with the answer (craftBook.js craftMoved)
  if (k === 'identify') for (const it of pieces) it.isIdentified = true;
  return DONE;
}

/** The services' rules (realmActRules.js ACT_RULES). */
export const TRADE_RULES = Object.freeze({
  repair: (/** @type {any} */ entity, /** @type {any} */ a) => serviceRule('repair', entity, a),
  identify: (/** @type {any} */ entity, /** @type {any} */ a) => serviceRule('identify', entity, a),
});
