// @ts-check
// What the affixes that add damage (damageAffixes.js) give their wearer. The totals of everything worn (affixTotals.js)
// ride the entity's modifiers (entityMods.js `might`, and `statPct` for a share of an attribute), so a formula reads one
// number. Four kinds are the striking weapon's alone and are read off it. A blow asks blowMight for its per cent, inside
// the loot's own room (lootPowers.js lootBlow), and a spell asks spellMight, under the top of all spell damage from gear.
import { entityMight, registerEntityFold } from '../entityMods.js';
import { registerRoundKeeper } from '../inventory.js';
import { liveStat } from '../statMods.js';
import { heldTotal, wornTotals } from './affixTotals.js';
import { isDamageKind, mostDamageOf } from './damageAffixes.js';
import { OUTNUMBERED_M, outnumberedMore } from './damageRules.js';
import { foesFighting } from './foesFighting.js';
import { brawnStrength } from './lineWorth.js';

/** The kinds that a weapon carries for its own hits alone. */
const STRIKE_KINDS = Object.freeze(['brawn', 'thriftyQuiver', 'blastArrows', 'poisonArrows']);
/** The start of an attribute share's key among the totals. */
const ATTRIBUTE_KEY = 'statPct.';
/** Each spell element's name among the affixes, by its number (spellcast.js ELEMENTS). */
export const SPELL_ELEMENT_NAMES = Object.freeze(['fire', 'frost', 'poison', 'shock', 'magic']);

/** The totals of the kinds that a wearer has at all times, split into the two channels. @param {any} entity */
function damageFold(entity) {
  const counts = (/** @type {any} */ line) => isDamageKind(line?.id) && !STRIKE_KINDS.includes(line.id);
  const totals = wornTotals(entity, counts, mostDamageOf);
  if (!totals) return null;
  const entries = Object.entries(totals);
  const shares = entries.filter(([key]) => key.startsWith(ATTRIBUTE_KEY));
  return {
    might: Object.fromEntries(entries.filter(([key]) => !key.startsWith(ATTRIBUTE_KEY))),
    statPct: Object.fromEntries(shares.map(([key, share]) => [key.slice(ATTRIBUTE_KEY.length), share])),
  };
}

/** The points the weapon that struck gives of one of its own kinds. @param {any} held @param {string} id */
export const strikeMight = (held, id) => heldTotal(held, id, mostDamageOf(id));

/** The share of its shots that bow `held` keeps the arrow of, for Thrifty Quiver. @param {any} held */
export const roundsKept = (held) => strikeMight(held, 'thriftyQuiver') / 100;

/** What Outnumbered adds now, in per cent. @param {any} entity @returns {number} */
function outnumberedNow(entity) {
  const each = entityMight(entity, 'outnumbered');
  return each > 0 ? outnumberedMore(each, foesFighting(OUTNUMBERED_M)) : 0;
}

/**
 * What the affixes add to a blow with `held`, in per cent: Brawn for its wielder's Strength, and Outnumbered.
 * @param {any} attacker @param {any} held the weapon, or a fist's wraps @returns {number}
 */
export function blowMight(attacker, held) {
  const brawn = strikeMight(held, 'brawn');
  const strength = brawn > 0 ? liveStat(attacker, 'strength') / brawnStrength(brawn) : 0;
  return strength + outnumberedNow(attacker);
}

/** How many times its damage a wearer's damage of one element is. @param {any} entity @param {string} element */
export const elementTimes = (entity, element) => 1 + entityMight(entity, `elementPower.${element}`) / 100;

/**
 * What the affixes add to a damage spell, in per cent: its element's own, and Outnumbered.
 * @param {any} caster @param {number | null | undefined} element the spell's element (spellcast.js ELEMENTS)
 */
export function spellMight(caster, element) {
  const name = SPELL_ELEMENT_NAMES[element ?? -1];
  return (name ? entityMight(caster, `elementPower.${name}`) : 0) + outnumberedNow(caster);
}

registerEntityFold('damageAffixes', damageFold);
registerRoundKeeper((weapon) => Math.random() < roundsKept(weapon));
