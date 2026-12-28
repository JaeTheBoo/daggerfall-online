// @ts-check
// Identify all: one press puts every unidentified piece of the pack on an Identify counter, for the counter's own price
// and confirm. Both skins' counters read this law (enhanced/enhancedTrade.js, native/nativeTrade.js). A departure from
// DFU, which stages one piece a click (DaggerfallTradeWindow.LocalItemListScroller_OnItemClick).
import { itemIsIdentified } from '../systems/item/itemKnown.js';
import { isSummoned } from '../systems/inventory.js';
import { questTransferRefused } from '../systems/item/itemTransfer.js';
import { serviceServed } from '../systems/counterServiceAsk.js';
import { identifyPassServed } from '../systems/identifyAsk.js';
import { PIECE_UID_RE } from '../net/realm/pieceBookShape.js';
import { DEED_IDENTIFY_MOST } from '../net/gsDeedLaw.js';
import { t } from '../systems/textManager.js';

/** The press as the enhanced counter's footer says it, with how many pieces it covers. @param {number} n */
export const identifyAllText = (n) => t('trade.counter.identifyAll', 'Identify all ({n})', { n });

/** The press as the classic counter's stone button says it, over the panel's own IDENTIFY: 31 native pixels wide. */
export const identifyAllShortText = () => t('trade.counter.all', 'ALL');

/** @param {any} item */
const hasRealmId = (item) => typeof item?.uid === 'string' && PIECE_UID_RE.test(item.uid);

/**
 * What Identify all has to work on: `toStage`, the pack's pieces it puts on the counter, and `count`, those and
 * the unidentified ones already there. A worn piece stays worn.
 * @param {any[]} packItems the live pack @param {any[]} staged the pieces on the counter
 * @param {{ isEquipped?: (item: any) => boolean, getQuest?: ((uid: any) => any) | null, usingIdentifySpell?: boolean }} hooks
 * @returns {{ toStage: any[], count: number }}
 */
export function identifyAllLot(packItems, staged, { isEquipped = () => false, getQuest = null, usingIdentifySpell = false } = {}) {
  // Where the realm identifies the lot, one piece it holds no id for yet has the whole lot refused: such a piece stays.
  const realmIdentifies = usingIdentifySpell ? identifyPassServed() : serviceServed('Identify');
  // The counter's own click refuses these two (DaggerfallInventoryWindow.TransferItem).
  const mustStay = (/** @type {any} */ item) =>
    isSummoned(item) || questTransferRefused(item, /** @type {any} */ ({ fromLocal: true, getQuest, trade: true }));
  const toStage = packItems.filter(
    (item) => !itemIsIdentified(item) && !isEquipped(item) && !mustStay(item) && (!realmIdentifies || hasRealmId(item)),
  );
  // A spell's pass is one deed, which names only so many pieces; the paid service goes in parts.
  if (usingIdentifySpell && realmIdentifies) toStage.splice(Math.max(0, DEED_IDENTIFY_MOST - staged.length));
  return { toStage, count: toStage.length + staged.filter((item) => !itemIsIdentified(item)).length };
}
