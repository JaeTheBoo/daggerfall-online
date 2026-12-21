// @ts-check
// The grades a potion is brewed at when no player made it: a caster's on its body now, and a seller's on its shelf. Each
// grade brews as a mixer of its rank, Intelligence and Luck at its apparatus, by the Potion Maker's own law (mixLaw.js),
// so no grade reaches what a player Master brews. Pure: no clock, no DOM, no network.
import { mixEffectAt, mixFactor, mixStrength } from './mixLaw.js';

/** @typedef {{ mortar: number, alembic?: number, retort?: number, calcinator?: number }} GradeTools */
/** @typedef {{ id: string, name: string, rank: number, intelligence: number, luck: number, tools: GradeTools }} PotionGrade */

/** A full set of one tier's apparatus, each at its quality. @param {number} quality @returns {GradeTools} */
const fullSet = (quality) => ({ mortar: quality, alembic: quality, retort: quality, calcinator: quality });

/**
 * The four grades, weakest first. A Novice grinds with the Apprentice Mortar and Pestle alone. The rest brew with a
 * full set of the Apprentice, Journeyman and Master apparatus.
 * @type {readonly PotionGrade[]}
 */
export const POTION_GRADES = Object.freeze([
  Object.freeze({ id: 'novice', name: 'Novice', rank: 10, intelligence: 50, luck: 50, tools: Object.freeze({ mortar: 0.5 }) }),
  Object.freeze({ id: 'apprentice', name: 'Apprentice', rank: 30, intelligence: 50, luck: 50, tools: Object.freeze(fullSet(0.5)) }),
  Object.freeze({ id: 'journeyman', name: 'Journeyman', rank: 50, intelligence: 60, luck: 50, tools: Object.freeze(fullSet(1)) }),
  Object.freeze({ id: 'expert', name: 'Expert', rank: 75, intelligence: 70, luck: 50, tools: Object.freeze(fullSet(1.2)) }),
]);
/** The best grade's place in POTION_GRADES. */
export const TOP_GRADE = POTION_GRADES.length - 1;

/**
 * A potion of one effect brewed at grade `grade` (its place in POTION_GRADES): its record, as a mix's, and its worth
 * in gold, the mixer's factor times the Mortar's quality. Null for no such grade, or an effect too weak at it to count.
 * @param {string} effectId @param {number} grade
 * @returns {{ record: { e: Array<[string, number, number]> }, value: number } | null}
 */
export function gradedPotion(effectId, grade) {
  const row = POTION_GRADES[grade];
  if (!row) return null;
  const factor = mixFactor(row);
  const effect = mixEffectAt(effectId, mixStrength(factor, row.tools.mortar), row.tools);
  if (!effect) return null;
  return { record: { e: [[effect.id, effect.magnitude, effect.rounds]] }, value: Math.floor(factor * row.tools.mortar) };
}
