// @ts-check
// The companions a dungeon's enemies bring as its packs grow (systems/packGrowth.js): from level 10 on, more and more of
// them have one of their own family beside them, and every one from level 30. The companions stand after the layout's
// own foes, in an order the dungeon's seed sets and no level moves, so the foe at one place in the list is the same
// companion on every machine and the count alone says which of them stand. The layout's marks are picked before they
// come and none is theirs, but a large pack with no elite or champion gets a champion out of its own. Pure: the page's
// build and the game server's both call it. Not a DFU member: DFU stands one foe at each marker.
import { ENEMY_BASICS, isClassEnemyId } from './enemy/enemyBasics.js';
import { besideMarker } from './dungeonEnemies.js';
import { standsBy } from './foeGroups.js';
import { kinPickerOf } from './foeKin.js';
import { CHAMPION_MIN_LEVEL, CHAMPION_TRAITS } from '../systems/champions.js';
import { setsItsOwn } from '../systems/dungeon/farDungeon.js';
import { raisesFoesAt } from '../systems/dungeon/dungeonFoeStand.js';
import { PACK_LEADER_SIZE, PAIR_PAY, packSize } from '../systems/packGrowth.js';
import { hashStream, seededRolls } from '../systems/seededRolls.js';

/**
 * A layout's foe record as this rule reads it. `pack` is the place in the list of the enemy a pair stands at, on both of
 * them, `companion` marks the one that came with it, and `packPay` is what each pays of its own rewards.
 * @typedef {import('./foeGroups.js').FoeRecord & { champion?: number | null, eliteFoe?: boolean, eliteSeed?: number,
 *   pack?: number, companion?: boolean, packPay?: number }} PackRecord
 */

/**
 * Whether the packs of the dungeon at `location` grow. Those of an Elite Dungeon, which stands three foes at every
 * marker already, do not, and neither do those of a place that sets its own difficulty.
 * @param {any} location a location as the world builds it
 */
export const packsGrowAt = (location) => raisesFoesAt(location) && location.elite !== true && !setsItsOwn(location);

/** Whether an enemy can bring a companion: one the game can draw, that was not placed to be left alone.
 *  @param {PackRecord} record */
const bringsOne = (record) => record.reaction !== 'passive' && !!ENEMY_BASICS[record.mobileType]?.maleTexture;

/**
 * Every companion the enemies of `records` could bring, in the order they come as the packs grow.
 * @template {PackRecord} T @param {T[]} records the layout's own foes, as they stand
 * @param {{ seed: number | string, level: number, allows?: ((id: number) => boolean) | null,
 *   ground?: Parameters<typeof besideMarker>[2] }} dungeon `seed` its foes' seed, `level` the one its foes were rolled
 *   at, `allows` what the place lets stand, `ground` the rays a companion is placed by (dungeonEnemies.js eliteCopyRays)
 * @returns {T[]}
 */
export function layoutCompanions(records, { seed, level, allows = null, ground = {} }) {
  const leads = records
    .map((record, index) => ({ record, index, rank: hashStream(`pack-order:${seed}:${index}`)() }))
    .filter(({ record }) => bringsOne(record))
    .sort((one, other) => one.rank - other.rank || one.index - other.index);
  return leads.map(({ record, index }) => {
    const rolls = seededRolls(`pack:${seed}:${index}`);
    const mobileType = kinPickerOf(record.mobileType, level, { rolls, allows, underground: true, inWater: true })();
    const companion = {
      ...record,
      ...besideMarker(record, rolls() * 2 * Math.PI, ground),
      mobileType,
      // a new kind's gender is its own, never the marker's
      gender: mobileType === record.mobileType ? record.gender : 'unspecified',
      fixed: false,
      kinGroup: record.kinGroup ?? `pack:${seed}:${index}`,
      pack: index,
      companion: true,
      packPay: PAIR_PAY,
    };
    // the lead's marks are its own
    for (const mark of /** @type {const} */ (['champion', 'eliteFoe', 'eliteSeed'])) delete companion[mark];
    return companion;
  });
}

/** How many of `possible` companions stand at `level`: half of them at 20 and all from 30.
 *  @param {number} possible @param {number} level */
export const companionCount = (possible, level) => Math.round(possible * (packSize(level) - 1));

/**
 * Marks an enemy as one of a pair with its companion, or as alone again for none: what it pays, and the truce the two
 * keep, since a family can span teams that fight.
 * @param {PackRecord} lead @param {PackRecord | null} companion
 */
export function pairWith(lead, companion) {
  if (companion) {
    Object.assign(lead, { pack: companion.pack, packPay: companion.packPay, kinGroup: companion.kinGroup });
    return;
  }
  delete lead.packPay;
}

/** Whether a record's kind can be a champion: it stands at least at a champion's first level. A class foe stands at its
 *  player's, and no pack grows under level 10. @param {PackRecord} record */
const canLead = ({ mobileType, companion }) =>
  !companion && (isClassEnemyId(mobileType) || (ENEMY_BASICS[mobileType]?.level ?? 0) >= CHAMPION_MIN_LEVEL);

/**
 * The champions that lead the packs among `records`: of each PACK_LEADER_SIZE or more enemies that stand together, with
 * a companion among them and none that `isMarked`, one of the layout's own.
 * @template {PackRecord} T @param {T[]} records the foes that stand, the companions last
 * @param {{ seed: number | string, isMarked: (record: T) => boolean }} dungeon
 * @returns {{ record: T, champion: number }[]} `champion` its trait's place in CHAMPION_TRAITS
 */
export function packLeaders(records, { seed, isMarked }) {
  /** @type {{ record: T, champion: number }[]} */
  const leaders = [];
  /** @type {Set<T>} */
  const counted = new Set();
  records.forEach((first, index) => {
    if (counted.has(first) || first.reaction === 'passive') return;
    const pack = records.filter(
      (other) => !counted.has(other) && other.reaction !== 'passive' && standsBy(first, other),
    );
    for (const member of pack) counted.add(member);
    if (pack.length < PACK_LEADER_SIZE || !pack.some((member) => member.companion) || pack.some(isMarked)) return;
    const able = pack.filter(canLead);
    if (!able.length) return;
    const rolls = seededRolls(`pack-leader:${seed}:${index}`);
    const record = able[Math.floor(rolls() * able.length)];
    leaders.push({ record, champion: Math.floor(rolls() * CHAMPION_TRAITS.length) });
  });
  return leaders;
}
