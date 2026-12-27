// @ts-check
// A world boss's plain blow on me, through my armour. Such a blow is a share of my own health judged on my own screen, so
// it never passes the combat formulas that armour is read in: every fight that strikes this way lands its plain blows here.
import { breachBlow } from '../combat/breachArmour.js';
import { showArmourStopped } from '../ui/hitNumbers.js';

/**
 * What a plain blow of `told` points takes from `entity` after its armour; the screen says what the armour stopped.
 * @param {any} entity the struck player @param {number} told the blow before armour @returns {number}
 */
export function throughMyArmour(entity, told) {
  const landed = breachBlow(entity, told);
  showArmourStopped(told - landed);
  return landed;
}
