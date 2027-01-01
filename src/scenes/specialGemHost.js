// @ts-check
// The special gems on the page of the player who wears them: their body, their allies and the enemies this page runs, as
// the effects ask for them (systems/specialGems/gemStage.js GemMeans), and the gems' step on each frame. The hosts'
// player frame calls it (hostCombat.js playerBlowFrame), whichever scene runs.
import { exhaustionStagger } from '../ai/tactics.js';
import { isLocalPlayerTarget } from '../characters/enemy/enemyTargets.js';
import { enemyEntityWeight } from '../combat/formulas.js';
import { noteMyGiant } from '../net/peer/peerGems.js';
import { cureAllPoisons, cureParalyzation, entityIsParalyzed } from '../systems/effects.js';
import { goldStack, registerTakeListener } from '../systems/inventory.js';
import { ledHeld, serverHoldsFoesHere } from '../systems/ledDoor.js';
import { playerDoor } from '../systems/playerDoor.js';
import { nearestSwornStanding } from '../systems/revenant/revenantCompanions.js';
import { servedCasts } from '../systems/servedCasts.js';
import { alliesDoor, reprieveBundle } from '../systems/sigil/sigilSetPowers.js';
import { drawCoins } from '../systems/specialGems/coinDraw.js';
import { GEM_EFFECTS } from '../systems/specialGems/effectNumbers.js';
import { noteGemMoment } from '../systems/specialGems/gemChips.js';
import { gemEffectName } from '../systems/specialGems/effectWords.js';
import { gemNow, shoveFoe } from '../systems/specialGems/foeHolds.js';
import { noteGemLesson } from '../systems/specialGems/gemLessons.js';
import { tellGemServer } from '../systems/specialGems/gemLink.js';
import { isGiant } from '../systems/specialGems/giantForm.js';
import { ownGiant } from '../systems/specialGems/giantSize.js';
import {
  alliesNear,
  givesPlayer,
  runsFoe,
  runsOnFoot,
  setPageGemMeans,
  showGem,
} from '../systems/specialGems/gemStage.js';
import { leaveGemPlaces } from '../systems/specialGems/gemState.js';
import { landedGems, perfectDodgeGems } from '../systems/specialGems/guardGems.js';
import '../systems/specialGems/pageGems.js';
import { tickGems } from '../systems/specialGems/tickGems.js';
import { workingEffects } from '../systems/specialGems/workingGems.js';
import { maxFatigue } from '../systems/statMods.js';
import { pickupCardText, showPickups } from '../ui/pickupFeed.js';
import { setPlayerFightListener } from './hostCombat.js';

/** A touch: a game server that holds an enemy lands every one of these on it. */
const TOUCH = Object.freeze({ rangeType: 1 });
/** How far from the player a party mate still counts as an ally of the gems, in metres: past every effect's reach. */
const ALLIES_SEEN_M = 40;
/** Classic's Heal Health, as a spell record names it. */
const HEAL_HEALTH = Object.freeze({ type: 10, subType: 8 });

/** @typedef {import('../systems/specialGems/effectNumbers.js').GemEffect} GemEffect */
/** @typedef {import('../systems/specialGems/gemStage.js').GemAlly} GemAlly */

/** The player's motor at the last frame, the scene it stood in, whether it was in a jump, its jumps in the air, and when
 *  that frame was. */
const last = { /** @type {any} */ motor: null, /** @type {any} */ scene: null, jumping: false, airJumps: 0, at: 0 };

/** Whether poison is in a body, or it is paralysed. @param {any} entity */
const isIll = (entity) =>
  entityIsParalyzed(entity) ||
  (entity.activeEffects ?? []).some(
    (/** @type {any} */ kept) => kept.kind === 'poison' && !kept.ended && kept.state !== 'waiting',
  );

/** The player's body in the scene that runs now, or null before one has. */
function bodyNow() {
  const door = playerDoor();
  const entity = door?.player?.();
  const feet = door?.feet?.();
  if (!entity || !feet) return null;
  return {
    feet,
    health: entity.health,
    maxHealth: entity.maxHealth,
    magicka: entity.magicka ?? 0,
    maxMagicka: entity.maxMagicka ?? 0,
    maxFatigue: maxFatigue(entity),
    runs: !!last.motor && runsOnFoot(last.motor),
    ill: isIll(entity),
    yaw: door?.yaw?.() ?? 0,
  };
}

/** A gem's heal for a party mate, as the spell that carries it: the mate's own page gives it to them.
 *  @param {number} points @param {GemEffect} effect */
function healSpell(points, effect) {
  const { shieldRule: _none, effects, ...spell } = reprieveBundle(points);
  return { ...spell, name: gemEffectName(effect), effects: [{ ...effects[0], ...HEAL_HEALTH, durationBase: 0 }] };
}

/** The party mates near and the sworn Revenant that stands nearest. A mate's most health is not told to this page, so
 *  the player's own stands for it. @returns {GemAlly[]} */
function alliesNow() {
  const maxHealth = playerDoor()?.player?.()?.maxHealth ?? 0;
  const door = alliesDoor();
  const mates = (door?.near(ALLIES_SEEN_M) ?? []).map((mate) => ({
    feet: mate.feet,
    maxHealth,
    isSworn: false,
    heal: (/** @type {number} */ points, /** @type {GemEffect} */ effect) => {
      if (points >= 1) door?.shield(mate, healSpell(points, effect));
    },
    hurt() {},
  }));
  const sworn = nearestSwornStanding();
  if (!sworn) return mates;
  return [
    ...mates,
    {
      feet: sworn.ai.feet,
      maxHealth: sworn.entity.maxHealth,
      isSworn: true,
      heal: (/** @type {number} */ points) => mendSworn(sworn, points),
      hurt: (/** @type {number} */ points) => sworn.hurtFromFoe(points, null),
    },
  ];
}

/** Gives a sworn Revenant health, never past its most. @param {any} sworn its live record @param {number} points */
function mendSworn(sworn, points) {
  sworn.entity.health = Math.min(sworn.entity.maxHealth, sworn.entity.health + Math.round(points));
}
/** What a game server's gem did to the sworn Revenant that stands by the player: a heal, or a loss under 0.
 *  @param {number} points */
export function landOnSworn(points) {
  const sworn = nearestSwornStanding();
  if (!sworn) return;
  if (points > 0) mendSworn(sworn, points);
  else sworn.hurtFromFoe(-points, null);
}

/** Whether another machine steps an enemy's brain. @param {any} foe */
const isPuppet = (foe) => playerDoor()?.isPuppet?.(foe) === true;

/** Says what gold came to the player: the card of a pile that they pick up, or its words. @param {number} count */
function sayCoins(count) {
  const door = playerDoor();
  if (!showPickups([{ item: goldStack(count), count }], door?.player?.())) {
    door?.say?.(pickupCardText({ gold: true, count }));
  }
}
/** Shows an effect in the scene that runs now. A potion that is shared shows on those who drink of it.
 *  @param {GemEffect} effect @param {import('../systems/specialGems/gemStage.js').GemShow} show */
function show(effect, show) {
  noteGemMoment(effect);
  if (effect === 'coinDraw') sayCoins(show.count ?? 0);
  const at = effect === 'sharedDraught' ? (show.at ?? bodyNow()?.feet) : null;
  const drinkers = at ? { foes: alliesNear(at, GEM_EFFECTS.sharedDraught.radius) } : null;
  playerDoor()?.gemFx?.(effect, { ...show, ...drinkers });
}

setPageGemMeans({
  body: bodyNow,
  allies: alliesNow,
  takeMagicka(points) {
    const entity = playerDoor()?.player?.();
    if (entity) entity.magicka = Math.max(0, entity.magicka - points);
  },
  cure() {
    const entity = playerDoor()?.player?.();
    if (!entity) return;
    cureAllPoisons(entity);
    cureParalyzation(entity);
    tellGemServer({ e: 'cure' });
  },
  runs: (foe) => !servedCasts()?.holds(foe, isPuppet, TOUCH),
  hunts: (foe) => foe.ai?.target == null || isLocalPlayerTarget(foe.ai.target),
  stagger(foe) {
    if (!isPuppet(foe)) exhaustionStagger(foe.ai, foe.entity, enemyEntityWeight(foe.entity));
  },
  shove(foe, x, z) {
    if (!isPuppet(foe)) shoveFoe(foe.entity, x, z);
  },
  // the scene runs the rounds of whatever lingers on its enemies
  afflict() {},
  givesPlayer: () => !serverHoldsFoesHere(),
  give: ({ health = 0, fatigue = 0, magicka = 0 }) => playerDoor()?.restore?.(health, fatigue, magicka),
  show,
});

/** Whether the body came down from a jump since the last frame. @param {any} motor */
function cameDown(motor) {
  const wasJumping = last.jumping;
  last.jumping = motor.jumping === true;
  return wasJumping && !last.jumping && motor.grounded === true;
}

/** Whether the body jumped off the air since the last frame. @param {any} motor */
function steppedOnAir(motor) {
  const jumps = motor._airJumped ?? 0;
  const isNew = jumps > last.airJumps;
  last.airJumps = jumps;
  return isNew;
}

/** Grows the player's own body while they are a giant, and has their pose say it. Nobody grows in the saddle.
 *  @param {any} motor @param {any} entity */
function grow(motor, entity) {
  const isTall = isGiant(entity) && !motor.riding;
  const now = gemNow();
  ownGiant.step(isTall, now - last.at);
  last.at = now;
  noteMyGiant(isTall);
}

/** The gems' step, once a frame of the scene the player stands in. @param {any} motor @param {any} entity */
function frame(motor, entity) {
  const scene = playerDoor();
  if (!motor || !entity || scene?.player?.() !== entity) return;
  if (last.scene && last.scene !== scene) leaveGemPlaces(entity);
  Object.assign(last, { motor, scene });
  if (steppedOnAir(motor)) showGem('skyStep', { at: scene.feet() });
  if (cameDown(motor)) {
    landedGems(entity);
    // the server steps no body in the open country, so it is told there of the landing
    if (!givesPlayer() && workingEffects(entity).has('aftershock')) tellGemServer({ e: 'landed' });
  }
  tickGems(entity);
  drawCoins(entity);
  grow(motor, entity);
}

/** The player stepped out of an enemy's blow at the last moment. @param {any} foe its pool's record */
function dodged(foe) {
  const player = playerDoor()?.player?.();
  if (!player || !foe?.entity) return;
  if (runsFoe(foe)) perfectDodgeGems(player, foe.entity);
  else if (ledHeld(foe) && Number.isInteger(foe._gs)) tellGemServer({ e: 'dodge', i: -foe._gs });
}

setPlayerFightListener({ frame, dodged });
registerTakeListener('gem-lessons', noteGemLesson);
