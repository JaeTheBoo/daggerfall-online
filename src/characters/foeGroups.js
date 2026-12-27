// @ts-check
// A dungeon layout's groups, mixed. The layout rolls one kind a marker, and an Elite dungeon stands copies of that foe
// beside it, so a room could hold one creature many times over. Here the foes of one kind that stand together are one
// group: the first keeps its kind and each other becomes one of its kin (foeKin.js). The page's build and the game
// server's both call this over the same records, so each foe is the same creature on every machine. Pure. A departure
// from DFU, whose markers of one slot all stand the slot's one kind.
import { kinPickerOf } from './foeKin.js';
import { seededRolls } from '../systems/seededRolls.js';

/** Foes of one kind this near one another on the floor are one group, metres: a room's width, not a corridor's length. */
export const GROUP_REACH_M = 10;
/** And no further apart in height than this, metres: a storey up is another room. */
export const GROUP_RISE_M = 4;

/**
 * A layout's foe record, as much of it as a group reads (dungeonEnemies.js collectDungeonEnemies).
 * @typedef {{ x: number, y: number, z: number, mobileType: number, fixed?: boolean, reaction?: string,
 *   eliteCopy?: boolean, gender?: string, kinGroup?: string }} FoeRecord
 */

/** Whether two foes stand near enough to be of one group. @param {FoeRecord} one @param {FoeRecord} other */
export const standsBy = (one, other) =>
  Math.hypot(one.x - other.x, one.z - other.z) <= GROUP_REACH_M && Math.abs(one.y - other.y) <= GROUP_RISE_M;

/** Whether a record may change its kind: a rolled foe or an Elite's copy, never the one a block's maker placed.
 *  @param {FoeRecord} record */
export const mayChange = (record) => !record.fixed || !!record.eliteCopy;

/**
 * The indices of `records` by group, each led by its first. A passive foe is in none: it was placed to be left alone.
 * @param {FoeRecord[]} records
 * @returns {number[][]}
 */
export function foeGroupsOf(records) {
  /** @type {Map<number, number[][]>} */
  const groupsByKind = new Map();
  records.forEach((record, index) => {
    if (record.reaction === 'passive') return;
    const groups = groupsByKind.get(record.mobileType) ?? [];
    groupsByKind.set(record.mobileType, groups);
    const near = groups.find((group) => group.some((member) => standsBy(records[member], record)));
    if (near) near.push(index);
    else groups.push([index]);
  });
  return [...groupsByKind.values()].flat();
}

/**
 * `records` with every group of one kind mixed over its kin, in a new list of the same order: `seed` the dungeon's
 * LocationId, `level` the one its foes were rolled at, `allows` what the place lets stand. Each foe of a mixed group
 * carries `kinGroup`, the name its truce is kept by (enemyTargets.js campId): a family can span teams that fight.
 * @template {FoeRecord} T @param {T[]} records
 * @param {{ seed: number | string, level: number, allows?: ((id: number) => boolean) | null }} options @returns {T[]}
 */
export function mixFoeGroups(records, { seed, level, allows = null }) {
  const out = [...records];
  for (const group of foeGroupsOf(records)) {
    if (!group.some((index, place) => place > 0 && mayChange(records[index]))) continue;
    const lead = group[0];
    const kinGroup = `kin:${seed}:${lead}`;
    // the layout stands a swimmer only at a marker under water
    const nextKind = kinPickerOf(records[lead].mobileType, level, { rolls: seededRolls(kinGroup), allows, underground: true, inWater: true });
    out[lead] = { ...records[lead], kinGroup };
    for (const index of group.slice(1)) {
      const record = records[index];
      const mobileType = mayChange(record) ? nextKind() : record.mobileType;
      // a new kind's gender is its own, never the marker's
      const gender = mobileType === record.mobileType ? record.gender : 'unspecified';
      out[index] = { ...record, mobileType, gender, kinGroup };
    }
  }
  return out;
}
