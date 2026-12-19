// @ts-check
// The carry limit on a take a body's or a pile's authority grants (game-server/src/lootCarry.js keeps each seat's
// grants between reads of its record). A take lands only as far as the character can carry it: what its pack and purse
// weigh, with what was granted since its record was read, under its strength's limit and its wagon's free room. A
// claim does not say whether a piece went to the pack or the wagon, so the two are one room. The page refuses past its
// own pack's limit first (item/itemTransfer.js planTake); this is the authority's check of the same law.
import { canHoldAmount, carriedWeight, pieceKg, totalWeight } from '../inventory.js';
import { entityMaxEncumbrance } from '../../combat/formulas.js';
import { activeWagonKind, wagonKgLimitOf } from '../wagon/wagonKinds.js';

/** Why an authority refused a take for its weight, as the game server tells it to the page (`n` of a `loot` frame). */
export const LOOT_CARRY_WHY = 'heavy';

/**
 * The free room of the wagon the character `sheet` drives, in kg: its kind's capacity past what it holds, or none for
 * a character with no wagon.
 * @param {any} sheet
 * @returns {number}
 */
export function wagonRoomKg(sheet) {
  const kind = activeWagonKind(sheet?.items ?? []);
  if (!kind) return 0;
  return Math.max(0, wagonKgLimitOf(kind) - totalWeight(sheet.wagonItems ?? []));
}

/**
 * How many of `wanted` units of `piece` the character `sheet` can take, with `grantedKg` granted to it since the sheet
 * was read. DFU's CanCarryAmount, in its own gold-piece arithmetic (inventory.js canHoldAmount), over the pack's limit
 * and the wagon's free room. A weightless piece always fits. Never fewer than none.
 * @param {any} sheet @param {any} piece @param {number} wanted @param {number} grantedKg
 * @returns {number}
 */
export function carryRoom(sheet, piece, wanted, grantedKg) {
  const capacityKg = entityMaxEncumbrance(sheet) + wagonRoomKg(sheet);
  const loadKg = carriedWeight(sheet) + grantedKg;
  return Math.max(0, canHoldAmount(wanted, pieceKg(piece, 1), capacityKg, loadKg));
}
