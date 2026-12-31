// @ts-check
// The one heal and the one magicka gift a power gives the player's own entity: the loot's leech and heals, the sets', and
// the magicka they return. It stands below lootPowers.js and sigilSetPowers.js, so neither imports the other to reach it:
// a cycle there would read the set powers' registries before they stood. Pure but for the fraction it carries. Every
// heal of the player's comes through `healWhole`, so the points past full health are told in one place.

/** What lessens the heals that land on a player, by name. @type {Map<string, (entity: any) => number>} */
const _healShares = new Map();
/**
 * Registers by `name` a share of every heal that lands: `fn(entity)` answers it, of 1. What is not a function removes it.
 * @param {string} name @param {((entity: any) => number) | null} fn
 */
export function registerHealShare(name, fn) {
  if (typeof fn === 'function') _healShares.set(name, fn);
  else _healShares.delete(name);
}
/** The share of a heal that lands on `entity`, of 1. @param {any} entity @returns {number} */
export const healShareOf = (entity) => [..._healShares.values()].reduce((share, fn) => share * fn(entity), 1);

let _landedOwed = 0; // the fraction of a heal a host's own door lands, carried to its next
/**
 * The whole points that land on `entity` of a heal of `points` a host's own door gives, the fraction carried. A rest,
 * a healer and a health a game server sent land whole and never ask.
 * @param {any} entity @param {number} points @returns {number}
 */
export function healLanding(entity, points) {
  const share = healShareOf(entity);
  if (share === 1 || !(points > 0)) return points;
  const exact = points * share + _landedOwed;
  const whole = Math.floor(exact + 1e-9);
  _landedOwed = exact - whole;
  return whole;
}

/** Who hears of the points of a heal past full health, by name. @type {Map<string, (entity: any, points: number) => void>} */
const _pastFull = new Map();
/** Registers by `name` who hears of the points of a heal past full health. What is not a function removes it.
 *  @param {string} name @param {((entity: any, points: number) => void) | null} fn */
export function registerHealPastFull(name, fn) {
  if (typeof fn === 'function') _pastFull.set(name, fn);
  else _pastFull.delete(name);
}

/** Gives an entity `points` of health, never past its most, and tells what was past it. Answers what it healed.
 *  @param {any} entity @param {number} points @returns {number} */
export function healWhole(entity, points) {
  if (!(points > 0)) return 0;
  const before = entity.health ?? 0;
  const most = Number.isFinite(entity.maxHealth) ? entity.maxHealth : before + points;
  entity.health = Math.min(most, before + points);
  const healed = entity.health - before;
  if (points > healed) for (const fn of _pastFull.values()) fn(entity, points - healed);
  return healed;
}

let _healOwed = 0; // a heal's fraction, carried to the next heal
/** Heal MY entity by `amount` - the share that lands, the fraction carried, never past its maximum, never a body.
 *  Answers what it healed. */
export function healMine(entity, amount) {
  if (!entity || !(entity.health > 0) || !(amount > 0)) return 0;
  const exact = amount * healShareOf(entity) + _healOwed;
  const whole = Math.floor(exact + 1e-9);
  _healOwed = exact - whole;
  return healWhole(entity, whole);
}

let _manaOwed = 0; // a magicka gift's fraction, carried to the next
/** SCHOOLS3: give MY entity `amount` magicka - the fraction carried, never past its maximum. LOOT4's (lootPowers.js
 *  gainMana, moved here when the paths' riders and passives needed it too: one home, one carry). */
export function manaMine(entity, amount) {
  if (!entity || !(amount > 0) || !Number.isFinite(entity.magicka)) return;
  const exact = amount + _manaOwed;
  const whole = Math.floor(exact + 1e-9);
  _manaOwed = exact - whole;
  if (whole > 0)
    entity.magicka = Math.min(
      Number.isFinite(entity.maxMagicka) ? entity.maxMagicka : entity.magicka + whole,
      entity.magicka + whole,
    );
}

/** Tests only: no fraction carried. */
export function _resetPlayerHealForTests() {
  _healOwed = 0;
  _landedOwed = 0;
  _manaOwed = 0;
}
