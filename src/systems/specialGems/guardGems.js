// @ts-check
// What the special gems do as enemies fight the player: the blows that miss, what a hit costs, and what a hit, a miss, a
// block, a dodge and a broken shield set off. The end that rolls an enemy's blow runs it here, the page or a game server.
import { registerFoeBlowMiss } from '../../combat/dodgeRoll.js';
import { ownPowers } from '../ownPowers.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { foeHeldBy, foolFoe, gemNow, holdFoe, resistsControl, slowFoe, takeDazzledMiss } from './foeHolds.js';
import { gemStateOf, isReady, keepPlace, takeTurn } from './gemState.js';
import {
  alliesNear,
  foeOf,
  foesNear,
  gemBody,
  giveFromGem,
  hurtWithGem,
  showGem,
  staggerFoe,
  takeMagicka,
} from './gemStage.js';
import { workingEffects } from './workingGems.js';

/** How far Decoy's copy draws enemies from, in metres. */
const DECOY_RANGE_M = 20;
/** How long a copy or the smoke fools a boss, in seconds. */
const BOSS_FOOLED_S = GEM_EFFECTS.afterimage.bossSeconds;

/** @typedef {import('./effectNumbers.js').GemEffect} GemEffect */
/** @typedef {'melee' | 'arrow' | 'spell'} HurtKind */

/** The enemies near the player that this end runs. @param {number} metres @returns {any[]} */
function foesAround(metres) {
  const feet = gemBody()?.feet;
  return feet ? foesNear(feet, metres) : [];
}

/** Takes an effect's turn if any of `foes` is there to feel it. @param {any} player @param {GemEffect} effect
 *  @param {any[]} foes @param {number} cooldown */
const turnOn = (player, effect, foes, cooldown) =>
  foes.length > 0 && workingEffects(player).has(effect) && takeTurn(gemStateOf(player), effect, cooldown);

/**
 * Whether an enemy's blow misses for a gem before it is rolled: it is dazzled, it strikes at a copy, or sand is in its
 * eyes. A copy and Dazzle stop an arrow too; the sand hides nothing from afar.
 * @param {any} attacker the enemy's entity @param {any} target @param {{ ranged: boolean, rolls: () => number }} blow
 */
export function foeBlowMisses(attacker, target, { ranged, rolls }) {
  if (!ownPowers(target)) return false;
  if (foeHeldBy(attacker, 'fooled') || takeDazzledMiss(attacker)) return true;
  if (ranged || !workingEffects(target).has('dustVeil') || gemNow() >= gemStateOf(target).dustUntil) return false;
  return rolls() * 100 < GEM_EFFECTS.dustVeil.miss;
}

/** A stone takes part of a blow and flies at who struck. @param {any} player @param {any} attacker @param {number} points */
function spendStone(player, attacker, points) {
  const { stones, average } = gemStateOf(player);
  const { lighter, share, every } = GEM_EFFECTS.circlingStones;
  if (stones.count < 1) return points;
  stones.count--;
  stones.nextAt = Math.max(stones.nextAt, gemNow() + every);
  const foe = foeOf(attacker);
  showGem('circlingStones', { foe, count: stones.count });
  if (foe) hurtWithGem(player, foe, (average * share) / 100, 'circlingStones');
  return points * (1 - lighter / 100);
}

/** Magicka pays for part of a hit, while there is any. @param {number} points */
function payInMagicka(points) {
  const { share, magicka: each } = GEM_EFFECTS.arcaneSkin;
  const paid = Math.min((points * share) / 100, (gemBody()?.magicka ?? 0) / each);
  if (!(paid > 0)) return points;
  takeMagicka(Math.ceil(paid * each));
  showGem('arcaneSkin');
  return points - paid;
}

/** The sworn Revenant steps into a blow. Answers whether it did. @param {any} player @param {number} points */
function guardedBySworn(player, points) {
  const { range, cooldown } = GEM_EFFECTS.bodyguard;
  const feet = gemBody()?.feet;
  if (!feet || !isReady(gemStateOf(player), 'bodyguard')) return false;
  const sworn = alliesNear(feet, range).find((ally) => ally.isSworn);
  if (!sworn) return false;
  takeTurn(gemStateOf(player), 'bodyguard', cooldown);
  showGem('bodyguard', { at: sworn.feet });
  sworn.hurt(points);
  return true;
}

/**
 * What the gems leave of an enemy's hit for the player's other guards and health.
 * @param {any} player @param {any} attacker the enemy's entity @param {number} points @param {HurtKind} kind
 * @returns {number} not whole: the end that lands it rounds it
 */
export function guardedByGems(player, attacker, points, kind) {
  if (!ownPowers(player) || !(points > 0)) return points;
  const effects = workingEffects(player);
  let left = points;
  if (kind !== 'spell') {
    if (effects.has('bodyguard') && guardedBySworn(player, points)) return 0;
    if (effects.has('circlingStones')) left = spendStone(player, attacker, left);
  }
  if (effects.has('arcaneSkin')) left = payInMagicka(left);
  const state = gemStateOf(player);
  if (state.overflow > 0) {
    const taken = Math.min(state.overflow, left);
    state.overflow -= taken;
    left -= taken;
    showGem('overflow', { count: Math.ceil(state.overflow) });
    if (state.overflow <= 0) shieldBroke(player);
  }
  return left;
}

/** Static Charge's wave, at the last charge. @param {any} player */
function chargeUp(player) {
  const { blows, share, enemies, radius } = GEM_EFFECTS.staticCharge;
  const state = gemStateOf(player);
  state.charges++;
  const foes = state.charges < blows ? [] : foesAround(radius).slice(0, enemies);
  showGem('staticCharge', { count: state.charges, foes });
  if (state.charges < blows) return;
  state.charges = 0;
  for (const foe of foes) hurtWithGem(player, foe, (state.average * share) / 100, 'staticCharge', 'shock');
}

/** Counts lost health towards Giant Form, and grows. @param {any} player @param {number} points */
function countTowardsGiant(player, points) {
  const { seconds, cooldown } = GEM_EFFECTS.giantForm;
  const state = gemStateOf(player);
  const most = gemBody()?.maxHealth ?? Infinity;
  if (!isReady(state, 'giantForm')) return;
  state.giant.lost += points;
  if (state.giant.lost < most) return;
  takeTurn(state, 'giantForm', cooldown);
  state.giant = { lost: 0, until: gemNow() + seconds };
  showGem('giantForm', { seconds });
}

/** An enemy's hit took `points` of the player's health. @param {any} player @param {number} points @param {HurtKind} kind
 *  @param {() => number} [rolls] */
export function hurtGems(player, points, kind, rolls = Math.random) {
  if (!ownPowers(player) || !(points > 0)) return;
  const effects = workingEffects(player);
  if (!effects.size) return;
  const state = gemStateOf(player);
  state.foughtAt = gemNow();
  if (effects.has('giantForm')) countTowardsGiant(player, points);
  if (effects.has('dustVeil') && rolls() * 100 < GEM_EFFECTS.dustVeil.chance) {
    state.dustUntil = gemNow() + GEM_EFFECTS.dustVeil.seconds;
    showGem('dustVeil', { seconds: GEM_EFFECTS.dustVeil.seconds });
  }
  if (kind !== 'spell' && effects.has('staticCharge')) chargeUp(player);
}

/** An enemy's blow at the player did nothing. A blow the player's Dodging turned aside leaves a copy behind.
 *  @param {any} player @param {any} attacker the enemy's entity @param {boolean} dodged */
export function missedGems(player, attacker, dodged) {
  if (!ownPowers(player)) return;
  if (workingEffects(player).has('luckyBreak')) {
    giveFromGem({ fatigue: ((gemBody()?.maxFatigue ?? 0) * GEM_EFFECTS.luckyBreak.share) / 100 }, 'luckyBreak');
    showGem('luckyBreak');
  }
  if (dodged) leaveAfterimage(player, attacker);
}

/** Has one enemy fight a copy of the player for a time. @param {any} player @param {any} attacker its entity */
function leaveAfterimage(player, attacker) {
  const { seconds, cooldown } = GEM_EFFECTS.afterimage;
  const state = gemStateOf(player);
  const at = gemBody()?.feet;
  const foe = foeOf(attacker);
  if (!at || !foe || gemNow() < state.copyUntil || !turnOn(player, 'afterimage', [foe], cooldown)) return;
  const lasts = resistsControl(attacker) ? BOSS_FOOLED_S : seconds;
  const copy = keepPlace(state, at);
  state.copyUntil = gemNow() + lasts;
  foolFoe(attacker, copy, lasts);
  showGem('afterimage', { at: copy, foe, seconds: lasts });
}

/** Has every enemy near fight a copy of the player for a time. @param {any} player */
function sendDecoy(player) {
  const { seconds, cooldown } = GEM_EFFECTS.decoy;
  const state = gemStateOf(player);
  const at = gemBody()?.feet;
  const foes = foesAround(DECOY_RANGE_M);
  if (!at || gemNow() < state.copyUntil || !turnOn(player, 'decoy', foes, cooldown)) return;
  const copy = keepPlace(state, at);
  state.copyUntil = gemNow() + seconds;
  for (const foe of foes) foolFoe(foe.entity, copy, resistsControl(foe.entity) ? BOSS_FOOLED_S : seconds);
  showGem('decoy', { at: copy, foes, seconds });
}

/** Freezes the enemies near. @param {any} player */
function burstOfFrost(player) {
  const { radius, seconds, cooldown } = GEM_EFFECTS.frostNova;
  const foes = foesAround(radius).filter((foe) => !resistsControl(foe.entity));
  if (!turnOn(player, 'frostNova', foes, cooldown)) return;
  for (const foe of foes) holdFoe(foe.entity, 'frozen', seconds);
  showGem('frostNova', { foes, seconds });
}

/** What falling under a line of health sets off, by the effect. @type {Readonly<Record<string, (player: any) => void>>} */
const UNDER_A_LINE = Object.freeze({ frostNova: burstOfFrost, decoy: sendDecoy });

/** Sets off what answers the player's health falling under a line, once for each fall. @param {any} player
 *  @param {ReadonlySet<string>} effects @param {number} share the health left, from 0 to 1 */
export function watchHealth(player, effects, share) {
  const { under } = gemStateOf(player);
  for (const [effect, setOff] of Object.entries(UNDER_A_LINE)) {
    const { below } = /** @type {{ below: number }} */ (/** @type {any} */ (GEM_EFFECTS)[effect]);
    if (share * 100 >= below) under.delete(effect);
    else if (effects.has(effect) && share > 0 && !under.has(effect)) {
      under.add(effect);
      setOff(player);
    }
  }
}

/** Staggers the enemies near for an effect, if there are any. @param {any} player
 *  @param {'aftershock' | 'ringingShield'} effect */
function staggerAround(player, effect) {
  const { radius, cooldown } = GEM_EFFECTS[effect];
  const foes = foesAround(radius);
  if (!turnOn(player, effect, foes, cooldown)) return;
  foes.forEach(staggerFoe);
  showGem(effect, { foes });
}
/** The player's shield blocked an enemy's blow. @param {any} player */
export const blockedGems = (player) => staggerAround(player, 'ringingShield');
/** The player landed from a jump. @param {any} player */
export const landedGems = (player) => staggerAround(player, 'aftershock');

/** The player stepped out of an enemy's blow at the last moment. @param {any} player @param {any} attacker its entity */
export function perfectDodgeGems(player, attacker) {
  const { radius, seconds, cooldown } = GEM_EFFECTS.slippedMoment;
  const foes = foesAround(radius);
  if (turnOn(player, 'slippedMoment', foes, cooldown)) {
    for (const foe of foes) slowFoe(foe.entity, 'slippedMoment', seconds);
    showGem('slippedMoment', { foes, seconds });
  }
  leaveAfterimage(player, attacker);
}

/** Damage used up a shield of magic on the player. @param {any} player */
export function shieldBroke(player) {
  const { share, radius, cooldown } = GEM_EFFECTS.shatterward;
  const foes = foesAround(radius);
  if (!turnOn(player, 'shatterward', foes, cooldown)) return;
  showGem('shatterward', { foes });
  const points = (gemStateOf(player).average * share) / 100;
  for (const foe of foes) hurtWithGem(player, foe, points, 'shatterward', 'magic');
}

registerFoeBlowMiss(foeBlowMisses);
