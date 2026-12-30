// @ts-check
// What the special gems do to a hit's own damage. A technique of fire makes a hit all fire, which armour does not stop
// and the element's affix raises, and a Brand half of one; a Mind adds a share of the hit for Intelligence. Twin Arts, Pounce, Two Moons and
// Giant Form raise a hit, and the last three a damage spell too. All of them stand outside the gear's own ceilings
// (powerCeiling.js). The page and the game server both roll through here.
import { registerWholeBlowMod } from '../entityMods.js';
import { lunarPhaseFractionsFromMinutes } from '../gameDate.js';
import { DAMAGE_ELEMENTS } from '../loot/damageAffixes.js';
import { elementTimes } from '../loot/damagePowers.js';
import { elementShare } from '../loot/foeReach.js';
import { ownPowers, servedRecord } from '../ownPowers.js';
import { liveStat } from '../statMods.js';
import { skyMinutes } from '../worldTick.js';
import { skyClassicMinutes } from '../../net/skyLaw.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow } from './foeHolds.js';
import { gemStateOf } from './gemState.js';
import { BRANDS, MINDS } from './gemFit.js';
import { giantTimes } from './giantForm.js';
import { weaponEffects, workingEffects } from './workingGems.js';

/** One attack may strike several enemies, each a moment after the other: what it gains, it gains for this long. */
export const SAME_ATTACK_S = 0.2;
/** Where the phase of a full moon stands in the cycle of eight steps, whose first is the new moon. */
const FULL_MOON = 4;

/** @typedef {import('./effectNumbers.js').GemEffect} GemEffect */

/** The element a kind of gem gives a hit, or null: both lists of gems stand in the elements' own order.
 *  @param {readonly string[]} kinds BRANDS or MINDS @param {readonly string[]} effects the weapon's working gems */
const elementOf = (kinds, effects) => DAMAGE_ELEMENTS[kinds.findIndex((effect) => effects.includes(effect))] ?? null;

/** What a hit is once a Brand made half of it an element: never less than it was. @param {any} player @param {any} target
 *  @param {number} damage @param {string | null} element @param {number} times how much larger it was before armour */
function branded(player, target, damage, element, times) {
  if (!element || elementShare(target, element) < 1) return damage;
  const part = GEM_EFFECTS.firebrand.share / 100;
  return damage * (1 - part + part * Math.max(1, times) * elementTimes(player, element));
}

/** What a hit is once a technique made all of it an element: nothing on an enemy that is immune. @param {any} player
 *  @param {any} target @param {number} damage @param {string} element @param {number} times how much larger it was before
 *  armour */
const wholeOf = (player, target, damage, element, times) =>
  damage * Math.max(1, times) * elementTimes(player, element) * elementShare(target, element);

/** What a Mind adds to a hit. @param {any} player @param {any} target @param {number} damage @param {string | null} element */
function minded(player, target, damage, element) {
  if (!element) return 0;
  const { share, per } = GEM_EFFECTS.mindOfFire;
  const part = ((liveStat(player, 'intelligence') / per) * share) / 100;
  return damage * part * elementTimes(player, element) * elementShare(target, element);
}

/** How full Masser is, from 0 at the new moon to 1 at the full. @param {any} player */
function moonlight(player) {
  const minutes = servedRecord(player) ? skyClassicMinutes(Date.now()) : skyMinutes();
  const { masser } = lunarPhaseFractionsFromMinutes(minutes);
  return 1 - Math.abs(masser - FULL_MOON) / FULL_MOON;
}

/** Whether Pounce raises what lands now: the hit after a wait, or the rest of the attack that ended one. A spell ended the
 *  wait as it left the hands. @param {any} player @param {'weapon' | 'spell'} kind */
export function pounces(player, kind) {
  const { attackedAt, until, armed } = gemStateOf(player).pounce;
  return gemNow() < until || (kind === 'weapon' && (armed || gemNow() - attackedAt >= GEM_EFFECTS.pounce.after));
}

/** How many times its damage an attack does by the gems that raise every kind of attack.
 *  @param {any} player @param {ReadonlySet<string>} effects @param {'weapon' | 'spell'} kind */
function raised(player, effects, kind) {
  let times = 1;
  if (effects.has('twoMoons')) {
    const light = moonlight(player);
    times *= 1 + (GEM_EFFECTS.twoMoons.share * (kind === 'spell' ? light : 1 - light)) / 100;
  }
  if (effects.has('pounce') && pounces(player, kind)) times *= 1 + GEM_EFFECTS.pounce.share / 100;
  return times * giantTimes(player);
}

/** How many times its damage a player's damage spell does by the gems. @param {any} caster @param {any} target */
export function gemSpellTimes(caster, target) {
  if (!ownPowers(caster) || target?.isPlayer) return 1;
  const effects = workingEffects(caster);
  return effects.size ? raised(caster, effects, 'spell') : 1;
}

/**
 * A weapon hit's damage by the gems of its player.
 * @param {any} weapon null for a fist @param {number} damage @param {any} attacker @param {any} target
 * @param {import('../entityMods.js').WholeBlowInfo | null} [info]
 */
export function gemBlow(weapon, damage, attacker, target, info = null) {
  if (!ownPowers(attacker) || target?.isPlayer || !(damage > 0)) return damage;
  const element = info?.element ?? null;
  const base = element ? wholeOf(attacker, target, damage, element, info?.times ?? 1) : damage;
  if (!(base > 0)) return 0;
  const effects = workingEffects(attacker);
  if (!effects.size) return base === damage ? damage : Math.max(1, Math.round(base));
  const own = weaponEffects(attacker, weapon ?? info?.wraps ?? null);
  let hit = element ? base : branded(attacker, target, base, elementOf(BRANDS, own), info?.times ?? 1);
  hit += minded(attacker, target, base, elementOf(MINDS, own));
  if (effects.has('twinArts') && gemNow() < gemStateOf(attacker).arts.weaponUntil)
    hit += (base * GEM_EFFECTS.twinArts.share * elementTimes(attacker, 'magic') * elementShare(target, 'magic')) / 100;
  hit *= raised(attacker, effects, 'weapon');
  return hit === damage ? damage : Math.max(1, Math.round(hit));
}

/** The gem whose small burst a hit of a weapon shows: its Brand, else its Mind, or null.
 *  @param {readonly string[]} effects the weapon's working gems @returns {GemEffect | null} */
export const burstGem = (effects) =>
  /** @type {GemEffect | undefined} */ ([...BRANDS, ...MINDS].find((gem) => effects.includes(gem))) ?? null;

registerWholeBlowMod('specialGems', gemBlow);
