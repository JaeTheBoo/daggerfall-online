// @ts-check
// The facts of a place the music tags read and DFU's music context does not hold: the region and its province, the
// climate, the family of a dungeon's foes and whether the player is fighting.

import {
  BAY_REGION_COUNT,
  CLIMATES,
  PROVINCE_REGION_NAMES,
  REGION_NAMES,
  REGION_RACES,
} from '../../formats/mapsTables.js';
import { ENEMY_BASICS, enemyCareerIndex, isClassEnemyId } from '../../characters/enemy/enemyBasics.js';
import { ENEMY_GROUPS, enemyEntityGroup } from '../../combat/enemyGroups.js';
import { encounterTable } from '../../characters/encounterTableDoor.js';
import { dungeonPlace } from '../../characters/dungeonEnemies.js';
import { CLIMATE_TAGS } from './musicTags.js';

/** A Bay region's province by its people (REGION_RACES): the Bretons' is High Rock, the Redguards' Hammerfell. */
const BAY_PROVINCE_BY_RACE = Object.freeze([PROVINCE_REGION_NAMES[0], PROVINCE_REGION_NAMES[1]]);

/** Each region's tag values: a Bay region's own name and its province's, a province's region its name alone. */
const REGION_TAGS = Object.freeze(
  REGION_NAMES.map((name, region) =>
    Object.freeze(region < BAY_REGION_COUNT ? [name, BAY_PROVINCE_BY_RACE[REGION_RACES[region]] ?? name] : [name]),
  ),
);

/**
 * The region level's values at a region: its name and, on the Bay, its province's name too.
 * @param {number | null | undefined} region  a region index, 0..70
 * @returns {readonly string[] | null}
 */
export const regionTagsOf = (region) => (Number.isInteger(region) ? (REGION_TAGS[Number(region)] ?? null) : null);

/** Each climate value of the world map, by its tag. @type {Map<number, string>} */
const CLIMATE_TAG_OF = new Map(Object.values(CLIMATES).map((value, index) => [value, CLIMATE_TAGS[index]]));

/**
 * The climate level's value for a climate of the world map.
 * @param {number | null | undefined} climate  a MapsFile climate value, 223..232
 * @returns {string | null}
 */
export const climateTagOf = (climate) => CLIMATE_TAG_OF.get(climate ?? -1) ?? null;

/**
 * The family a kind of foe belongs to. DFU's enemy groups answer undead, daedra and beasts; orcs and people are
 * named by their row. The atronachs, which DFU's groups leave out, are lesser Daedra. Every other creature is a monster.
 * @param {number} mobileType  a foe's id, a mod's included
 * @returns {string | null}  one of ENEMY_TAGS, or null for an id no row describes
 */
export function foeFamilyOf(mobileType) {
  const row = ENEMY_BASICS[String(mobileType)];
  if (!row) return null;
  if (row.team === 'Orcs') return 'orcs';
  if (isClassEnemyId(mobileType) || row.affinity === 'Human') return 'humans';
  const group = enemyEntityGroup(enemyCareerIndex(mobileType));
  if (group === ENEMY_GROUPS.Undead) return 'undead';
  if (group === ENEMY_GROUPS.Daedra || row.affinity === 'Golem') return 'daedra';
  if (group === ENEMY_GROUPS.Animals) return 'beasts';
  return 'monsters';
}

/** The order a tie between families is settled in: rats and bats fill most tables, so the rarer family names the place. */
const FAMILY_TIE_ORDER = Object.freeze(['daedra', 'undead', 'orcs', 'monsters', 'humans', 'beasts']);

/**
 * The family most of a table's foes belong to; a tie goes to the family FAMILY_TIE_ORDER names first.
 * @param {readonly number[] | null | undefined} table  foe ids, as an encounter table lists them
 * @returns {string | null}
 */
export function mainFoeFamily(table) {
  const counts = new Map();
  for (const mobileType of table ?? []) {
    const family = foeFamilyOf(mobileType);
    if (family) counts.set(family, (counts.get(family) ?? 0) + 1);
  }
  let main = null;
  for (const family of FAMILY_TIE_ORDER) if ((counts.get(family) ?? 0) > (counts.get(main) ?? 0)) main = family;
  return main;
}

/**
 * The family of a dungeon's main foes, read off the table its random foes are drawn from (a mod's where one is on).
 * @param {any} dungeonLocation  the dungeon's DFLocation
 * @returns {string | null}
 */
export function dungeonFoeFamily(dungeonLocation) {
  const dungeonType = dungeonLocation?.mapTableData?.dungeonType;
  if (!Number.isInteger(dungeonType)) return null;
  const dungeon = dungeonLocation.dungeon?.recordElement ? dungeonPlace(dungeonLocation).dungeon : null;
  return mainFoeFamily(encounterTable(dungeonType, { dungeon, local: true }));
}

/** How long the music stays in combat after the last foe gave up on the player, so a fight does not flip it. */
export const COMBAT_HOLD_MS = 6000;

/**
 * The combat level's value from frame to frame: combat while a fight is on and for COMBAT_HOLD_MS after it.
 * @param {{ holdMs?: number }} [options]
 * @returns {{ update: (fighting: boolean, nowMs: number) => 'combat' | 'exploration' }}
 */
export function createFightHold({ holdMs = COMBAT_HOLD_MS } = {}) {
  let lastFightMs = -Infinity;
  return {
    update(fighting, nowMs) {
      if (fighting) lastFightMs = nowMs;
      return nowMs - lastFightMs < holdMs ? 'combat' : 'exploration';
    },
  };
}
