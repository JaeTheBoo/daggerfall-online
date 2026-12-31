// @ts-check
// Reflect: a chance to send an enemy's whole spell back at its caster. The player takes none of it, where a Spell
// Reflection turns one effect at a time, and the caster takes all of it: no save, no ward of its own, and no second
// bounce. One immune to the spell's element still takes nothing. Whoever rolls the spell rolls this: the page, or a
// game server.
import { registerSpellTurn } from '../effects.js';
import { SPELL_ELEMENT_NAMES } from '../loot/damagePowers.js';
import { elementShare } from '../loot/foeReach.js';
import { ownPowers } from '../ownPowers.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { foeOf, showGem } from './gemStage.js';
import { workingEffects } from './workingGems.js';

/** Whether a player wears the gem of Reflect, at work. @param {any} player */
export const wearsReflect = (player) => ownPowers(player) && workingEffects(player).has('reflect');

/** Whether the gem sends the enemy's spell now landing back. @param {any} player @param {() => number} rolls */
export const reflectsSpell = (player, rolls) => wearsReflect(player) && rolls() * 100 < GEM_EFFECTS.reflect.chance;

/** Shows a spell that goes back at its caster. @param {any} foe its record @param {any} spell */
export const showReflect = (foe, spell) =>
  showGem('reflect', { foe, element: SPELL_ELEMENT_NAMES[spell?.element ?? -1] ?? null });

/**
 * How a spell that was sent back lands on its caster, for applySpell's context: whole for the gem's, and by the caster's
 * own chain for a Spell Reflection's. Null for a gem's spell on a caster immune to it.
 * @param {any} spell @param {any} caster the enemy's entity @param {boolean} whole whether the gem sent it
 */
export function sentBack(spell, caster, whole) {
  if (!whole) return { reflectedCount: 1 };
  const element = SPELL_ELEMENT_NAMES[spell?.element ?? -1];
  return element && elementShare(caster, element) === 0 ? null : { reflectedCount: 1, bypassSavingThrows: true };
}

registerSpellTurn((target, caster, rolls, spell) => {
  if (caster.isPlayer || !reflectsSpell(target, rolls)) return false;
  showReflect(foeOf(caster), spell);
  return true;
});
