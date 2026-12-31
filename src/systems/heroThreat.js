// @ts-check
// The hero's threat: past level 10 and Renown 15 the foes answer the hero, compounding with each step as the hero's own
// growth does. Damage carries more of it than health: the danger is the blow, never only a longer fight. It is read
// where a foe is built, off the builder's player, so a foe's blows at me are my own threat's, and a puppet's health is
// its owner's word. Every dungeon foe and every foe of the wilds takes it, over its kind's own scale. An ally, the
// watch, a town's or a building's ground, a made level and a body the relay keeps take none, and neither does any foe
// while the loot ladder is off. Not a DFU member: DFU's monsters stand at their row whatever the player's level.

import { effectiveLevel } from './mentorMode.js';
import { ownPowers, servedRecord } from './ownPowers.js';
import { powersRenown, sigilRenown } from './sigil/sigil.js';
import { lootRarityOn } from './loot/lootRarity.js';
import { harderEnemiesOpen } from '../net/harderEnemiesSwitch.js';

/** THE TUNING TABLE. `from`: the first level that pays nothing; `to`: the last that pays; `damage` and `health`: the
 *  factor each level between them stands on a foe, compounding; `missCut`: the percent of a foe's chance to miss the
 *  player each level takes away, summed, so a level-30 hero's foes miss 30% less often. Dodging and evasion gear grow
 *  with the hero and a blow that misses carries no damage, so the level track pays it too. Renown pays none. */
export const HERO_THREAT = Object.freeze({
  level: Object.freeze({ from: 10, to: 30, damage: 1.07, health: 1.04, missCut: 1.5 }),
  renown: Object.freeze({ from: 15, to: 50, damage: 1.01, health: 1.005, missCut: 0 }),
});

/**
 * What enemies gain while the switch `harderEnemies` is on (harderEnemiesSwitch.js): `health` in place of the level
 * track's, and `marked`, what an elite's or a champion's health is multiplied by over that, at the first paying level,
 * halfway and at the last, in a straight line between them.
 */
export const HARDER_THREAT = Object.freeze({ health: 1.06, marked: Object.freeze([1, 1.2, 2.5]) });

/** @typedef {{ damage: number, health: number, missCut: number, level: number, renown: number, harder: number, marked: number }} HeroThreat
 * `harder` the part of `health` the switch adds; `marked` what an elite or a champion has over `health` */

/** HARDER_THREAT.marked after `steps` of the level track. @param {number} steps */
function markedHealthAt(steps) {
  const { from, to } = HERO_THREAT.level;
  const points = HARDER_THREAT.marked;
  const along = (steps / (to - from)) * (points.length - 1);
  const before = Math.min(points.length - 2, Math.floor(along));
  return points[before] + (points[before + 1] - points[before]) * (along - before);
}

/** How many of a track's levels pay: `v` past `from`, never past `to` (a whole number; 0 for anything not a number). */
const stepsOf = (v, { from, to }) =>
  Number.isFinite(v) ? Math.max(0, Math.min(to, Math.trunc(/** @type {number} */ (v))) - from) : 0;

/**
 * The hero's threat at a Daggerfall level and a Renown (null offline, or not yet known): the factors a foe's blows and
 * its health are stood at, each 1 at or under level 10 and Renown 15, and the percent of its misses cut, 0 there. Pure.
 * @param {number} level
 * @param {number|null} [renown]
 * @param {boolean} [harderOpen] whether the switch `harderEnemies` is on
 * @returns {HeroThreat} `level` and `renown`: the steps paid
 */
export function heroThreat(level, renown = null, harderOpen = harderEnemiesOpen()) {
  const L = stepsOf(level, HERO_THREAT.level),
    R = stepsOf(renown, HERO_THREAT.renown);
  const levelHealth = harderOpen ? HARDER_THREAT.health : HERO_THREAT.level.health;
  return {
    damage: HERO_THREAT.level.damage ** L * HERO_THREAT.renown.damage ** R,
    health: levelHealth ** L * HERO_THREAT.renown.health ** R,
    missCut: HERO_THREAT.level.missCut * L + HERO_THREAT.renown.missCut * R,
    level: L,
    renown: R,
    harder: (levelHealth / HERO_THREAT.level.health) ** L,
    marked: harderOpen ? markedHealthAt(L) : 1,
  };
}

/**
 * The spawn door's reader: the threat a foe built now stands at against `player` - its level as the world is built
 * around it (a mentor's, the group's), its Renown unless mentoring - or null where none stands (the ladder off, or
 * nothing to pay). `puppet`: another client's foe - its blows alone; its health is its owner's word.
 * @param {any} player
 * @param {{ puppet?: boolean }} [o]
 * @returns {HeroThreat | null}
 */
export function heroThreatOf(player, { puppet = false } = {}) {
  if (!player || !lootRarityOn()) return null;
  const t = heroThreat(effectiveLevel(player), player._mentor ? null : sigilRenown());
  if (!(t.damage > 1 || t.health > 1)) return null;
  return puppet ? { ...t, health: 1, harder: 1, marked: 1 } : t;
}

/**
 * How many times harder foes strike `player` for its level and Renown: the threat's damage factor, for what has to keep
 * pace with their blows (spell/shieldRule.js). It is 1 for anyone whose powers are not its own, and with the ladder off.
 * A game server's record is always online, where the ladder is on.
 * @param {any} player @param {number} level the level it fights at
 * @returns {number}
 */
export function foeDamageGrowth(player, level) {
  if (!ownPowers(player) || !(servedRecord(player) || lootRarityOn())) return 1;
  return heroThreat(level, player._mentor ? null : powersRenown(player)).damage;
}
