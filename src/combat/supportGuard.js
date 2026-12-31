// @ts-check
// How a player's worn affixes that add no damage (systems/loot/supportAffixes.js) answer a foe's blow while it is
// rolled: a critical hit made a normal one, a foe that strikes for less after weakening hits, and the graze's own part.
// The page and the game server roll a foe's blow through the same formula, so both read these.
import { entitySupport } from '../systems/entityMods.js';
import { SUPPORT_MOST } from '../systems/loot/supportAffixes.js';
import { GRAZE_KEEPS, isFoeBlowAtPlayer } from './dodgeRoll.js';

/** What a graze keeps of a hit on a wearer of the most Evasive; between none and that, its share of the way there. */
const GRAZE_KEEPS_AT_MOST_EVASIVE = 0.35;
/** How long a weakening hit lowers its foe's damage, in seconds. The next one starts the time again. */
export const WEAKENED_SECONDS = 6;
/** How many hits add up on one foe. */
export const WEAKENED_HITS = 5;

/**
 * Whether Tempered armour turns a foe's critical hit on a player into a normal one. It rolls only for a wearer of it.
 * @param {any} attacker @param {any} target @param {() => number} rolls @returns {boolean}
 */
export function temperedTurns(attacker, target, rolls) {
  const chance = isFoeBlowAtPlayer(attacker, target) ? entitySupport(target, 'tempered') : 0;
  return chance > 0 && rolls() * 100 < chance;
}

/** What the Evasive armour `target` wears adds to a foe's grazing hits (dodgeRoll.js landsPastDodging). @param {any} target */
export function evasiveGraze(target) {
  const chance = entitySupport(target, 'evasive');
  return { chance, keeps: GRAZE_KEEPS - ((GRAZE_KEEPS - GRAZE_KEEPS_AT_MOST_EVASIVE) * chance) / SUPPORT_MOST.evasive };
}

/** Each weakened foe's hits, what they take off its damage in per cent, and until when. */
const weakened = /** @type {WeakMap<object, { hits: number, less: number, until: number }>} */ (new WeakMap());
/** The seconds the weakening is counted by. */
const clock = () => performance.now() / 1000;

/**
 * A weakening hit landed on `foe`: it deals `less` per cent less for a time, beside the hits before it.
 * @param {object} foe the foe's entity @param {number} less @param {number} [now]
 */
export function weakenFoe(foe, less, now = clock()) {
  const held = weakened.get(foe);
  const fresh = !held || now >= held.until;
  const hits = fresh ? 0 : held.hits;
  const before = fresh ? 0 : held.less;
  weakened.set(foe, {
    hits: Math.min(WEAKENED_HITS, hits + 1),
    less: hits < WEAKENED_HITS ? Math.min(SUPPORT_MOST.weakening, before + less) : before,
    until: now + WEAKENED_SECONDS,
  });
}

/** The share of its damage a foe still deals, of 1. @param {any} foe the foe's entity @param {number} [now] */
export function weakenedShare(foe, now = clock()) {
  const held = foe && typeof foe === 'object' ? weakened.get(foe) : null;
  return held && now < held.until ? 1 - held.less / 100 : 1;
}

/** A foe's blow of `damage` after the weakening hits on it, never less than 1. @param {any} foe @param {number} damage */
export function weakenedBlow(foe, damage) {
  const share = foe?.isPlayer || !(damage > 0) ? 1 : weakenedShare(foe);
  return share === 1 ? damage : Math.max(1, Math.round(damage * share));
}
