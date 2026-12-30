// @ts-check
// What the special gems do with the player's spells. A damage spell that lands on an enemy counts as a hit: Split Bolt
// passes a share of it on, Lingering Ground leaves an area spell burning, and Shared Fate ties what it struck. A healing
// spell leaves a circle of light for the allies, and a healing potion is shared with them. A strike enchantment's spell
// and what a gem does are no casts, and set nothing off.
import { SPELL_ELEMENT_NAMES } from '../loot/damagePowers.js';
import { elementShare } from '../loot/foeReach.js';
import { ownPowers } from '../ownPowers.js';
import { registerSpellLandedListener } from '../spell/spellPower.js';
import { EXPLOSION_RADIUS } from '../spellcast.js';
import { isDamageSpell } from './attackNotes.js';
import { pounces } from './blowGems.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf, keepPlace, noteAverage, plan } from './gemState.js';
import { alliesNear, foeOf, foesNear, gemBody, givesPlayer, hurtWithGem, showGem } from './gemStage.js';
import { shareFate } from './sharedFate.js';
import { workingEffects } from './workingGems.js';

/** The reach of a spell at one target: by touch, or from afar. */
const AT_ONE_TARGET = Object.freeze([1, 2]);
/** The reach of a spell over an area: around the caster, or where it lands. */
const OVER_AN_AREA = Object.freeze([3, 4]);

/**
 * @typedef {object} Patch where an area spell stays on the ground
 * @property {object} cast the cast that left it @property {number[]} at @property {string | null} element
 * @property {number} points what it does each second @property {number} until @property {number} nextAt
 */

/** The name of a spell's element, or null. @param {any} spell */
const elementOf = (spell) => SPELL_ELEMENT_NAMES[spell?.element ?? -1] ?? null;
/** What an enemy takes of a spell's damage. The spell's own affixes are in it already. @param {any} foe
 *  @param {string | null} element */
const takes = (foe, element) => (element ? elementShare(foe.entity, element) : 1);

/** @param {any} player @param {any} foe the enemy struck @param {any} spell @param {number} hit */
function splitBolt(player, foe, spell, hit) {
  const { enemies, range, share } = GEM_EFFECTS.splitBolt;
  const foes = foesNear(foe.ai.feet, range, foe.entity).slice(0, enemies);
  if (!foes.length) return;
  showGem('splitBolt', { foe, foes, element: elementOf(spell) });
  for (const other of foes)
    hurtWithGem(player, other, ((hit * share) / 100) * takes(other, elementOf(spell)), 'splitBolt');
}

/** Leaves an area spell on the ground, one patch a cast. The strongest landing says how hard it burns.
 *  @param {any} player @param {any} foe @param {any} spell @param {number} hit @param {object} cast */
function lingeringGround(player, foe, spell, hit, cast) {
  const { seconds, share } = GEM_EFFECTS.lingeringGround;
  const state = gemStateOf(player);
  const points = (hit * share) / 100;
  const known = state.patches.find((patch) => patch.cast === cast);
  if (known) {
    known.points = Math.max(known.points, points);
    return;
  }
  const at = [...((spell.rangeType === 3 && gemBody()?.feet) || foe.ai.feet)];
  const now = gemNow();
  state.patches.push({ cast, at, element: elementOf(spell), points, until: now + seconds, nextAt: now + 1 });
  showGem('lingeringGround', { at, seconds, element: elementOf(spell) });
}

/** Burns the enemies on the player's patches, once a second each. One on two patches takes the stronger.
 *  @param {any} player */
export function burnPatches(player) {
  const state = gemStateOf(player);
  if (!state.patches.length) return;
  const now = gemNow();
  /** @type {Map<any, number>} */
  const burnt = new Map();
  for (const patch of state.patches) {
    if (now < patch.nextAt) continue;
    patch.nextAt += 1;
    for (const foe of foesNear(patch.at, EXPLOSION_RADIUS))
      burnt.set(foe, Math.max(burnt.get(foe) ?? 0, patch.points * takes(foe, patch.element)));
  }
  state.patches = state.patches.filter(({ until, nextAt }) => nextAt <= until);
  for (const [foe, points] of burnt) hurtWithGem(player, foe, points, 'lingeringGround');
}

/** A healing spell of the player's gave `points` of health: a circle of light where they stand, for the allies in it.
 *  @param {any} player @param {number} points */
export function healedBySpell(player, points) {
  const { seconds, share, radius } = GEM_EFFECTS.healingLight;
  const at = gemBody()?.feet;
  if (!at || !(points > 0) || !givesPlayer() || !workingEffects(player).has('healingLight')) return;
  const state = gemStateOf(player);
  const place = keepPlace(state, at);
  showGem('healingLight', { at: place, seconds });
  for (let second = 1; second <= seconds; second++)
    plan(state, second, () => {
      for (const ally of alliesNear(place, radius)) ally.heal((points * share) / 100 / seconds, 'healingLight');
    });
}

/** The player drank a potion that heals `points` of health: the allies near drink a part of it.
 *  @param {any} player @param {number} points */
export function healedByPotion(player, points) {
  const { radius, share } = GEM_EFFECTS.sharedDraught;
  const at = gemBody()?.feet;
  if (!at || !(points > 0) || !givesPlayer() || !workingEffects(player).has('sharedDraught')) return;
  const allies = alliesNear(at, radius);
  if (!allies.length) return;
  showGem('sharedDraught', { at });
  for (const ally of allies) ally.heal((points * share) / 100, 'sharedDraught');
}

/** Healing past full becomes a shield. @param {any} player @param {number} points the part past full */
export function healedPastFull(player, points) {
  const most = ((gemBody()?.maxHealth ?? 0) * GEM_EFFECTS.overflow.most) / 100;
  const state = gemStateOf(player);
  if (!(points > 0) || !givesPlayer() || state.overflow >= most || !workingEffects(player).has('overflow')) return;
  state.overflow = Math.min(most, state.overflow + points);
  showGem('overflow', { count: Math.ceil(state.overflow) });
}

/** A cast of the player's landed (spellPower.js registerSpellLandedListener). @param {any} landing */
function spellLanded({ caster, target, spell, self, reflected, took, cast, r }) {
  if (!cast || !ownPowers(caster)) return;
  if (self) {
    if (!reflected) healedBySpell(caster, r?.healed ?? 0);
    return;
  }
  const foe = took > 0 && isDamageSpell(spell) ? foeOf(target) : null;
  if (!foe) return;
  const state = gemStateOf(caster);
  noteAverage(state, took);
  state.foughtAt = gemNow();
  shareFate(caster, foe, took);
  const effects = workingEffects(caster);
  if (effects.has('pounce') && pounces(caster, 'spell')) showGem('pounce', { foe });
  if (effects.has('splitBolt') && AT_ONE_TARGET.includes(spell.rangeType)) splitBolt(caster, foe, spell, took);
  if (effects.has('lingeringGround') && OVER_AN_AREA.includes(spell.rangeType))
    lingeringGround(caster, foe, spell, took, cast);
}

registerSpellLandedListener('specialGems', spellLanded);
