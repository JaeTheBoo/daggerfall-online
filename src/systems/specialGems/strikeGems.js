// @ts-check
// What the special gems set off when a weapon hit of the player's lands (lootPowers.js lootFollowUps): on the page for a
// hit it rolled, and in a game server's room for one it rolled. A gem in the weapon answers that weapon's hits alone,
// arrows and techniques among them. Nothing here runs the attack formula, so no effect sets off another or the spell of a
// strike enchantment.
import { layWound } from '../loot/damageWounds.js';
import { ownPowers } from '../ownPowers.js';
import { noteWeaponHit } from './attackNotes.js';
import { burstGem, pounces } from './blowGems.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow, dazzleFoe, holdFoe, resistsControl, slowFoe } from './foeHolds.js';
import { gemStateOf, isReady, keepPlace, noteAverage, plan, takeTurn } from './gemState.js';
import { foeOf, foesNear, hurtWithGem, oweWithGem, pushFoe, showGem } from './gemStage.js';
import { shareFate } from './sharedFate.js';
import { releaseWisps } from './wisps.js';
import { weaponEffects, workingEffects } from './workingGems.js';

/**
 * @typedef {object} Strike one weapon hit
 * @property {any} player @property {any} target the enemy's entity
 * @property {any} foe the scene's record of it, or null for a body the relay runs
 * @property {number} hit the damage it landed @property {() => number} rolls
 */

/** How near a pulled enemy comes to the one struck, in metres. */
const PULLED_TO_M = 1;

/** Whether a chance in per cent comes up. @param {Strike} strike @param {number} chance */
const comesUp = ({ rolls }, chance) => rolls() * 100 < chance;

/** @param {Strike} strike */
function frostbite({ target, foe }) {
  slowFoe(target, 'frostbite', GEM_EFFECTS.frostbite.seconds);
  showGem('frostbite', { foe, seconds: GEM_EFFECTS.frostbite.seconds });
}

/** @param {Strike} strike */
function dazzle({ target, foe }) {
  if (dazzleFoe(target)) showGem('dazzle', { foe });
}

/** @param {Strike} strike */
function graspingVines(strike) {
  const { chance, seconds } = GEM_EFFECTS.graspingVines;
  if (comesUp(strike, chance) && holdFoe(strike.target, 'rooted', seconds))
    showGem('graspingVines', { foe: strike.foe, seconds });
}

/** @param {Strike} strike */
function stormArc(strike) {
  const { chance, enemies, range, share } = GEM_EFFECTS.stormArc;
  const { player, foe, target, hit } = strike;
  if (!foe || !comesUp(strike, chance)) return;
  const foes = foesNear(foe.ai.feet, range, target).slice(0, enemies);
  if (!foes.length) return;
  showGem('stormArc', { foe, foes });
  for (const reached of foes) hurtWithGem(player, reached, (hit * share) / 100, 'stormArc', 'shock');
}

/** @param {Strike} strike */
function skystone(strike) {
  const { chance, delay, share, radius } = GEM_EFFECTS.skystone;
  const { player, foe, target, hit } = strike;
  if (!comesUp(strike, chance)) return;
  const points = (hit * share) / 100;
  if (!foe) {
    oweWithGem(player, target, points, 'fire');
    return;
  }
  showGem('skystone', { foe, seconds: delay });
  plan(gemStateOf(player), delay, () => {
    for (const reached of foesNear(foe.ai.feet, radius)) hurtWithGem(player, reached, points, 'skystone', 'fire');
  });
}

/** @param {Strike} strike */
function seekingWisps(strike) {
  const { chance, wisps, share } = GEM_EFFECTS.seekingWisps;
  if (!comesUp(strike, chance)) return;
  if (strike.foe) releaseWisps(strike.player, strike.foe, strike.hit);
  else oweWithGem(strike.player, strike.target, (strike.hit * wisps * share) / 100, 'magic');
}

/** @param {Strike} strike */
function phantomBlades(strike) {
  const { chance, blades, share, delay, bleed } = GEM_EFFECTS.phantomBlades;
  const { player, foe, target, hit } = strike;
  const { ringed } = gemStateOf(player);
  if (!comesUp(strike, chance) || ringed.has(target)) return;
  const points = (hit * blades * share) / 100;
  if (!foe) {
    oweWithGem(player, target, points);
    layWound(target, 'phantomBlades', (hit * bleed) / 100);
    return;
  }
  ringed.add(target);
  showGem('phantomBlades', { foe, count: blades, seconds: delay });
  plan(gemStateOf(player), delay, () => {
    ringed.delete(target);
    if (foe.dead) return;
    layWound(target, 'phantomBlades', (hit * bleed) / 100);
    hurtWithGem(player, foe, points, 'phantomBlades');
  });
}

/** @param {Strike} strike */
function hailstorm(strike) {
  const { chance, seconds, radius, share } = GEM_EFFECTS.hailstorm;
  const { player, foe, target, hit } = strike;
  if (!comesUp(strike, chance)) return;
  const points = (hit * share) / 100;
  if (!foe) {
    oweWithGem(player, target, points * seconds, 'frost');
    return;
  }
  const state = gemStateOf(player);
  const at = keepPlace(state, foe.ai.feet);
  showGem('hailstorm', { at, seconds });
  for (let second = 1; second <= seconds; second++)
    plan(state, second, () => {
      for (const reached of foesNear(at, radius)) hurtWithGem(player, reached, points, 'hailstorm', 'frost');
    });
}

/** @param {Strike} strike */
function maelstrom(strike) {
  const { chance, radius, cooldown } = GEM_EFFECTS.maelstrom;
  const { player, foe, target } = strike;
  const state = gemStateOf(player);
  if (!foe || !comesUp(strike, chance) || !isReady(state, 'maelstrom')) return;
  const [x, , z] = foe.ai.feet;
  const pulled = foesNear(foe.ai.feet, radius, target).filter((other) => !resistsControl(other.entity));
  if (!pulled.length || !takeTurn(state, 'maelstrom', cooldown)) return;
  showGem('maelstrom', { foe, foes: pulled });
  for (const other of pulled) {
    const [east, north] = [x - other.ai.feet[0], z - other.ai.feet[2]];
    const metres = Math.hypot(east, north);
    const share = Math.max(0, metres - PULLED_TO_M) / (metres || 1);
    pushFoe(other, east * share, north * share);
  }
}

/** What each gem in the weapon does as its hit lands. The others work elsewhere: the Brands and the Minds in the hit
 *  itself, Carry Through and Ember Burst as it kills. @type {Readonly<Record<string, (strike: Strike) => void>>} */
const ON_HIT = Object.freeze({
  frostbite,
  dazzle,
  graspingVines,
  stormArc,
  skystone,
  seekingWisps,
  phantomBlades,
  hailstorm,
  maelstrom,
});

/**
 * A weapon hit of the player's landed: what its gems set off, and what the hit leaves for the next ones.
 * @param {any} player @param {any} target the enemy's entity @param {number} damage the formula's @param {any} held
 * @param {{ landing?: { times?: number, quiet?: boolean, bladeless?: boolean } | null } | null} info how many times the
 *   formula's damage it lands with, whether it is one of a fast series that sets nothing off, and whether no blade
 *   struck it, which leaves the average hit as it is
 * @param {() => number} rolls
 */
export function strikeGems(player, target, damage, held, info, rolls) {
  if (!ownPowers(player) || !(damage > 0) || !target || target.isPlayer) return;
  const hit = damage * (info?.landing?.times ?? 1);
  const state = gemStateOf(player);
  if (!info?.landing?.bladeless) noteAverage(state, hit);
  if (info?.landing?.quiet) return;
  const foe = foeOf(target);
  if (foe && workingEffects(player).has('pounce') && pounces(player, 'weapon')) showGem('pounce', { foe });
  noteWeaponHit(player, held);
  shareFate(player, foe, hit);
  const effects = weaponEffects(player, held);
  state.struck.set(target, { at: gemNow(), hit, health: target.health ?? 0, effects });
  if (!effects.length) return;
  const burst = foe ? burstGem(effects) : null;
  if (burst) showGem(burst, { foe });
  for (const effect of effects) ON_HIT[effect]?.({ player, target, foe, hit, rolls });
}
