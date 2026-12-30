// @ts-check
// What the special gems remember of one player: when each effect may go off again, the average hit, the hits in a row,
// the stars, the stones and what is still to happen. Kept by the player's entity, or by the seat's record on a game
// server, so each end keeps its own of the enemies it runs. It goes by the effect and not by the gem: to take a gem out
// of the eight and put it back makes nothing ready sooner.
import { gemNow } from './foeHolds.js';

/** How many hits the average hit leans on. */
const HITS_WEIGHED = 20;
/** The most things a player's gems may have still to come, so that a crowd never piles them up. */
const DEEDS_MOST = 64;
/** The most places kept for them, the oldest let go first. */
const PLACES_MOST = 64;

/** @typedef {import('./effectNumbers.js').GemEffect} GemEffect */
/** @typedef {{ at: number, run: () => void }} Deed something due at `at`, on the gems' clock */
/**
 * @typedef {object} StrikeNote the weapon hit an enemy took last
 * @property {number} at when @property {number} hit its damage @property {number} health the enemy's health before it
 * @property {readonly string[]} effects the working gems of the weapon
 */

const freshState = () => ({
  /** When each effect may go off again. @type {Map<string, number>} */
  ready: new Map(),
  /** The player's average hit, 0 before the first. */
  average: 0,
  /** Rising Tempo: the hits in a row, when the last came, when a miss did, and when the speed ends. */
  tempo: { hits: 0, at: -Infinity, missedAt: -Infinity, until: -Infinity },
  /** Twin Arts: until when the next weapon hit, and the next damage spell, gains. */
  arts: { weaponUntil: -Infinity, spellUntil: -Infinity },
  /** Pounce: the last attack, whether the wait is over and no hit came yet, and until when the hit that came still gains. */
  pounce: { attackedAt: -Infinity, armed: false, until: -Infinity },
  /** The last time the player hit an enemy or was hit by one, for Wayfinder. */
  foughtAt: -Infinity,
  /** Constellation's stars, and when they go out. */
  stars: { count: 0, until: -Infinity },
  /** Static Charge's charges. */
  charges: 0,
  /** Circling Stones: the stones up, and when the next rises. */
  stones: { count: 0, nextAt: -Infinity },
  /** Giant Form: the health lost since the last time, and until when the player is a giant. */
  giant: { lost: 0, until: -Infinity },
  /** Dust Veil: until when the sand hangs. */
  dustUntil: -Infinity,
  /** Overflow's shield, in points. */
  overflow: 0,
  /** Until when a copy of the player stands: one at a time. */
  copyUntil: -Infinity,
  /** The effects whose line the player's health is under. @type {Set<string>} */
  under: new Set(),
  /** Since when the player has been poisoned or paralysed, or null. @type {number | null} */
  illSince: null,
  /** Shared Fate: the linked enemies, and until when. @type {{ foes: any[], until: number }} */
  fate: { foes: [], until: -Infinity },
  /** When each effect with a beat of its own goes off next. @type {Map<string, number>} */
  beats: new Map(),
  /** The patches of Lingering Ground. @type {import('./spellGems.js').Patch[]} */
  patches: [],
  /** The wisps in the air. @type {import('./wisps.js').Wisp[]} */
  wisps: [],
  /** The orbs of Soul Lantern that wait. @type {{ at: number[], until: number }[]} */
  orbs: [],
  /** The flames of Fire Trail. @type {{ at: number[], until: number }[]} */
  flames: [],
  /** The bodies Coin Draw watches. @type {import('./coinDraw.js').CoinBody[]} */
  coins: [],
  /** Whether a ghost of Restless Dead fights now, and until when. */
  ghostUntil: -Infinity,
  /** The enemies a ring of Phantom Blades hangs around. @type {WeakSet<object>} */
  ringed: new WeakSet(),
  /** The last weapon hit on each enemy. @type {WeakMap<object, StrikeNote>} */
  struck: new WeakMap(),
  /** The techniques at work by themselves. @type {import('./zones.js').Zone[]} */
  zones: [],
  /** Until when Smokescreen hides the player. */
  hiddenUntil: -Infinity,
  /** The enemies that a gem's own damage felled. @type {WeakSet<object>} */
  felled: new WeakSet(),
  /** What is still to come, soonest first. @type {Deed[]} */
  deeds: [],
  /** The places in the scene that those lean on, moved with it. @type {number[][]} */
  places: [],
});
/** @typedef {ReturnType<typeof freshState>} GemState */

/** @type {WeakMap<object, GemState>} */
let states = new WeakMap();

/** What the gems remember of a player. @param {any} entity @returns {GemState} */
export function gemStateOf(entity) {
  const known = states.get(entity);
  if (known) return known;
  const fresh = freshState();
  states.set(entity, fresh);
  return fresh;
}

/** A game server read a seat's record again: the new sheet goes on with what the gems remember of the old one.
 *  @param {any} from @param {any} to */
export function carryGemState(from, to) {
  const state = from && to ? states.get(from) : null;
  if (state) states.set(to, state);
}

/**
 * What goes with a player to another room of a game server, as plain data with its times on the wall clock, in
 * milliseconds: what is worn out, charged and counted. What was still to come stays behind, as it does at a door
 * (leaveGemPlaces). Null for a player the gems remember nothing of.
 * @param {any} entity @param {number} wallMs the wall clock now
 */
export function packGemState(entity, wallMs) {
  const state = entity ? states.get(entity) : null;
  if (!state) return null;
  const wall = (/** @type {number} */ time) => (Number.isFinite(time) ? wallMs + (time - gemNow()) * 1000 : null);
  const wallOf = (/** @type {Map<string, number>} */ times) => [...times].map(([key, time]) => [key, wall(time)]);
  const { average, charges, overflow, stars, stones, giant, dustUntil, ready, beats } = state;
  return {
    counts: { average, charges, overflow },
    stars: { count: stars.count, until: wall(stars.until) },
    stones: { count: stones.count, nextAt: wall(stones.nextAt) },
    giant: { lost: giant.lost, until: wall(giant.until) },
    dustUntil: wall(dustUntil),
    ready: wallOf(ready),
    beats: wallOf(beats),
  };
}

/** Lays what `packGemState` took in another room on the player here. @param {any} entity
 *  @param {any} packed @param {number} wallMs the wall clock now */
export function unpackGemState(entity, packed, wallMs) {
  if (!entity || !packed) return;
  const here = (/** @type {number | null} */ time) => (time === null ? -Infinity : gemNow() + (time - wallMs) / 1000);
  const hereOf = (/** @type {[string, number | null][]} */ times) =>
    new Map(times.map(([key, time]) => [key, here(time)]));
  const { counts, stars, stones, giant, dustUntil, ready, beats } = packed;
  Object.assign(gemStateOf(entity), {
    ...counts,
    stars: { count: stars.count, until: here(stars.until) },
    stones: { count: stones.count, nextAt: here(stones.nextAt) },
    giant: { lost: giant.lost, until: here(giant.until) },
    dustUntil: here(dustUntil),
    ready: hereOf(ready),
    beats: hereOf(beats),
  });
}

/** Whether an effect may go off now. Does not spend it. @param {GemState} state @param {GemEffect} effect */
export const isReady = (state, effect) => gemNow() >= (state.ready.get(effect) ?? -Infinity);

/** Takes an effect's turn, which comes back after `cooldown` seconds. Answers whether it had one.
 *  @param {GemState} state @param {GemEffect} effect @param {number} cooldown */
export function takeTurn(state, effect, cooldown) {
  if (!isReady(state, effect)) return false;
  state.ready.set(effect, gemNow() + cooldown);
  return true;
}

/** Whether an effect's beat is due, which it then takes: once each `every` seconds. @param {GemState} state
 *  @param {GemEffect | 'look'} effect @param {number} every */
export function beatDue(state, effect, every) {
  if (gemNow() < (state.beats.get(effect) ?? -Infinity)) return false;
  state.beats.set(effect, gemNow() + every);
  return true;
}

/** Counts one hit into the average. @param {GemState} state @param {number} hit */
export function noteAverage(state, hit) {
  if (!(hit > 0)) return;
  state.average = state.average > 0 ? state.average + (hit - state.average) / HITS_WEIGHED : hit;
}

/** Has `run` happen `seconds` from now, when the gems' clock is next paid. Past the most, the new one never comes.
 *  @param {GemState} state @param {number} seconds @param {() => void} run */
export function plan(state, seconds, run) {
  if (state.deeds.length >= DEEDS_MOST) return;
  state.deeds.push({ at: gemNow() + seconds, run });
  state.deeds.sort((one, other) => one.at - other.at);
}

/** A copy of a place that something still to come leans on: it moves as the scene does. @param {GemState} state
 *  @param {readonly number[]} at @returns {number[]} */
export function keepPlace({ places }, at) {
  const kept = [...at];
  places.push(kept);
  if (places.length > PLACES_MOST) places.shift();
  return kept;
}

/** The scene's origin moved by `offset`, and every place in it with it. @param {any} entity @param {readonly number[]} offset */
export function shiftGemPlaces(entity, offset) {
  const { places, patches, wisps, orbs, flames, zones } = gemStateOf(entity);
  const all = new Set([...places, ...[...patches, ...wisps, ...orbs, ...flames, ...zones].map(({ at }) => at)]);
  for (const at of all) for (let axis = 0; axis < at.length; axis++) at[axis] += offset[axis];
}

/** The player stands in another scene: what was still to come, and what lay on the ground there, stays behind.
 *  @param {any} entity */
export function leaveGemPlaces(entity) {
  const { deeds, places, patches, wisps, orbs, flames, coins, ringed, zones, hiddenUntil, ghostUntil } = freshState();
  const left = { deeds, places, patches, wisps, orbs, flames, coins, ringed, zones, hiddenUntil, ghostUntil };
  Object.assign(gemStateOf(entity), left);
}

/** Runs what came due, soonest first. @param {GemState} state */
export function payDeeds(state) {
  while (state.deeds.length && state.deeds[0].at <= gemNow()) /** @type {Deed} */ (state.deeds.shift()).run();
}

/** Tests only: the gems remember nobody. */
export function _resetGemStatesForTests() {
  states = new WeakMap();
}
