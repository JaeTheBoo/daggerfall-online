// @ts-check
// A blow that lands on a foe's back always adds damage from the Backstabbing skill, read as the character sheet shows it
// (trained points plus gear): a flat amount, or a share of the blow's own roll where that is more, so the skill keeps its
// worth on a heavy blow. The bonus joins the roll, so a critical strike multiplies it too. Gear can raise the skill past
// 200 without end, so points past 100 and 200 add less flat damage, and the share is whole at 100. A departure from DFU's
// FormulaHelper.CalculateBackstabChance and CalculateBackstabDamage: a chance of triple damage, and a term of the to-hit.

/** The flat damage a backstab adds for each counted point of Backstabbing. */
export const BACKSTAB_DAMAGE_PER_POINT = 0.8;

/** The skill's bands: each starts at `from`, and a point inside it counts as `share` of a point. */
export const BACKSTAB_SKILL_BANDS = Object.freeze([
  Object.freeze({ from: 0, share: 1 }),
  Object.freeze({ from: 100, share: 0.5 }),
  Object.freeze({ from: 200, share: 0.25 }),
]);

/** The most of its own roll a backstab adds: one and a half times the roll. */
export const BACKSTAB_ROLL_SHARE = 1.5;

/** The Backstabbing that brings the whole share of the roll. A lower skill brings its part of it. */
export const BACKSTAB_FULL_SHARE_SKILL = 100;

/** A number of 0 or more: anything below 0 or no finite number reads as 0. @param {number} value */
const atLeastZero = (value) => (Number.isFinite(value) ? Math.max(0, value) : 0);

/**
 * The counted points of a Backstabbing value: each point at its band's share.
 * @param {number} backstabSkill the skill as the sheet shows it, 0 and up
 * @returns {number} the counted points, 0 for no skill (a fraction is kept)
 */
export function backstabPoints(backstabSkill) {
  const skill = atLeastZero(backstabSkill);
  let points = 0;
  BACKSTAB_SKILL_BANDS.forEach((band, index) => {
    const bandEnd = BACKSTAB_SKILL_BANDS[index + 1]?.from ?? Infinity;
    if (skill > band.from) points += (Math.min(skill, bandEnd) - band.from) * band.share;
  });
  return points;
}

/**
 * The damage a backstab adds to a blow's roll: the skill's flat damage or its share of the roll, whichever is more.
 * @param {number} backstabSkill the skill as the sheet shows it, 0 and up
 * @param {number} rolledDamage what the blow rolled, before any critical strike
 * @returns {number} the added damage, a whole number, 0 for no skill or a blow that rolled nothing
 */
export function backstabBonus(backstabSkill, rolledDamage) {
  const rolled = atLeastZero(rolledDamage);
  if (!(rolled > 0)) return 0;
  const flatDamage = backstabPoints(backstabSkill) * BACKSTAB_DAMAGE_PER_POINT;
  const skillShare = Math.min(1, atLeastZero(backstabSkill) / BACKSTAB_FULL_SHARE_SKILL);
  return Math.round(Math.max(flatDamage, rolled * BACKSTAB_ROLL_SHARE * skillShare));
}
