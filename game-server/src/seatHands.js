// The hands a seat's sheet holds, as the page's two-hands law reads them (src/combat/twoHands/handsLaw.js): a pair swings
// a flurry, each blow after the first FLURRY_FROM_FRAME frames sooner, so its floor is the pair's.
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { isShieldTemplate } from '../../src/systems/armorMaterials.js';
import { handDesc } from '../../src/combat/playerWeapon.js';
import { handsModeOf, HANDS_MODE } from '../../src/combat/twoHands/handsLaw.js';
import { SWING_FLOOR_S } from '../../src/characters/weaponStates.js';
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

/** Each sheet's floor, read once: a seat's sheet is replaced, never changed, when a record is read again. */
const floors = new WeakMap();

/** The least time between two swings of the hands `sheet` holds: a pair's flurry, or one weapon's. */
export function swingFloorOf(/** @type {any} */ sheet) {
  if (!sheet || typeof sheet !== 'object') return SWING_FLOOR_S;
  let s = floors.get(sheet);
  if (s === undefined) floors.set(sheet, (s = holdsPair(sheet) ? SWING_PAIR_FLOOR_S : SWING_FLOOR_S));
  return s;
}
