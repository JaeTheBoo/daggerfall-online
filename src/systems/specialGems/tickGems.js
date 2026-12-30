// @ts-check
// What the special gems do as time passes: on every frame of the page, and on every step of a game server's room for
// each seat. What was put off comes due, the wisps fly, and what needs only the player's body goes off by itself. The
// end that gives the player what a gem gives runs that last part, so nothing goes off twice.
import { apartOnGround } from '../loot/foeReach.js';
import { ownPowers } from '../ownPowers.js';
import { GEM_EFFECTS } from './effectNumbers.js';
import { gemNow, resistsControl } from './foeHolds.js';
import { beatDue, gemStateOf, payDeeds, takeTurn } from './gemState.js';
import { cureIll, foesNear, gemBody, giveFromGem, givesPlayer, hurtWithGem, pushFoe, showGem } from './gemStage.js';
import { watchHealth } from './guardGems.js';
import { takeOrbs } from './killGems.js';
import { burnPatches } from './spellGems.js';
import { stepWisps } from './wisps.js';
import { workingEffects } from './workingGems.js';
import { stepZones } from './zones.js';

/** How often a body's own effects are looked at, in seconds: a frame is too often. */
const LOOK_S = 0.1;
/** How far apart Fire Trail's flames stand, and how far one burns, in metres. */
const FLAMES_APART_M = 1;
const FLAME_RADIUS_M = 1;

/** @typedef {import('./gemState.js').GemState} GemState */
/** @typedef {import('./gemStage.js').GemBody} GemBody */
/** @typedef {{ player: any, state: GemState, body: GemBody }} Now */

/** @param {Now} now */
function guardianFlame({ player, state, body }) {
  const { radius, every, share } = GEM_EFFECTS.guardianFlame;
  const [foe] = foesNear(body.feet, radius);
  if (!foe || !beatDue(state, 'guardianFlame', every)) return;
  showGem('guardianFlame', { foe });
  hurtWithGem(player, foe, (state.average * share) / 100, 'guardianFlame', 'fire');
}

/** Drops the five stars on the enemies near, one after the other from the nearest. @param {Now} now */
function constellation({ player, state, body }) {
  const { stars: most, share, range } = GEM_EFFECTS.constellation;
  if (state.stars.count < most || gemNow() >= state.stars.until) return;
  const foes = foesNear(body.feet, range);
  if (!foes.length) return;
  state.stars = { count: 0, until: -Infinity };
  showGem('constellation', { foes: foes.slice(0, most), count: 0 });
  const points = (state.average * share) / 100;
  for (let star = 0; star < most; star++)
    hurtWithGem(player, foes[star % foes.length], points, 'constellation', 'magic');
}

/** @param {Now} now */
function breakwater({ state, body }) {
  const { enemies, radius, push, cooldown } = GEM_EFFECTS.breakwater;
  const foes = foesNear(body.feet, radius);
  const pushed = foes.filter((foe) => !resistsControl(foe.entity));
  if (foes.length < enemies || !pushed.length || !takeTurn(state, 'breakwater', cooldown)) return;
  showGem('breakwater', { foes: pushed });
  for (const foe of pushed) {
    const [east, north] = [foe.ai.feet[0] - body.feet[0], foe.ai.feet[2] - body.feet[2]];
    const metres = Math.hypot(east, north) || 1;
    pushFoe(foe, (east / metres) * push, (north / metres) * push);
  }
}

/** @param {Now} now */
function fireTrail({ player, state, body }) {
  const { seconds, share } = GEM_EFFECTS.fireTrail;
  const last = state.flames.at(-1);
  if (body.runs && (!last || apartOnGround(last.at, body.feet) >= FLAMES_APART_M)) {
    state.flames.push({ at: [...body.feet], until: gemNow() + seconds });
    showGem('fireTrail', { at: body.feet, seconds });
  }
  if (!state.flames.length || !beatDue(state, 'fireTrail', 1)) return;
  const burnt = new Set(state.flames.flatMap(({ at }) => foesNear(at, FLAME_RADIUS_M)));
  for (const foe of burnt) hurtWithGem(player, foe, (state.average * share) / 100, 'fireTrail', 'fire');
}

/** Raises a stone when one is due. @param {Now} now */
function circlingStones({ state: { stones } }) {
  const { every, most } = GEM_EFFECTS.circlingStones;
  if (stones.count >= most) return;
  if (stones.nextAt === -Infinity) stones.nextAt = gemNow() + every;
  if (gemNow() < stones.nextAt) return;
  stones.count++;
  stones.nextAt = gemNow() + every;
  showGem('circlingStones', { count: stones.count });
}

/** @param {Now} now */
function lastReserve({ state, body }) {
  const { below, share, cooldown } = GEM_EFFECTS.lastReserve;
  if (!(body.maxMagicka > 0) || (body.magicka / body.maxMagicka) * 100 >= below) return;
  if (!takeTurn(state, 'lastReserve', cooldown)) return;
  giveFromGem({ magicka: (body.maxMagicka * share) / 100 }, 'lastReserve');
  showGem('lastReserve');
}

/** @param {Now} now */
function clearBlood({ state, body }) {
  const { after, cooldown } = GEM_EFFECTS.clearBlood;
  if (body.ill === null) return;
  if (!body.ill) state.illSince = null;
  else state.illSince ??= gemNow();
  if (state.illSince === null || gemNow() - state.illSince < after || !takeTurn(state, 'clearBlood', cooldown)) return;
  state.illSince = null;
  cureIll();
  showGem('clearBlood');
}

/** What goes off by itself at the end that gives the player what a gem gives, by the effect. @type {Readonly<Record<string, (now: Now) => void>>} */
const BY_ITSELF = Object.freeze({
  guardianFlame,
  constellation,
  breakwater,
  fireTrail,
  circlingStones,
  lastReserve,
});

/** What is gone with time, or with the gem that made it. @param {GemState} state @param {ReadonlySet<string>} effects */
function fade(state, effects) {
  const now = gemNow();
  state.flames = state.flames.filter(({ until }) => now < until);
  if (state.stars.count && now >= state.stars.until) {
    state.stars.count = 0;
    showGem('constellation', { count: 0 });
  }
  if (!effects.has('circlingStones') && state.stones.nextAt !== -Infinity) {
    state.stones = { count: 0, nextAt: -Infinity };
    showGem('circlingStones', { count: 0 });
  }
}

/** Lets time pass for a player's gems. @param {any} player */
export function tickGems(player) {
  if (!ownPowers(player)) return;
  const state = gemStateOf(player);
  payDeeds(state);
  stepWisps(player);
  burnPatches(player);
  stepZones(player);
  if (!beatDue(state, 'look', LOOK_S)) return;
  const effects = workingEffects(player);
  const body = gemBody();
  // what is in the player's blood is the page's to know, whoever counts their health
  if (body && body.health > 0 && effects.has('clearBlood')) clearBlood({ player, state, body });
  if (!givesPlayer()) return;
  fade(state, effects);
  if (!body || !(body.health > 0)) return;
  takeOrbs(player);
  for (const effect of effects) BY_ITSELF[effect]?.({ player, state, body });
  watchHealth(player, effects, body.health / body.maxHealth);
}
