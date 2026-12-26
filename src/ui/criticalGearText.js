// @ts-check
// How the character sheet says what worn Critical Strike counts for, once it is past the points that count whole
// (systems/skills.js criticalGear).
import { t } from '../systems/textManager.js';
import { criticalGear, CRITICAL_GEAR_WHOLE } from '../systems/skills.js';

/** The line under Critical Strike on the sheet, or nothing while every worn point counts whole.
 *  @param {any} entity @returns {string} */
export function criticalGearText(entity) {
  const { points, counts } = criticalGear(entity);
  if (points === counts) return '';
  return t('skill.criticalGear', 'Gear past +{whole} counts a quarter: +{points} counts as +{counts}.', {
    whole: CRITICAL_GEAR_WHOLE,
    points,
    counts,
  });
}
