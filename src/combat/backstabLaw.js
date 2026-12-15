// @ts-check
// A blow that lands on a foe's back always adds flat damage from the Backstabbing skill, read as the character sheet
// shows it (trained points plus gear). The bonus joins the blow's roll, so a critical strike multiplies it like the rest
// of the roll. Gear can raise the skill past 200 without end, so points past 100 and past 200 count for less.
// A departure from DFU's FormulaHelper.CalculateBackstabChance and CalculateBackstabDamage, which make the skill a chance
// of triple damage and add it to the chance to hit.

/** The damage a backstab adds for each counted point of Backstabbing. */
export const BACKSTAB_DAMAGE_PER_POINT = 0.8;

/** The skill's bands: each starts at `from`, and a point inside it counts as `share` of a point. */
export const BACKSTAB_SKILL_BANDS = Object.freeze([
  Object.freeze({ from: 0, share: 1 }),
  Object.freeze({ from: 100, share: 0.5 }),
  Object.freeze({ from: 200, share: 0.25 }),
]);

/**
 * The counted points of a Backstabbing value: each point at its band's share.
 * @param {number} backstabSkill the skill as the sheet shows it, 0 and up
 * @returns {number} the counted points, 0 for no skill (a fraction is kept)
 */
export function backstabPoints(backstabSkill) {
  const skill = Number.isFinite(backstabSkill) ? Math.max(0, backstabSkill) : 0;
  let points = 0;
  BACKSTAB_SKILL_BANDS.forEach((band, index) => {
    const bandEnd = BACKSTAB_SKILL_BANDS[index + 1]?.from ?? Infinity;
    if (skill > band.from) points += (Math.min(skill, bandEnd) - band.from) * band.share;
  });
  return points;
}

/**
 * The whole damage a backstab adds to a blow's roll at a Backstabbing value.
 * @param {number} backstabSkill the skill as the sheet shows it, 0 and up
 * @returns {number} the added damage, a whole number, 0 for no skill
 */
export const backstabBonus = (backstabSkill) => Math.round(backstabPoints(backstabSkill) * BACKSTAB_DAMAGE_PER_POINT);
