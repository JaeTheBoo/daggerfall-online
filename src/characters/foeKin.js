// @ts-check
// A foe's kin: the creatures that may stand beside it in one group, so a group is mixed rather than one creature over
// and over. A kin shares the foe's team (ENEMY_BASICS `team`, DFU's MobileTeams: the Daedra, the Undead, the Orcs), an
// encounter table can roll it (a mod's and the biomes' tables count, so no unique and no quest-only foe), it stands on
// dry floor, and its level is at most the foe's own or the player's plus KIN_LEVEL_SLACK. Not a DFU member: DFU's
// CreateFoeSpawner stands its whole count as one kind.
import { ENEMY_BASICS } from './enemy/enemyBasics.js';
import { encounterTableChoices, encounterTableIndices } from './encounterTableDoor.js';
import { WATER_SPECIES } from './dungeonEnemies.js';

/** The swimmers, read as any mobile id. */
const SWIMMERS = /** @type {ReadonlySet<number>} */ (WATER_SPECIES);

/** A kin may stand this many levels above the player, or as high as the foe it stands beside. */
export const KIN_LEVEL_SLACK = 3;

/**
 * Every mobile id some encounter table can roll, as the door reads the tables now.
 * @returns {Set<number>}
 */
export function rollableFoes() {
  const out = new Set();
  for (const index of encounterTableIndices())
    for (const table of encounterTableChoices(index)) for (const id of table) out.add(id);
  return out;
}

/** A creature's own level. A class has none of its own (it stands at the player's), so it counts as 0. */
const levelOf = (/** @type {number} */ id) => ENEMY_BASICS[id]?.level ?? 0;

/**
 * The kinds that may stand beside `type` for a player of `level`: `type` first, then its kin in id order. A creature
 * the game has no row for, or no team, has only itself.
 * @param {number} type
 * @param {number} [level]
 * @returns {number[]}
 */
export function foeKin(type, level = 1) {
  const team = ENEMY_BASICS[type]?.team;
  if (!team) return [type];
  const top = Math.max(levelOf(type), (level | 0) + KIN_LEVEL_SLACK);
  const isKin = (/** @type {number} */ id) => {
    const row = ENEMY_BASICS[id];
    return id !== type && row?.team === team && !!row.maleTexture && !SWIMMERS.has(id) && levelOf(id) <= top;
  };
  return [type, ...[...rollableFoes()].filter(isKin).sort((a, b) => a - b)];
}

/**
 * One kind of `type`'s kin for a player of `level`, `type` itself among them, all evenly likely.
 * @param {number} type
 * @param {number} [level]
 * @param {() => number} [rolls]
 */
export function pickFoeKin(type, level = 1, rolls = Math.random) {
  const kin = foeKin(type, level);
  return kin[Math.min(kin.length - 1, Math.floor(rolls() * kin.length))];
}
