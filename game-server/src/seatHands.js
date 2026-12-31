// The hands a seat's sheet holds, as the page's two-hands law reads them (src/combat/twoHands/handsLaw.js): a pair swings
// a flurry, each blow after the first FLURRY_FROM_FRAME frames sooner, so its floor is the pair's.
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { isShieldTemplate } from '../../src/systems/armorMaterials.js';
import { handDesc } from '../../src/combat/playerWeapon.js';
import { handsModeOf, HANDS_MODE } from '../../src/combat/twoHands/handsLaw.js';
import { PVP_SWING_FLOOR_S, SWING_FLOOR_S } from '../../src/characters/weaponStates.js';
import { SWING_PAIR_FLOOR_S } from '../../src/net/refereeUses.js';

/** Swings a seat may bank against one foe: one in each hand. */
export const SWING_BANK = 2;

/** Whether a sheet holds a pair, a weapon in each hand, as the two-hands law reads its hands. */
export function holdsPair(/** @type {any} */ sheet) {
  try {
    const table = equipTableOf(sheet);
    const right = table?.[EQUIP_SLOTS.RightHand] ?? null;
    const left = table?.[EQUIP_SLOTS.LeftHand] ?? null;
    if (!right || !left || isShieldTemplate(left.templateIndex)) return false;
    return handsModeOf({ right: handDesc(right), left: handDesc(left) }) === HANDS_MODE.Dual;
  } catch {
    return false;
  }
}

/** How many times longer the quickest swing at another player takes. */
const BETWEEN_PLAYERS = PVP_SWING_FLOOR_S / SWING_FLOOR_S;

/**
 * The least time between two swings of the hands `sheet` holds now: a pair's flurry, or one weapon's, and longer for a
 * swing at another player. It is read afresh at each blow, since a worn set is laid on the same sheet while its seat plays
 * (seatWear.js).
 * @param {any} sheet @param {boolean} [atPlayer] whether the swing is at another player
 */
export function swingFloorOf(sheet, atPlayer = false) {
  const floor = holdsPair(sheet) ? SWING_PAIR_FLOOR_S : SWING_FLOOR_S;
  return atPlayer ? floor * BETWEEN_PLAYERS : floor;
}
