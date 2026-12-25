// @ts-check
// The least a purchase costs, held by the home in both modes, where it only watches too. A page marks what a counter
// sold it with the price paid and the value it was priced on (tradeModes.js markCounterBought). A lot marked under the
// least any counter could ask is charged that least, or refused where the character does not hold the gold. No honest
// price is under it, so a page that priced its own purchase is never touched.
import { countGold, applyChange } from '../../src/net/realm/homeChange.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { TRANSPORT_HORSE, TRANSPORT_SMALL_CART } from '../../src/systems/item/itemTemplates.js';

/**
 * The least any shop asks, as a share of a piece's value: the poorest shop, the best haggler, the region's index and the
 * town's factor each at its floor, and a festival's half. A test holds it under every price at those terms.
 */
export const COUNTER_LEAST_SHARE = 0.035;
/** The same of a horse and a wagon, which only a town's yards sell, at one quality and one index. */
export const YARD_LEAST_SHARE = 0.375;
/** The least any counter asks for one piece, whatever its value (tradeModes.js MIN_PRICE_PER_PIECE). */
export const PIECE_LEAST_GOLD = 1;
/** The flag a purchase charged to the least is counted by. */
export const COUNTER_FLOOR_FLAG = 'counter-floor';
/**
 * @typedef {{ cost: number, owed: number, each: number, key?: string, n?: number }} FloorCharge what an arrival costs in
 *   all, the part its page did not pay, what one of it comes to, and a stack's kind and count.
 */

const YARD_TEMPLATES = Object.freeze([TRANSPORT_HORSE, TRANSPORT_SMALL_CART]);
const isCount = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;

/** Whether `item` is marked as bought at a counter, with what was paid for one and the value it was priced on. A
 *  caravan's counter names no price paid, so its pieces are none. @param {any} item */
const isPricedPurchase = (item) => item?.counterBought === true && isCount(item.counterPaid) && isCount(item.counterValue);

/** The least any counter asks for `count` of `item`, before the lot is rounded: read off the value it was bought at,
 *  so work put into the piece since is no part of it. @param {any} item @param {number} count */
function leastShareOf(item, count) {
  const value = Math.min(itemWorth({ ...item, stackCount: 1 }), item.counterValue);
  return value * count * (YARD_TEMPLATES.includes(item.templateIndex) ? YARD_LEAST_SHARE : COUNTER_LEAST_SHARE);
}
/** What the page paid for the `count` pieces of `arrival` the home does not hold. A page names what it paid (`pay`) for
 *  the pieces new to its own count, so where the home's count is behind, the rest are read at the mark's price.
 *  @param {any} arrival @param {number} count */
const paidOf = (arrival, count) => (isCount(arrival.pay) && arrival.pay > 0 ? Math.max(arrival.pay, arrival.it.counterPaid * count) : 0);
/** `shares` of a price as the least a counter asks for `count` pieces. @param {number} count @param {number} shares */
const leastGold = (count, shares) => Math.max(count * PIECE_LEAST_GOLD, Math.floor(shares));

/**
 * The purchases among a frame's `arrivals` marked under the least any counter asks, weighed as one lot, since a lot's
 * price is shared out over its pieces. `asks` are those no record explains (homeStock.js stockAsksOf), `wants` the
 * stock's word on each, whose higher price stands, and `gold` what is held: a purchase past it is `short`, and refused.
 * @param {any[]} arrivals @param {{ i: string, ask: { s?: string, n?: number } }[]} asks
 * @param {{ i: string, got: boolean | null, cost: number }[]} wants @param {number} gold
 * @returns {{ charges: Map<string, FloorCharge>, short: Set<string> }}
 */
export function counterFloors(arrivals, asks, wants, gold) {
  /** @type {Map<string, FloorCharge>} */
  const charges = new Map();
  /** @type {Set<string>} */
  const short = new Set();
  const byId = new Map(arrivals.map((arrival) => [arrival.i, arrival]));
  const lot = asks.flatMap(({ i, ask }) => {
    const arrival = byId.get(i);
    if (!isPricedPurchase(arrival?.it)) return [];
    const count = ask.n ?? 1;
    return [{ i, ask, count, paid: paidOf(arrival, count), share: leastShareOf(arrival.it, count) }];
  });
  const sumOf = (/** @type {(piece: (typeof lot)[number]) => number} */ part) => lot.reduce((sum, piece) => sum + part(piece), 0);
  let missing = leastGold(sumOf((piece) => piece.count), sumOf((piece) => piece.share)) - sumOf((piece) => piece.paid);
  if (!(missing > 0)) return { charges, short };
  const stockCostOf = new Map(wants.filter((want) => want.got === true).map((want) => [want.i, want.cost]));
  let left = gold - [...stockCostOf].reduce((sum, [i, cost]) => sum + (lot.some((piece) => piece.i === i) ? 0 : cost), 0);
  for (const { i, ask, count, paid, share } of lot) {
    const under = Math.min(missing, Math.max(0, leastGold(count, share) - paid));
    const cost = Math.max(paid + under, stockCostOf.get(i) ?? 0);
    missing -= under;
    if (under > 0 && cost > left) {
      short.add(i);
      continue;
    }
    left -= cost;
    if (under > 0) charges.set(i, { cost, owed: cost - paid, each: Math.ceil(cost / count), ...(ask.s ? { key: ask.s, n: count } : {}) });
  }
  return { charges, short };
}

/**
 * `owed` gold taken off character `h` for purchases its page did not pay for: off the home's count at once, coin first
 * and then paper, and told as a numbered change, so a save the page takes before it applies the change holds it too.
 * Answers the change to tell, or null for none.
 * @param {any} home @param {any} h @param {number} owed
 */
export function counterCharged(home, h, owed) {
  if (!(owed > 0)) return null;
  const save = JSON.parse(h.save);
  const coinHeld = countGold(save).c + (isCount(h.owned.pc) ? h.owned.pc : 0) - home._paidOut(h);
  const coin = Math.min(owed, Math.max(0, coinHeld));
  const paper = owed - coin;
  if (paper > 0) h.save = JSON.stringify(applyChange(save, { p: -paper }).save);
  if (coin > 0) h.owned.pd = home._paidOut(h) + coin;
  console.log(`gains: ${h.id} counter floor: charged ${owed} for a purchase told under the least a counter asks`);
  return home._change(h.owned, { ...(coin > 0 ? { c: -coin } : {}), ...(paper > 0 ? { p: -paper } : {}) });
}
