// @ts-check
// How good a craft will come out, as the stations' pages show it: a box for each quality with its chance, and what can
// still change it.
import { craftQuality, QUALITY_NAMES } from '../../net/recipeLaw.js';
import { t } from '../../systems/textManager.js';

/**
 * The odds of the quality a piece is made at: the odds of the roll, moved up by the steps the craft is sure of.
 * @param {readonly number[]} odds of each quality, of 100 @param {number} steps @returns {number[]}
 */
export function oddsAfterSteps(odds, steps) {
  const made = odds.map(() => 0);
  odds.forEach((share, rolled) => {
    made[craftQuality(rolled, steps)] += share;
  });
  return made;
}

/**
 * Draws the five boxes and the facts under them.
 * @param {HTMLElement} box @param {Function} el @param {{ odds: readonly number[], facts: readonly string[] }} quality
 */
export function drawQualityBoxes(box, el, { odds, facts }) {
  const row = el('div', 'quality-boxes');
  odds.forEach((share, quality) => {
    const step = el('div', `quality-box${share ? '' : ' none'}`);
    step.append(el('b', null, `${share}%`), el('span', null, QUALITY_NAMES[quality]));
    row.append(step);
  });
  box.append(
    el('b', 'gem-head', t('prof.quality.head', 'Quality of the piece')),
    row,
    ...facts.map((fact) => el('p', 'quality-fact', fact)),
  );
}
