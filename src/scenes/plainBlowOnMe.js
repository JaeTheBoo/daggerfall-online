// @ts-check
// A world boss's plain blow on me, through my armour. Such a blow is a share of my own health judged on my own screen, so
// it never passes the combat formulas that armour is read in: every fight that strikes this way lands its plain blows here.
import { breachBlow } from '../combat/breachArmour.js';
import { healthArmourSaved } from '../combat/armourSaved.js';
import { showArmourStopped } from '../ui/hitNumbers.js';

/**
 * What a plain blow of `told` points takes from `entity` after its armour; the screen says the health the armour saved.
 * @param {any} entity the struck player @param {number} told the blow before armour @returns {number}
 */
export function throughMyArmour(entity, told) {
  const landed = breachBlow(entity, told);
  showArmourStopped(healthArmourSaved(entity, landed, told - landed, { foeHit: false }));
  return landed;
}
