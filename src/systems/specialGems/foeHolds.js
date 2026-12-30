// @ts-check
// What the special gems hold on one enemy for a time: slowed, rooted, frozen, stone, blinded for one blow, fooled by a
// copy of the player, or shoved over the ground. Kept by the enemy's entity where its blows are rolled and its brain
// runs: its motor, its attack timer and the paralysis test read it. A game server tells the holds as one number of the
// enemy's record (`gh`): the page that leads the enemy obeys it, and every page draws it. A leaf.

/** The seconds that every hold, and every gem's own time, is counted by. */
let clock = () => performance.now() / 1000;
/** The time now on the gems' clock, in seconds. */
export const gemNow = () => clock();

/** A hold's bit in an enemy's record. The two slows are told apart, for each one's own strength. */
export const HOLD = Object.freeze({ frostbite: 1, slippedMoment: 2, rooted: 4, frozen: 8, stone: 16, fooled: 32 });
/** @typedef {keyof typeof HOLD} HoldKind */
/** What each slow takes off an enemy's movement and off its attacks, in per cent. */
const SLOWS = Object.freeze({
  frostbite: Object.freeze({ move: 20, attack: 10 }),
  slippedMoment: Object.freeze({ move: 50, attack: 50 }),
});
/** A boss is slowed half as much. */
const BOSS_SLOW_SHARE = 0.5;
/** An enemy that was stone cannot be again for this long after, in seconds. */
export const STONE_AGAIN_S = 10;
/** How fast a shoved enemy slides, in metres a second. */
const SHOVE_SPEED = 10;

/**
 * @typedef {object} Held
 * @property {Partial<Record<HoldKind, number>>} until when each hold ends, on this clock
 * @property {number} stoneAgain when it can be stone again
 * @property {'no'|'next'|'spent'} dazzled whether its next blow misses for a Dazzle, or has
 * @property {number} told the bits a game server says stand, over this page's own
 * @property {number[] | null} lure where the copy that fools it stands
 * @property {{ x: number, z: number, left: number } | null} shove the way it slides, and the metres still to go
 */

/** @type {WeakMap<object, Held>} */
let held = new WeakMap();
/** @param {any} entity @returns {Held} */
function holdsOf(entity) {
  const known = held.get(entity);
  if (known) return known;
  /** @type {Held} */
  const fresh = { until: {}, stoneAgain: -Infinity, dazzled: 'no', told: 0, lure: null, shove: null };
  held.set(entity, fresh);
  return fresh;
}
/** @param {any} entity @returns {Held | null} */
const known = (entity) => (entity && typeof entity === 'object' ? (held.get(entity) ?? null) : null);

/** Whether an enemy shrugs off what would hold or move it: a boss, a colossus, a raid's leader or an enemy Revenant. A
 *  slow works half as well on it. @param {any} entity */
export const resistsControl = (entity) =>
  !!(entity?.staffBoss || entity?.invasionBoss || entity?.colossus || entity?.raidLeader || entity?.revenant) ||
  (Array.isArray(entity?.bossTraits) && entity.bossTraits.length > 0);

/** Holds an enemy for `seconds`; a shorter hold never cuts a longer one. @param {any} entity @param {HoldKind} kind @param {number} seconds */
function hold(entity, kind, seconds) {
  const { until } = holdsOf(entity);
  until[kind] = Math.max(until[kind] ?? -Infinity, clock() + seconds);
}

/** Slows an enemy's movement and attacks. @param {any} entity @param {keyof typeof SLOWS} kind @param {number} seconds */
export const slowFoe = (entity, kind, seconds) => hold(entity, kind, seconds);

/** Holds an enemy where it stands. Answers whether it does: a boss walks on.
 *  @param {any} entity @param {'rooted' | 'frozen'} kind @param {number} seconds */
export function holdFoe(entity, kind, seconds) {
  if (resistsControl(entity)) return false;
  hold(entity, kind, seconds);
  return true;
}

/** Turns an enemy to stone. Answers whether it is: no boss, and none that was stone a moment ago.
 *  @param {any} entity @param {number} seconds */
export function stoneFoe(entity, seconds) {
  if (resistsControl(entity) || clock() < holdsOf(entity).stoneAgain) return false;
  hold(entity, 'stone', seconds);
  holdsOf(entity).stoneAgain = clock() + seconds + STONE_AGAIN_S;
  return true;
}

/** Makes an enemy's next blow miss, once for each enemy. Answers whether it will. @param {any} entity */
export function dazzleFoe(entity) {
  const state = holdsOf(entity);
  if (state.dazzled !== 'no') return false;
  state.dazzled = 'next';
  return true;
}
/** Whether an enemy's blow misses for a Dazzle, which it spends. @param {any} entity */
export function takeDazzledMiss(entity) {
  const state = known(entity);
  if (state?.dazzled !== 'next') return false;
  state.dazzled = 'spent';
  return true;
}

/**
 * Has an enemy take the copy of a player at `place` for the player. Its blows land on nothing meanwhile.
 * @param {any} entity @param {number[]} place @param {number} seconds
 */
export function foolFoe(entity, place, seconds) {
  hold(entity, 'fooled', seconds);
  holdsOf(entity).lure = place;
}
/** Where the copy stands that fools an enemy now, or null. @param {any} entity @returns {number[] | null} */
export const foeLure = (entity) => (foeHeldBy(entity, 'fooled') ? (known(entity)?.lure ?? null) : null);

/** Shoves an enemy `x` and `z` metres over the ground. Answers whether it slides: a boss stands.
 *  @param {any} entity @param {number} x @param {number} z */
export function shoveFoe(entity, x, z) {
  const metres = Math.hypot(x, z);
  if (resistsControl(entity) || !(metres > 0)) return false;
  holdsOf(entity).shove = { x: x / metres, z: z / metres, left: metres };
  return true;
}
/** How far a shoved enemy slides in the next `seconds`, as metres east and north, or null for one that does not.
 *  @param {any} entity @param {number} seconds @returns {{ x: number, z: number } | null} */
export function takeShove(entity, seconds) {
  const state = known(entity);
  if (!state?.shove) return null;
  const { x, z, left } = state.shove;
  const metres = Math.min(left, SHOVE_SPEED * seconds);
  state.shove = left > metres ? { x, z, left: left - metres } : null;
  return { x: x * metres, z: z * metres };
}

/** Whether a hold stands on an enemy now. @param {any} entity @param {HoldKind} kind */
export function foeHeldBy(entity, kind) {
  const state = known(entity);
  return !!state && ((state.told & HOLD[kind]) !== 0 || clock() < (state.until[kind] ?? -Infinity));
}

/** Whether an enemy is ice or stone: it neither moves, attacks nor casts. @param {any} entity */
export const foeHeldStill = (entity) => foeHeldBy(entity, 'frozen') || foeHeldBy(entity, 'stone');

/** The share of its pace an enemy keeps under the stronger slow. @param {any} entity @param {'move' | 'attack'} of */
function paceUnderSlows(entity, of) {
  if (!known(entity)) return 1;
  const slows = /** @type {(keyof typeof SLOWS)[]} */ (Object.keys(SLOWS)).filter((kind) => foeHeldBy(entity, kind));
  const most = Math.max(0, ...slows.map((kind) => SLOWS[kind][of]));
  return 1 - (most * (resistsControl(entity) ? BOSS_SLOW_SHARE : 1)) / 100;
}
/** The share of its speed an enemy walks at, 0 for a rooted one. @param {any} entity */
export const foeMovePace = (entity) => (foeHeldBy(entity, 'rooted') ? 0 : paceUnderSlows(entity, 'move'));
/** The share of its pace an enemy attacks at. @param {any} entity */
export const foeAttackPace = (entity) => paceUnderSlows(entity, 'attack');

/** The holds on an enemy as one number, for its record in a frame: 0 for none. @param {any} entity */
export function holdsWord(entity) {
  if (!known(entity)) return 0;
  return /** @type {HoldKind[]} */ (Object.keys(HOLD)).reduce(
    (word, kind) => word + (foeHeldBy(entity, kind) ? HOLD[kind] : 0),
    0,
  );
}
/** The holds a game server says stand on an enemy, until it says others. @param {any} entity @param {unknown} word
 *  @param {number[] | null} [lure] where the copy stands that fools it, for the page that runs its brain */
export function setServedHolds(entity, word, lure = null) {
  const told = Number.isInteger(word) ? /** @type {number} */ (word) : 0;
  if (told || known(entity)) Object.assign(holdsOf(entity), { told, lure });
}

/** Tests only: no hold on anyone, on a clock of the test's own in seconds. @param {(() => number) | null} [now] */
export function _resetFoeHoldsForTests(now = null) {
  held = new WeakMap();
  clock = now ?? (() => performance.now() / 1000);
}
