// @ts-check
// The level gate: a young character finds Rare and Legendary gear less often, and more often as it grows. Before a
// rarity roll, the roller's level scales the Rare and Legendary thresholds (lootRarity.js rarityChances). Magic is
// never scaled, and the source still decides the odds.
//
// The rates live outside the repository, in the account service's loot_rates table, which an Admin sets on the staff
// page. The game server reads them from there (game-server/src/lootRatesPull.js) and installs them with setLootRates.
// With no rates installed nothing is gated: offline play, a test, a tool, or a realm whose rates are not set yet.

/**
 * One tier's curve. The factor is `floor` up to level `holdTo`, then rises in a straight line to 1 at level `fullAt`.
 * With a `step`, the line starts at `step` on the level after `holdTo` instead of at the floor.
 * @typedef {{ floor: number, holdTo: number, step: number | null, fullAt: number }} GateCurve
 */
/**
 * The gate's rates: a curve for each gated tier, and the level the drought starts counting at.
 * @typedef {{ rare: GateCurve, legendary: GateCurve, droughtFrom: number }} LootRates
 */

/** The highest level a rate may name: far past any level a character reaches. */
export const GATE_LEVEL_MAX = 1000;

const CURVE_KEYS = Object.freeze(['floor', 'holdTo', 'step', 'fullAt']);
const RATES_KEYS = Object.freeze(['rare', 'legendary', 'droughtFrom']);

/** @param {unknown} value @returns {value is Record<string, unknown>} */
const isPlainObject = (value) => !!value && typeof value === 'object' && !Array.isArray(value);
/** @param {unknown} value */
const isFraction = (value) => typeof value === 'number' && Number.isFinite(value) && value >= 0 && value <= 1;
/** @param {unknown} value */
const isGateLevel = (value) =>
  Number.isSafeInteger(value) && /** @type {number} */ (value) >= 1 && /** @type {number} */ (value) <= GATE_LEVEL_MAX;
/** Whether `value` names only keys from `allowed`, so a misspelt key is refused rather than read as missing. */
const onlyKeys = (/** @type {Record<string, unknown>} */ value, /** @type {readonly string[]} */ allowed) =>
  Object.keys(value).every((key) => allowed.includes(key));

/**
 * A tier's curve as the gate reads it, or null when it is not one. A step must sit between the floor and 1, and the
 * line must have at least one level to climb after it.
 * @param {unknown} value
 * @returns {GateCurve | null}
 */
export function gateCurveOf(value) {
  if (!isPlainObject(value) || !onlyKeys(value, CURVE_KEYS)) return null;
  const { floor, holdTo, fullAt } = value;
  const step = value.step ?? null;
  if (!isFraction(floor) || !isGateLevel(holdTo) || !isGateLevel(fullAt)) return null;
  if (step !== null && (!isFraction(step) || /** @type {number} */ (step) < /** @type {number} */ (floor))) return null;
  const firstClimbLevel = /** @type {number} */ (holdTo) + (step === null ? 0 : 1);
  if (/** @type {number} */ (fullAt) <= firstClimbLevel) return null;
  return Object.freeze({
    floor: /** @type {number} */ (floor),
    holdTo: /** @type {number} */ (holdTo),
    step: /** @type {number | null} */ (step),
    fullAt: /** @type {number} */ (fullAt),
  });
}

/**
 * The gate's rates as the gate reads them, frozen, or null when `value` is not a whole set of rates. Every key is
 * required and no other key is taken.
 * @param {unknown} value
 * @returns {LootRates | null}
 */
export function lootRatesOf(value) {
  if (!isPlainObject(value) || !onlyKeys(value, RATES_KEYS)) return null;
  const rare = gateCurveOf(value.rare);
  const legendary = gateCurveOf(value.legendary);
  if (!rare || !legendary || !isGateLevel(value.droughtFrom)) return null;
  return Object.freeze({ rare, legendary, droughtFrom: /** @type {number} */ (value.droughtFrom) });
}

/** @type {LootRates | null} */
let installedRates = null;

/**
 * Installs the rates every gate reads from now on. Null takes them away, so nothing is gated. A value that is not a
 * whole set of rates changes nothing.
 * @param {unknown} value the rates, as lootRatesOf reads them, or null
 * @returns {boolean} whether the rates installed now are `value`'s
 */
export function setLootRates(value) {
  if (value === null || value === undefined) {
    installedRates = null;
    return true;
  }
  const rates = lootRatesOf(value);
  if (!rates) return false;
  installedRates = rates;
  return true;
}

/** The rates installed now, or null when there are none. @returns {LootRates | null} */
export const installedLootRates = () => installedRates;

/** A level as a whole number of at least 1. @param {unknown} level */
const wholeLevel = (level) => Math.max(1, Math.floor(Number(level) || 1));

/**
 * A curve's factor at a level: from 0 to 1.
 * @param {GateCurve} curve @param {number} level
 */
export function curveFactor(curve, level) {
  const at = wholeLevel(level);
  if (at <= curve.holdTo) return curve.floor;
  if (at >= curve.fullAt) return 1;
  const startLevel = curve.step === null ? curve.holdTo : curve.holdTo + 1;
  const startFactor = curve.step === null ? curve.floor : curve.step;
  return startFactor + ((1 - startFactor) * (at - startLevel)) / (curve.fullAt - startLevel);
}

/** The Rare threshold's factor at a level: 1 when no rates are installed. @param {number} level */
export const rareGate = (level) => (installedRates ? curveFactor(installedRates.rare, level) : 1);

/** The Legendary threshold's factor at a level: 1 when no rates are installed. @param {number} level */
export const legendaryGate = (level) => (installedRates ? curveFactor(installedRates.legendary, level) : 1);

/** A level the gate reads: a positive finite number (a number's string too), else null for no gate. @param {unknown} level */
export function gateLevel(level) {
  const value = Number(level); // null and '' read 0: no level
  return Number.isFinite(value) && value > 0 ? value : null;
}

/**
 * Whether the drought is held at this level: under the rates' droughtFrom. Never with no level or no rates.
 * @param {unknown} level
 */
export const droughtHeld = (level) =>
  installedRates !== null && gateLevel(level) != null && wholeLevel(level) < installedRates.droughtFrom;

/** @type {(() => unknown) | null} */
let registeredLevel = null;
/** The level of the withRollerLevel scope running now, or null outside one. @type {{ level: number | null } | null} */
let scopedLevel = null;

/** Registers the roller's level (a function answering a number), or clears it with null. @param {unknown} fn */
export function registerRollerLevel(fn) {
  registeredLevel = typeof fn === 'function' ? /** @type {() => unknown} */ (fn) : null;
}

/**
 * Runs `fn` with the roller's level `level`: every gate under it reads that level, never the registered player's, so
 * every client rolls a shared container alike. Null rolls ungated. Nests, and answers `fn`'s answer.
 * @template T
 * @param {unknown} level @param {() => T} fn
 * @returns {T}
 */
export function withRollerLevel(level, fn) {
  const outer = scopedLevel;
  scopedLevel = { level: gateLevel(level) };
  let out;
  try {
    out = fn();
  } finally {
    scopedLevel = outer;
  }
  // the scope is synchronous: an async body would read no scope past its first await
  if (out && typeof (/** @type {any} */ (out).then) === 'function')
    throw new TypeError('withRollerLevel: the body must be synchronous');
  return out;
}

/**
 * The roller's level now: a scope's (withRollerLevel), else the registered one, or null when there is none or it
 * answers nonsense.
 * @returns {number | null}
 */
export function rollerLevel() {
  if (scopedLevel) return scopedLevel.level;
  if (!registeredLevel) return null;
  try {
    return gateLevel(registeredLevel());
  } catch {
    return null;
  }
}
