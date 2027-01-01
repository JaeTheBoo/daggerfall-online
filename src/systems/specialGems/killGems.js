// @ts-check
// What the special gems do as the player kills an enemy: on the page for one it runs, and in a game server's room for
// one it runs. Carry Through and Ember Burst answer the weapon hit that killed, and the others any kill. A kill by a
// gem's own damage sets nothing off, nor does one that never pays (killCounts.js).
import { apartOnGround } from '../loot/foeReach.js';
import { killNeverCounts } from '../killCounts.js';
import { ownPowers } from '../ownPowers.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow, resistsControl } from './foeHolds.js';
import { gemStateOf, keepPlace, plan } from './gemState.js';
import { alliesNear, foesNear, gemBody, giveFromGem, givesPlayer, hurtWithGem, showGem } from './gemStage.js';
import { workingEffects } from './workingGems.js';

/** How long after a weapon's hit an enemy's death is that hit's, in seconds: a page hears of it a frame later. */
const KILL_HEARD_S = 0.25;
/** How long an orb of Soul Lantern waits, in seconds, and how near one comes to take it, in metres. */
const ORB_S = 15;
const ORB_REACH_M = 1.5;
/** When a ghost strikes first and how long it takes between its blows, in seconds, and how far it looks, in metres. */
const GHOST_FIRST_S = 1.5;
const GHOST_EVERY_S = 3;
const GHOST_RANGE_M = 10;

/** The nearest enemy takes what a killing hit had to spare. @param {any} player @param {number[]} feet
 *  @param {import('./gemState.js').StrikeNote} note */
function carryThrough(player, feet, { hit, health }) {
  const { range, most } = GEM_EFFECTS.carryThrough;
  const spare = Math.min(hit - health, (hit * most) / 100);
  const [next] = spare >= 1 ? foesNear(feet, range) : [];
  if (!next) return;
  showGem('carryThrough', { at: feet, foe: next });
  hurtWithGem(player, next, spare, 'carryThrough');
}

/** @param {any} player @param {number[]} feet @param {import('./gemState.js').StrikeNote} note */
function emberBurst(player, feet, { hit }) {
  const { share, enemies, radius } = GEM_EFFECTS.emberBurst;
  showGem('emberBurst', { at: feet });
  for (const foe of foesNear(feet, radius).slice(0, enemies))
    hurtWithGem(player, foe, (hit * share) / 100, 'emberBurst', 'fire');
}

/** Lights a star. The fifth waits for an enemy near (tickGems.js). @param {any} player
 *  @param {number[] | null | undefined} feet where it comes from */
function lightStar(player, feet) {
  const { stars } = gemStateOf(player);
  const { stars: most, seconds } = GEM_EFFECTS.constellation;
  stars.count = gemNow() < stars.until ? Math.min(most, stars.count + 1) : 1;
  stars.until = gemNow() + seconds;
  showGem('constellation', { count: stars.count, seconds, at: feet ?? undefined });
}

/** Whether an enemy may rise as a ghost: no elite, champion or boss. @param {any} entity */
const isNormal = (entity) => !entity.eliteFoe && entity.champion == null && !resistsControl(entity);

/** Raises the ghost of an enemy at `feet`, one at a time. It goes from one enemy to the next.
 *  @param {any} player @param {any} foe its record @param {number[]} feet */
function raiseGhost(player, foe, feet) {
  const { seconds } = GEM_EFFECTS.restlessDead;
  const state = gemStateOf(player);
  if (gemNow() < state.ghostUntil) return;
  state.ghostUntil = gemNow() + seconds;
  let at = keepPlace(state, feet);
  showGem('restlessDead', { foe, at, seconds });
  for (let due = GHOST_FIRST_S; due < seconds; due += GHOST_EVERY_S)
    plan(state, due, () => {
      const [prey] = foesNear(at, GHOST_RANGE_M);
      if (!prey) return;
      at = keepPlace(state, prey.ai.feet);
      showGem('restlessDead', { foe: prey, seconds: state.ghostUntil - gemNow() });
      hurtWithGem(player, prey, state.average, 'restlessDead');
    });
}

/**
 * The player killed an enemy this end runs.
 * @param {any} player @param {any} foe the enemy's record, of which no more than its `entity` need be known
 * @param {number[] | null | undefined} feet where it fell @param {() => number} [rolls]
 */
export function killGems(player, foe, feet, rolls = Math.random) {
  const { entity } = foe;
  if (!ownPowers(player) || !entity || entity.isPlayer || killNeverCounts(entity)) return;
  const effects = workingEffects(player);
  const state = gemStateOf(player);
  if (!effects.size || state.felled.has(entity)) return;
  const note = state.struck.get(entity);
  if (effects.has('constellation') && givesPlayer()) lightStar(player, feet);
  if (!feet) return;
  if (note && gemNow() - note.at <= KILL_HEARD_S) {
    if (note.effects.includes('carryThrough')) carryThrough(player, feet, note);
    if (note.effects.includes('emberBurst')) emberBurst(player, feet, note);
  }
  if (effects.has('soulLantern') && givesPlayer()) {
    state.orbs.push({ at: [...feet], until: gemNow() + ORB_S });
    showGem('soulLantern', { at: feet, seconds: ORB_S });
  }
  if (effects.has('restlessDead') && isNormal(entity) && rolls() * 100 < GEM_EFFECTS.restlessDead.chance)
    raiseGhost(player, foe, feet);
}

/** Heals the first who comes to an orb, the player or an ally, by a share of their most health. @param {any} player */
export function takeOrbs(player) {
  const state = gemStateOf(player);
  if (!state.orbs.length) return;
  const share = GEM_EFFECTS.soulLantern.share / 100;
  const body = gemBody();
  state.orbs = state.orbs.filter(({ at, until }) => {
    if (gemNow() >= until) return false;
    if (body && apartOnGround(body.feet, at) <= ORB_REACH_M)
      giveFromGem({ health: body.maxHealth * share }, 'soulLantern');
    else {
      const [ally] = alliesNear(at, ORB_REACH_M);
      if (!ally) return true;
      ally.heal(ally.maxHealth * share, 'soulLantern');
    }
    showGem('soulLantern', { at, seconds: 0 });
    return false;
  });
}
