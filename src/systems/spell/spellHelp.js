// @ts-check
// What a character's gear adds to a spell that helps, and to a potion it drinks (loot/supportAffixes.js): a heal gives
// more, and an effect that only helps lasts longer. A spell given to an ally carries its caster's own share, and a
// potion takes its drinker's. The page and the game server land both by these rules. Harmful effects are never changed,
// a potion's own among them.
import { entitySupport } from '../entityMods.js';
import { APOTHECARY_MOST, HEALING_HANDS_MOST, LASTING_MOST } from '../loot/supportRules.js';
import { POTION_EFFECT_KINDS, elementalShieldElement, lastingPotionSpec, potionEffectOf } from './potionEffects.js';

/** What is added, in per cent: `more` to what a heal gives, `longer` to how long a helpful effect lasts.
 *  @typedef {{ more: number, longer: number }} SpellHelp */

/** Nothing added. @type {Readonly<SpellHelp>} */
export const NO_HELP = Object.freeze({ more: 0, longer: 0 });

/** The BENEFICIAL effect families, by DFU's classic `type,subType` key (spellEffects.js ROWS/FAMILIES): what a
 *  party mate may put on you. Cure (3), Elemental Resistance (8), Fortify Attribute (9), Heal (10, the eight stats
 *  and Health/Fatigue), Invisibility (13), Levitate (14), Light (15), Regenerate (18), Spell Absorption (20), Spell
 *  Reflection (21), Spell Resistance (22), Chameleon (23), Shadow (24), Slowfall (25), Free Action (26), Jumping
 *  (27), Climbing (28), Water Breathing (30), Water Walking (31), Shield (35), Detect (39), Comprehend Languages
 *  (44). NOT here, deliberately: Paralyze, Continuous Damage, Damage, Disintegrate, Drain, Transfer (it drains the
 *  target to heal the caster), Soul Trap, Silence, Lock/Open, Pacify/Charm, Dispel (a mate stripping your buffs),
 *  Create Item, Identify, Teleport, Morph Self. */
export const ALLY_CAST_TYPES = Object.freeze(
  new Set([3, 8, 9, 10, 13, 14, 15, 18, 20, 21, 22, 23, 24, 25, 26, 27, 28, 30, 31, 35, 39, 44]),
);

/** An effect entry that is one of the beneficial families (an empty slot, type -1, is neither). */
export const allyEffect = (/** @type {any} */ e) =>
  !!e && Number.isInteger(e.type) && e.type >= 0 && ALLY_CAST_TYPES.has(e.type);

/** Whether an effect only helps whoever it lands on: a beneficial family, or a potion's own effect of that kind. */
const onlyHelps = (/** @type {any} */ effect) =>
  allyEffect(effect) ||
  !!potionEffectOf(effect) ||
  elementalShieldElement(effect) !== null ||
  POTION_EFFECT_KINDS.includes(lastingPotionSpec(effect)?.kind ?? '');

/** What the caster's gear adds to a helpful spell of its own. @param {any} caster @returns {SpellHelp} */
export const castHelpOf = (caster) => ({
  more: entitySupport(caster, 'healingHands'),
  longer: entitySupport(caster, 'lasting'),
});

/** What the drinker's gear adds to a potion. @param {any} drinker @returns {SpellHelp} */
export function potionHelpOf(drinker) {
  const share = entitySupport(drinker, 'apothecary');
  return { more: share, longer: share };
}

/** The most a caster's gear, and a drinker's, adds. */
const MOST = Object.freeze({
  more: Math.max(HEALING_HANDS_MOST, APOTHECARY_MOST),
  longer: Math.max(LASTING_MOST, APOTHECARY_MOST),
});
/** A share that came with a spell, each number held to what gear can give. @param {any} help @returns {SpellHelp} */
export function heldSpellHelp(help) {
  const held = (/** @type {'more' | 'longer'} */ key) =>
    Number.isFinite(help?.[key]) ? Math.min(MOST[key], Math.max(0, help[key])) : 0;
  return help ? { more: held('more'), longer: held('longer') } : NO_HELP;
}

/** What a heal of `points` gives with `more` per cent added, in whole points. @param {number} points @param {number} more */
export const helpedHeal = (points, more) => (more > 0 && points > 0 ? Math.round(points * (1 + more / 100)) : points);

/** How many rounds `effect` lasts with `longer` per cent added. @param {any} effect @param {number} rounds @param {number} longer */
export const helpedRounds = (effect, rounds, longer) =>
  longer > 0 && rounds > 0 && onlyHelps(effect) ? Math.round(rounds * (1 + longer / 100)) : rounds;
