// @ts-check
// The Shield spell's share of each hit. Daggerfall's Shield (Shield.cs DamageShield) takes every hit whole until its
// pool is spent, so a large pool turned whole fights away. Here the pool still sets how much one cast can take, but each
// hit gives it only a share of itself, up to a cap, and the rest lands. Share and cap grow with the caster's trained
// Alteration (spellPower.js fightingClimb). Gear is left out: its points sit above the softcap, so past 100 one gear
// point would count as four trained ones. The cap also grows with the cast's level, and at least as fast as foes' blows
// grow with the caster's level and Renown. Pure, apart from reading a caster's climb, level and Renown.

import { SKILLS } from '../skills.js';
import { SKILL_SOFT_CAP, EFFECTIVE_SKILL_MAX } from '../skillSoftcap.js';
import { LEVEL_CAP } from '../levelCap.js';
import { castingLevel } from '../mentorMode.js';
import { foeDamageGrowth } from '../heroThreat.js';
import { fightingClimb } from './spellPower.js';

/** @typedef {{ share: number, cap: number|null }} ShieldRule per cent of each hit (1..100), most points a hit or null */

/**
 * The rule's marks, each `[at Alteration 0, at 100, at the effective top]`: the share of each hit in per cent, and the
 * cap per hit in points. Between two marks each value grows in whole steps.
 */
export const SHIELD_RULE = Object.freeze({
  share: Object.freeze([30, 50, 70]),
  cap: Object.freeze([10, 20, 30]),
});

/** The cap's marks hold up to this level; each level past it adds a tenth of them. */
export const SHIELD_CAP_LEVEL_STEP = 10;

/** A Shield that takes each hit whole, as Daggerfall's does: the share of a Battlemage's Reprieve its allies get. */
export const SHIELD_WHOLE = Object.freeze({ share: 100, cap: null });

/**
 * A value along three marks at Alteration 0, at the softcap (100) and at the effective top (140), rounded down.
 * @param {ReadonlyArray<number>} marks `[at 0, at 100, at 140]`
 * @param {number} alteration an effective Alteration, already held to 0..EFFECTIVE_SKILL_MAX
 * @returns {number}
 */
function alongMarks([atZero, atSoftCap, atTop], alteration) {
  if (alteration <= SKILL_SOFT_CAP) return atZero + Math.floor(((atSoftCap - atZero) * alteration) / SKILL_SOFT_CAP);
  const past = alteration - SKILL_SOFT_CAP;
  return atSoftCap + Math.floor(((atTop - atSoftCap) * past) / (EFFECTIVE_SKILL_MAX - SKILL_SOFT_CAP));
}

/**
 * The Shield rule at an effective Alteration (trained 200 reads 140) and a cast's level. Up to level 10 the cap is its
 * mark; past it the mark times level / 10, or times the growth of foes' blows where that is more.
 * @param {number} alteration effective Alteration; held to 0..EFFECTIVE_SKILL_MAX
 * @param {number} [level] the cast's level; held to 1..LEVEL_CAP
 * @param {number} [foeGrowth] how many times harder foes strike the caster (heroThreat.js foeDamageGrowth)
 * @returns {ShieldRule}
 */
export function shieldRuleOf(alteration, level = 1, foeGrowth = 1) {
  const held = Math.max(0, Math.min(EFFECTIVE_SKILL_MAX, Number.isFinite(alteration) ? alteration : 0));
  const heldLevel = Math.max(1, Math.min(LEVEL_CAP, Number.isFinite(level) ? Math.floor(level) : 1));
  const capMark = alongMarks(SHIELD_RULE.cap, held);
  const capByLevel = Math.floor((capMark * Math.max(SHIELD_CAP_LEVEL_STEP, heldLevel)) / SHIELD_CAP_LEVEL_STEP);
  const capByFoes = Number.isFinite(foeGrowth) ? Math.floor(capMark * foeGrowth) : 0;
  return { share: alongMarks(SHIELD_RULE.share, held), cap: Math.max(capByLevel, capByFoes) };
}

/**
 * The Shield rule a caster's own cast keeps: by their trained Alteration as they fight with it (mastery past 100 when
 * Master Skills is in force, the mentored value while mentoring), never their gear's, by the cast's level, and by how
 * much harder foes strike a player of that level and Renown. A foe's own Shield grows by its level alone.
 * @param {any} entity the caster's sheet; one with no skills reads Alteration 0
 * @param {number} [level] the cast's level; the caster's casting level (the mentored one while mentoring) by default
 * @returns {ShieldRule}
 */
export const shieldRuleFor = (entity, level = castingLevel(entity)) =>
  shieldRuleOf(fightingClimb(entity, SKILLS.Alteration), level, foeDamageGrowth(entity, level));

/**
 * A rule as data from elsewhere (a save, a gift's frame) checked: a whole share of 1..100 and a whole cap of 1 or more,
 * or null for none.
 * @param {unknown} rule
 * @returns {ShieldRule|null} the rule, or null when it is not one
 */
export function validShieldRule(rule) {
  if (!rule || typeof rule !== 'object') return null;
  const { share, cap } = /** @type {{ share?: unknown, cap?: unknown }} */ (rule);
  if (!Number.isInteger(share) || /** @type {number} */ (share) < 1 || /** @type {number} */ (share) > 100) return null;
  if (cap != null && (!Number.isInteger(cap) || /** @type {number} */ (cap) < 1)) return null;
  return { share: /** @type {number} */ (share), cap: cap == null ? null : /** @type {number} */ (cap) };
}

/**
 * The stronger of two rules, part by part: what a pool keeps when a second Shield merges into it.
 * @param {ShieldRule} first @param {ShieldRule} second
 * @returns {ShieldRule}
 */
export function strongerShieldRule(first, second) {
  const cap = first.cap == null || second.cap == null ? null : Math.max(first.cap, second.cap);
  return { share: Math.max(first.share, second.share), cap };
}

/**
 * What one hit gives a Shield's pool: its share of the hit, held to the cap and to the room left in the pool. A hit that
 * fills the room empties the pool (`spent` is all of it), as Daggerfall busts a pool its hit zeroes exactly.
 * @param {number} hit the damage that reached the Shield @param {number} remaining the pool's points left
 * @param {ShieldRule} rule the pool's rule
 * @param {number} [soak] the damage one pool point takes (above 1 a pool that lasts longer)
 * @returns {{ taken: number, spent: number }} `taken` the damage the pool took off the hit, `spent` the pool points used
 */
export function shieldTake(hit, remaining, rule, soak = 1) {
  if (!(hit > 0) || !(remaining > 0)) return { taken: 0, spent: 0 };
  const offered = Math.min(hit, (hit * rule.share) / 100, rule.cap ?? Infinity);
  const room = remaining * soak;
  if (room <= offered) return { taken: Math.min(hit, Math.round(room)), spent: remaining };
  // a whole hit stays exact, so a hit no larger than the pool lands nothing at all
  const taken = offered >= hit ? hit : Math.round(offered);
  return { taken, spent: taken / soak };
}
