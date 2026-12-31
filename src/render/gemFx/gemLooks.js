// @ts-check
// Which look each special gem's effect and each of the six gem techniques has, how long it lasts, and what a new show of
// an effect does to the looks that are already there: a stone joins the others, a shield flares or breaks, an orb goes to
// who takes it. The effects without a look of their own have only their picture on the screen's edge, or a sound.
import { SHIELD_FLIES_S } from './looks/crystalShield.js';
import * as body from './looks/bodyLooks.js';
import * as guard from './looks/guardLooks.js';
import * as strike from './looks/strikeLooks.js';
import * as technique from './looks/techniqueLooks.js';

/**
 * @typedef {object} Show what a look is started with. Bodies are the scene's own records, so that it goes with them.
 * @property {any} [foe] @property {any[]} [foes] @property {Place} [at] @property {number} [count]
 * @property {number} [seconds] @property {string | null} [element] @property {any} [memory]
 * @property {{ feet: Place, yaw: number }} [by] another player whose it is, and where they stand now
 */

/** Seconds that a look runs on after the effect's own. @param {number} more */
const longer =
  (more) =>
  (/** @type {Show} */ { seconds = 0 }) =>
    seconds + more;
/** @typedef {import('./looks/lookParts.js').GemPainter} GemPainter */
/** @typedef {import('./looks/lookParts.js').Moment} Moment */
/** @typedef {import('./gemPainter.js').Place} Place */
/** @typedef {{ name: string, look: Look, show: Show, age: number, count: number, seed: number, memory: any, at: Place }} Live */
/** How long a wisp waits for an enemy before it is gone, with the time it floats out, in seconds. */
const WISPS_WAIT_S = 6;
/**
 * @typedef {object} Look
 * @property {(brush: GemPainter, moment: Moment) => void} draw
 * @property {number | ((show: Show) => number)} lasts seconds, Infinity for one that something else ends
 * @property {'foe' | 'one'} [alone] a new one takes the place of the last: on the same enemy, or anywhere
 * @property {'copy' | 'ghost'} [figure] the body that is drawn with it (gemBodies.js)
 */
/** A Brand's burst, for one element. @param {'fire' | 'frost' | 'shock' | 'poison' | 'magic'} element @returns {Look} */
const brand = (element) => ({ draw: strike.brandOf(element), lasts: strike.BRAND_S, alone: 'foe' });

/**
 * @typedef {object} Stage what a show may do
 * @property {(name: string, show: Show) => Live | null} start
 * @property {(name: string) => Live[]} live those of a name, the oldest first
 * @property {(live: Live) => void} end @property {() => Place} player where the player stands
 * @property {(name: string, show: Show, index?: number) => void} hear plays its sounds: `start` does it by itself
 */

/** @type {Readonly<Record<string, Look>>} */
export const GEM_LOOKS = Object.freeze({
  frostbite: { draw: strike.frostbite, lasts: longer(0.4), alone: 'foe' },
  dazzle: { draw: strike.dazzle, lasts: 2, alone: 'foe' },
  graspingVines: { draw: strike.graspingVines, lasts: longer(1), alone: 'foe' },
  stormArc: { draw: strike.stormArc, lasts: 1.1 },
  skystone: { draw: strike.skystone, lasts: longer(1.7) },
  firebrand: brand('fire'),
  frostbrand: brand('frost'),
  stormbrand: brand('shock'),
  venombrand: brand('poison'),
  spellbrand: brand('magic'),
  mindOfFire: brand('fire'),
  mindOfFrost: brand('frost'),
  mindOfStorms: brand('shock'),
  mindOfVenom: brand('poison'),
  mindOfMagic: brand('magic'),
  emberBurst: { draw: strike.emberBurst, lasts: 2 },
  wispsHang: { draw: strike.wispsHang, lasts: WISPS_WAIT_S },
  wispFlies: { draw: strike.wispFlies, lasts: longer(0.5) },
  phantomBlades: { draw: strike.phantomBlades, lasts: longer(1.5) },
  hailstorm: { draw: strike.hailstorm, lasts: longer(0.2) },
  maelstrom: { draw: strike.maelstrom, lasts: 1.6 },
  pounce: { draw: strike.pounce, lasts: 0.65, alone: 'foe' },
  sharedFate: { draw: strike.sharedFate, lasts: longer(0.3), alone: 'one' },
  contagion: { draw: strike.contagion, lasts: 2.1 },
  aftershock: { draw: guard.aftershock, lasts: 1.2 },
  dustVeil: { draw: guard.dustVeil, lasts: longer(0.4), alone: 'one' },
  frostNova: { draw: guard.frostNova, lasts: longer(0.9) },
  breakwater: { draw: guard.breakwater, lasts: 1.2 },
  reflect: { draw: guard.sendsSpellBack, lasts: 1.15 },
  staticCharge: { draw: guard.staticCharge, lasts: Infinity, alone: 'one' },
  chargeWave: { draw: guard.chargeWaveAt, lasts: 0.75 },
  chargedFoes: { draw: guard.chargedFoes, lasts: 1.1 },
  ringingShield: { draw: guard.ringingShield, lasts: 1, alone: 'one' },
  shatterward: { draw: guard.shatterward, lasts: 1.4 },
  overflow: { draw: guard.overflow, lasts: Infinity, alone: 'one' },
  shieldBreaks: { draw: guard.shieldBreaks, lasts: SHIELD_FLIES_S },
  circlingStones: { draw: guard.circlingStones, lasts: Infinity, alone: 'one' },
  stoneFlies: { draw: guard.stoneFlies, lasts: 1.2 },
  slippedMoment: { draw: guard.slippedMoment, lasts: longer(0.1), alone: 'one' },
  arcaneSkin: { draw: guard.arcaneSkin, lasts: 0.75, alone: 'one' },
  skyStep: { draw: guard.skyStep, lasts: 1.2 },
  fireTrail: { draw: guard.fireTrail, lasts: longer(0) },
  afterimage: { draw: guard.copyStars, lasts: longer(0.35), figure: 'copy' },
  decoy: { draw: guard.copyStars, lasts: longer(0.35), figure: 'copy' },
  soulLantern: { draw: body.soulLantern, lasts: longer(0) },
  guardianFlame: { draw: body.guardianFlame, lasts: Infinity, alone: 'one' },
  lastReserve: { draw: body.lastReserve, lasts: 2.1, alone: 'one' },
  coinDraw: { draw: body.coinDraw, lasts: 2.6 },
  sharedDraught: { draw: body.sharedDraught, lasts: 3.4, alone: 'one' },
  healingLight: { draw: body.healingLight, lasts: longer(0.2) },
  splitBolt: { draw: body.splitBolt, lasts: 1 },
  lingeringGround: { draw: body.lingeringGround, lasts: longer(0.35) },
  constellation: { draw: body.constellation, lasts: Infinity, alone: 'one' },
  starsFall: { draw: body.starsFall, lasts: body.STARS_FALL_S },
  restlessDead: { draw: body.ghostMist, lasts: longer(0), alone: 'one', figure: 'ghost' },
  ghostStrikes: { draw: body.ghostStrikes, lasts: 0.4 },
  tornado: { draw: technique.tornado, lasts: longer(0.3), alone: 'one' },
  fireTornado: { draw: technique.fireTornado, lasts: longer(0.35) },
  dragonBreath: { draw: technique.dragonBreath, lasts: longer(0.9), alone: 'one' },
  basaltWave: { draw: technique.basaltWave, lasts: 2.6 },
  stoneGaze: { draw: technique.stoneGaze, lasts: 1.2 },
  smokescreen: { draw: technique.smokescreen, lasts: longer(0.7) },
  burning: { draw: guard.catchesFire, lasts: longer(0), alone: 'foe' },
  turnsToStone: { draw: technique.turnsToStone, lasts: 1, alone: 'foe' },
});

/** The metres between two places over the ground. @param {Place} one @param {Place} other */
const apart = (one, other) => Math.hypot(one[0] - other[0], one[2] - other[2]);
/** How near an orb, or where wisps hang, lies to the place that a show of it names, in metres. */
const SAME_PLACE_M = 1;
/** How near the player is to an orb that they took, and nobody else, in metres. */
const OWN_ORB_M = 2.5;

/** The look of a name that stays, started if it is not there. @param {Stage} stage @param {string} name
 *  @param {Show} show */
const standing = (stage, name, show) => stage.live(name)[0] ?? stage.start(name, show);
/** Ends every look of a name. @param {Stage} stage @param {string} name */
const endAll = (stage, name) => stage.live(name).forEach(stage.end);

/** What a show of an effect does, where it is more than to start the look of its name.
 *  @type {Readonly<Record<string, (stage: Stage, show: Show) => void>>} */
const PLAYS = Object.freeze({
  /** With an enemy alone the wisps leave it, and with a place one of them flies from there. */
  seekingWisps(stage, show) {
    if (!show.at) {
      stage.start('wispsHang', { ...show, at: show.foe?.ai.feet });
      return;
    }
    const { at } = show;
    const hanging = stage.live('wispsHang').find((live) => apart(live.at, at) < SAME_PLACE_M);
    const index = hanging ? (hanging.memory.gone ?? 0) : 0;
    if (hanging) hanging.memory.gone = index + 1;
    if (hanging && index + 1 >= hanging.count) stage.end(hanging);
    stage.start('wispFlies', { ...show, memory: { index } });
  },
  sharedFate(stage, show) {
    if (!show.foes?.length) {
      for (const live of stage.live('sharedFate')) live.memory.sharedAt = live.age;
      return;
    }
    const last = stage.live('sharedFate')[0];
    const isSame = last?.show.foe === show.foe;
    const fresh = stage.start('sharedFate', show);
    // the strands stand already when the same enemy is struck again
    if (fresh && isSame) Object.assign(fresh, { age: 1, memory: { sharedAt: 1 } });
  },
  staticCharge(stage, show) {
    if (show.foes?.length || (show.count ?? 0) >= guard.CHARGES) {
      endAll(stage, 'staticCharge');
      stage.start('chargeWave', {});
      stage.start('chargedFoes', { foes: show.foes });
      return;
    }
    const live = standing(stage, 'staticCharge', show);
    if (!live) return;
    live.count = show.count ?? 0;
    (live.memory.charged ??= [])[live.count - 1] = live.age;
    if (live.count) stage.hear('chargeGathers', show, live.count - 1);
    else stage.end(live);
  },
  overflow(stage, show) {
    const known = stage.live('overflow')[0];
    if (!show.count) {
      if (known) stage.end(known);
      if (known) stage.start('shieldBreaks', { memory: { stood: known.age } });
      return;
    }
    const live = known ?? stage.start('overflow', show);
    if (known && show.count < known.count) known.memory.struckAt = known.age;
    if (live) live.count = show.count;
  },
  /** With an enemy a stone flies at it. The count is what is left. */
  circlingStones(stage, show) {
    if (show.foe) stage.start('stoneFlies', { foe: show.foe });
    const count = show.count ?? 0;
    if (!count) {
      endAll(stage, 'circlingStones');
      return;
    }
    const live = standing(stage, 'circlingStones', show);
    if (!live) return;
    if (count > live.count || !live.memory.raised) {
      (live.memory.raised ??= [])[count - 1] = live.age;
      stage.hear('stoneRises', show, count - 1);
    }
    live.count = count;
  },
  /** With no seconds left, somebody took the orb. */
  soulLantern(stage, show) {
    if (show.seconds) {
      stage.start('soulLantern', show);
      return;
    }
    const { at } = show;
    const orb =
      at && stage.live('soulLantern').find((live) => !live.memory.takenAt && apart(live.at, at) < SAME_PLACE_M);
    if (!orb) return;
    orb.memory = { takenAt: orb.age, isMine: apart(stage.player(), orb.at) < OWN_ORB_M };
    orb.show = { ...orb.show, seconds: orb.age + 2 };
  },
  guardianFlame(stage, show) {
    const live = standing(stage, 'guardianFlame', {});
    if (!live || !show.foe) return;
    live.show = { foe: show.foe };
    live.memory.struckAt = live.age;
    stage.hear('flameDarts', show);
  },
  constellation(stage, show) {
    if (show.foes?.length) stage.start('starsFall', show);
    const count = show.count ?? 0;
    if (!count) {
      endAll(stage, 'constellation');
      return;
    }
    const live = standing(stage, 'constellation', show);
    if (!live) return;
    if (count > live.count || !live.memory.lit) {
      (live.memory.lit ??= [])[count - 1] = { time: live.age, at: show.at };
      stage.hear('starLights', show, count - 1);
    }
    live.count = count;
  },
  /** With a place the ghost rises there from the enemy named, and without one it strikes that enemy. */
  restlessDead(stage, show) {
    if (show.at) {
      stage.start('restlessDead', show);
      return;
    }
    for (const live of stage.live('restlessDead')) Object.assign(live.memory, { prey: show.foe, struckAt: live.age });
    stage.start('ghostStrikes', show);
  },
});

/** Has an effect or a technique show itself, and be heard. @param {Stage} stage @param {string} name @param {Show} show */
export function playLook(stage, name, show) {
  const plays = PLAYS[name];
  if (plays) plays(stage, show);
  else if (GEM_LOOKS[name]) stage.start(name, show);
  else stage.hear(name, show);
}
