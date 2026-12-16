// @ts-check
// A dungeon past the Bay that rerolls stands for one day on one roll: the account service draws it the first time
// anyone asks that day, and every page and the game server lay the same dungeon from it with their own game files.
// A roll holds only numbers and size names, so a service that has no game files can draw it, keep it and check it.
import { LOCATION_TYPES, DUNGEON_TYPES } from '../../formats/mapsFile.js';
import { ONLINE_DUNGEON_SIZES } from '../dungeonSizeDraw.js';
import { pickWeighted } from '../../systems/livingWorld/seed.js';
import { isSpawnWorldId, lairCellOfId } from '../../net/madeDungeonIds.js';

/** @typedef {{ kind: number, dungeonType: number, size: string, richness: string, layoutSeed: number, nameSeed: number }} LairDayRoll */
/** @typedef {{ elite: boolean, size: string, richness: string, layoutSeed: number }} SpawnDayRoll */
/** @typedef {{ kinds: Record<string, number>, dungeonTypes: Record<string, Record<string, number>>, sizes: Record<string, number>, richness: Record<string, number>, eliteShare: number }} DayOdds */

/** One day of the rolls' clock: a roll stands from one UTC midnight to the next. */
export const DUNGEON_DAY_MS = 24 * 60 * 60 * 1000;

/**
 * The day a time falls in, counted in whole UTC days from 1 January 1970: the epoch a roll is kept under.
 * @param {number} timeMs milliseconds since 1 January 1970 UTC
 * @returns {number}
 */
export const dungeonDayOf = (timeMs) => Math.floor(timeMs / DUNGEON_DAY_MS);

/**
 * The roll a location past the Bay was laid from, with its day (`{ day, roll }`, a null roll its map id's own layout), or
 * null for one no roll was in force for. A lair keeps it in its countryside record, a spawned dungeon on itself.
 * @param {any} location a location as the world builds it
 * @returns {?{ day: number, roll: any }}
 */
export const dayRollOf = (location) => location?.country?.dayRoll ?? location?.dayRoll ?? null;

/**
 * The day a location's dungeon was laid from a roll for, or null for one laid on its map id: no roll, a held null roll,
 * or a dungeon that never rerolls. Its room, its held map and its fallen's remains are that day's.
 * @param {any} location a location as the world builds it
 * @returns {?number}
 */
export const rolledDayOf = (location) => {
  const held = dayRollOf(location);
  return held?.roll && Number.isSafeInteger(held.day) && held.day > 0 ? held.day : null;
};

/**
 * Whether a location was laid from the roll `entry` holds: the same roll, or both its map id's own layout. A location
 * laid from another is laid again.
 * @param {any} location @param {?{ roll: any }} entry the roll in force (net/dungeonDayBook.js inForce), or null
 */
export const isLaidOn = (location, entry) => (dayRollOf(location)?.roll ?? null) === (entry?.roll ?? null);

/** The most dungeons one ask for a day's rolls names: with the day beside them, under the hundred values D1 binds. */
export const DAY_ROLLS_ASK_MAX = 64;

/** The size only a roll has, rare: more interior blocks than any dungeon of the Bay's outside the main quest. A full
 *  dungeon is Large to a player (dungeonLabel.js), so this one is Huge. */
export const HUGE_DAY_SIZE = 'huge';

/** The sizes a roll may name: the online world's own, small, medium and full, and the rare huge. */
export const DAY_ROLL_SIZES = Object.freeze([...ONLINE_DUNGEON_SIZES.map(([size]) => String(size)), HUGE_DAY_SIZE]);

/** How much loot a roll's dungeon holds for its day, least first (dungeonRichness.js says how much each is). */
export const DAY_RICHNESS = Object.freeze(['poor', 'normal', 'rich']);

/** A seed is any unsigned 32-bit number, as DFRandom's srand and the port's hash take one. */
const SEED_SPAN = 2 ** 32;

/**
 * A { dungeonType: count } table from counts listed in DUNGEON_TYPES order, Crypt (0) first.
 * @param {number[]} counts
 */
const byDungeonType = (counts) =>
  Object.freeze(Object.fromEntries(counts.map((count, dungeonType) => [dungeonType, count])));

/**
 * The Bay's own mix of the dungeons lairs are laid from: for each lair kind, how many of the Bay's dungeons of that kind
 * are of each dungeon type, counted over MAPS.BSA as lairTemplates reads it (the main story left out). Every pair here
 * has a template a page can lay a lair from. A graveyard is only ever a cemetery.
 */
export const BAY_LAIR_MIX = Object.freeze({
  [LOCATION_TYPES.DungeonLabyrinth]: byDungeonType([
    110, 75, 71, 74, 104, 163, 154, 98, 102, 80, 57, 104, 65, 68, 21, 50, 41, 52,
  ]),
  [LOCATION_TYPES.DungeonKeep]: byDungeonType([63, 62, 37, 38, 59, 85, 64, 54, 53, 54, 25, 72, 35, 47, 9, 39, 20, 27]),
  [LOCATION_TYPES.DungeonRuin]: byDungeonType([
    98, 68, 47, 49, 73, 139, 148, 40, 66, 54, 21, 89, 44, 48, 19, 38, 35, 36,
  ]),
  [LOCATION_TYPES.Graveyard]: Object.freeze({ [DUNGEON_TYPES.Cemetery]: 774 }),
});

/**
 * The share of spawned dungeons that are Elite: the spawn bands' own split, ten Elite in every forty that stand
 * (spawnedDungeons.js ELITE_CHANCE of ANY_SPAWN_CHANCE).
 */
export const DEFAULT_ELITE_SHARE = 0.25;

/** How many times as heavy each online size is beside the huge one's weight of 1: one dungeon in 25 is huge. */
const ONLINE_SIZE_WEIGHT = 6;

/**
 * The odds a day is drawn by until staff set their own: the lair kinds and their dungeon types in the Bay's own mix,
 * the online world's sizes with a rare huge one, as many poor dungeons as rich, and the spawn bands' Elite share.
 * @type {Readonly<DayOdds>}
 */
export const DEFAULT_DAY_ODDS = Object.freeze({
  kinds: Object.freeze(
    Object.fromEntries(
      Object.entries(BAY_LAIR_MIX).map(([kind, mix]) => [
        kind,
        Object.values(mix).reduce((sum, count) => sum + count, 0),
      ]),
    ),
  ),
  dungeonTypes: BAY_LAIR_MIX,
  sizes: Object.freeze({
    ...Object.fromEntries(ONLINE_DUNGEON_SIZES.map(([size, weight]) => [size, Number(weight) * ONLINE_SIZE_WEIGHT])),
    [HUGE_DAY_SIZE]: 1,
  }),
  richness: Object.freeze({ poor: 1, normal: 2, rich: 1 }),
  eliteShare: DEFAULT_ELITE_SHARE,
});

/** The largest weight odds may give, so every sum of them stays a whole number a double holds exactly. */
const ODDS_WEIGHT_MAX = 1_000_000;

/**
 * A weights table checked: every key one `allowed` names, every weight a whole number from 0 to ODDS_WEIGHT_MAX, and
 * one at least above 0. Answers a fresh copy, or null.
 * @param {unknown} table @param {readonly string[]} allowed
 * @returns {?Record<string, number>}
 */
function weightsOf(table, allowed) {
  if (!table || typeof table !== 'object' || Array.isArray(table)) return null;
  const entries = Object.entries(table);
  const isWeight = (/** @type {unknown} */ weight) =>
    Number.isInteger(weight) && Number(weight) >= 0 && Number(weight) <= ODDS_WEIGHT_MAX;
  if (!entries.length || !entries.every(([key, weight]) => allowed.includes(key) && isWeight(weight))) return null;
  return entries.some(([, weight]) => weight > 0) ? Object.fromEntries(entries) : null;
}

/**
 * Odds staff wrote, checked before a day is drawn by them: weights for lair kinds the Bay's mix holds, for each drawn
 * kind its dungeon types that have a template, for the sizes and the richness, and an Elite share from 0 to 1. A kind
 * weighted 0 may leave its types out. Answers a fresh copy, or null for odds a roll could not be drawn by.
 * @param {unknown} value
 * @returns {?DayOdds}
 */
export function dayOddsOf(value) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const odds = /** @type {any} */ (value);
  const kinds = weightsOf(odds.kinds, Object.keys(BAY_LAIR_MIX));
  const sizes = weightsOf(odds.sizes, DAY_ROLL_SIZES);
  const richness = weightsOf(odds.richness, DAY_RICHNESS);
  const isShare = typeof odds.eliteShare === 'number' && odds.eliteShare >= 0 && odds.eliteShare <= 1;
  const typesTable = odds.dungeonTypes;
  if (!kinds || !sizes || !richness || !isShare) return null;
  if (!typesTable || typeof typesTable !== 'object' || Array.isArray(typesTable)) return null;
  /** @type {Record<string, Record<string, number>>} */
  const dungeonTypes = {};
  for (const [kind, types] of Object.entries(typesTable)) {
    const mixOfKind = /** @type {Record<string, number> | undefined} */ (BAY_LAIR_MIX[/** @type {any} */ (kind)]);
    const checked = mixOfKind ? weightsOf(types, Object.keys(mixOfKind)) : null;
    if (!checked) return null;
    dungeonTypes[kind] = checked;
  }
  if (Object.entries(kinds).some(([kind, weight]) => weight > 0 && !dungeonTypes[kind])) return null;
  return { kinds, dungeonTypes, sizes, richness, eliteShare: odds.eliteShare };
}

/**
 * A fresh seed drawn on `random`.
 * @param {() => number} random a draw in [0, 1)
 */
const seedOf = (random) => Math.floor(random() * SEED_SPAN) >>> 0;

/**
 * A lair's roll for one day: its kind, then its dungeon type among that kind's, then its size and its richness, each by
 * `odds`, and the seeds of its plan and its name. Null when the odds leave nothing to draw.
 * @param {DayOdds} odds
 * @param {() => number} random a draw in [0, 1): the service's own, never a shared stream
 * @returns {?LairDayRoll}
 */
export function rollLairDay(odds, random) {
  const kind = pickWeighted(random, odds.kinds);
  if (kind === null) return null;
  const dungeonType = pickWeighted(random, odds.dungeonTypes[kind] ?? {});
  const size = pickWeighted(random, odds.sizes);
  const richness = pickWeighted(random, odds.richness);
  if (dungeonType === null || size === null || richness === null) return null;
  return {
    kind: Number(kind),
    dungeonType: Number(dungeonType),
    size,
    richness,
    layoutSeed: seedOf(random),
    nameSeed: seedOf(random),
  };
}

/**
 * A spawned dungeon's roll for one day: Elite by the odds' share, its size and its richness by the odds, and the seed
 * its template and its plan are drawn on. Null when the odds name no size or no richness.
 * @param {DayOdds} odds
 * @param {() => number} random a draw in [0, 1)
 * @returns {?SpawnDayRoll}
 */
export function rollSpawnDay(odds, random) {
  const elite = random() < odds.eliteShare;
  const size = pickWeighted(random, odds.sizes);
  const richness = pickWeighted(random, odds.richness);
  if (size === null || richness === null) return null;
  return { elite, size, richness, layoutSeed: seedOf(random) };
}

/** @param {unknown} value */
const isSeed = (value) => Number.isInteger(value) && Number(value) >= 0 && Number(value) < SEED_SPAN;

/**
 * Whether `value` is a lair's roll a page can lay: a kind and dungeon type the Bay's mix holds, a size and a richness
 * rolls have, and two seeds. A roll read off the wire or a table is checked before anything is laid from it.
 * @param {any} value
 * @returns {value is LairDayRoll}
 */
export function isLairDayRoll(value) {
  if (!value || typeof value !== 'object' || !Number.isInteger(value.kind) || !Number.isInteger(value.dungeonType))
    return false;
  const mixOfKind = /** @type {Record<string, number> | undefined} */ (BAY_LAIR_MIX[value.kind]);
  return (
    (mixOfKind?.[value.dungeonType] ?? 0) > 0 &&
    DAY_ROLL_SIZES.includes(value.size) &&
    DAY_RICHNESS.includes(value.richness) &&
    isSeed(value.layoutSeed) &&
    isSeed(value.nameSeed)
  );
}

/**
 * Whether `value` is a spawned dungeon's roll a page can lay: an Elite flag, a size and a richness rolls have, a seed.
 * @param {any} value
 * @returns {value is SpawnDayRoll}
 */
export function isSpawnDayRoll(value) {
  return (
    !!value &&
    typeof value === 'object' &&
    typeof value.elite === 'boolean' &&
    DAY_ROLL_SIZES.includes(value.size) &&
    DAY_RICHNESS.includes(value.richness) &&
    isSeed(value.layoutSeed)
  );
}

/**
 * Whether `roll` is one the dungeon with map id `id` can be laid from: a lair's roll for a lair, a spawn's for a spawn.
 * @param {number} id @param {unknown} roll
 */
export const isDayRollFor = (id, roll) =>
  lairCellOfId(id) !== null ? isLairDayRoll(roll) : isSpawnWorldId(id) && isSpawnDayRoll(roll);

/**
 * A fresh roll for the dungeon with map id `id`, a lair's or a spawn's as its id says, or null.
 * @param {number} id @param {DayOdds} odds @param {() => number} random a draw in [0, 1)
 * @returns {?LairDayRoll | SpawnDayRoll}
 */
export function rollDayFor(id, odds, random) {
  if (lairCellOfId(id) !== null) return rollLairDay(odds, random);
  return isSpawnWorldId(id) ? rollSpawnDay(odds, random) : null;
}
