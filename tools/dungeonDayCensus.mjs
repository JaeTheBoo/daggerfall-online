#!/usr/bin/env node
// @ts-check
// Lairs laid from day rolls (src/world/dungeon/dungeonDayRoll.js) on every kind, dungeon type and size, and lairs and
// spawned dungeons on the default odds, each plan held to what a walkable dungeon needs. A block's openings are read off
// its own collider: a floor with headroom just inside an edge. Two blocks meet where both open at the same place and
// height. Within a block, the way between its openings is the block's own. Also counted: the dungeons a quest can use.
//
//   node tools/dungeonDayCensus.mjs <arena2> [--rolls N]    prints the counts and each problem; exit 1 if any

import { isMain } from './lib/isMain.mjs';
import { loadData } from './climbDungeonProbe.mjs';
import { hostModelReader, hostFireCollider } from './dungeonFireProbe.mjs';
import { layoutRdbBlock, RDB_SIDE } from '../src/world/rdbLayout.js';
import { isDungeonExitDoor } from '../src/world/dungeon/dungeonLayout.js';
import { isBorderBlock } from '../src/world/dungeon/dungeonFires.js';
import { isMainStoryDungeon } from '../src/world/dungeon/dungeonTextures.js';
import { getDFBlockReplacementData } from '../src/formats/worldData/worldDataReplacement.js';
import { lairTemplates, lairPools, lairOfDayRoll, interiorBlocksOfRoll } from '../src/world/tamrielDungeons.js';
import {
  BAY_LAIR_MIX,
  DEFAULT_DAY_ODDS,
  DAY_RICHNESS,
  DAY_ROLL_SIZES,
  rollLairDay,
  rollSpawnDay,
} from '../src/world/dungeon/dungeonDayRoll.js';
import { spawnCloneOn, spawnTemplateOfRoll } from '../src/world/dungeon/spawnOfDay.js';
import { WORLD_SALT } from '../src/world/spawnedDungeons.js';
import { SPAWN_MARKER_RECORD, ITEM_MARKER_RECORD } from '../src/systems/quest/place.js';
import { seededRng } from '../src/systems/wind/wind.js';
import { hubRowsOf } from '../game-server/src/pastTheBayLairs.js';
import { spawnIndexOf } from '../game-server/src/madeDungeons.js';

/** How far inside a block's edge its floor is looked for: a corridor that runs to the edge has floor there. */
const EDGE_INSET_M = 0.3;
/** The step along an edge between two looks. Every opening the blocks have is wider than two steps. */
const EDGE_STEP_M = 0.5;
/** The room a walker needs over a floor. */
const HEADROOM_M = 1.6;
/** How far over a floor the headroom look starts, so it does not meet the floor itself. */
const FLOOR_CLEAR_M = 0.1;
/** Where the look for floors starts and where it stops: every block's floors stand between. */
const LOOK_TOP_Y = 80;
const LOOK_BOTTOM_Y = -200;
/** The most floors one look reads, one under another. */
const FLOORS_MAX = 16;
/** How far below a floor the next look down starts. */
const UNDER_FLOOR_M = 0.05;
/** A floor faces up at least this much (its normal's y); anything steeper is a wall. */
const FLOOR_NORMAL_MIN = 0.7;
/** Rolls laid for each kind, dungeon type and size. */
const ROLLS_EACH = 4;
/** Lair rolls, and as many spawn rolls, laid on the default odds, unless asked for more or fewer. */
const DEFAULT_ROLLS = 2000;
/** A pixel past the Bay the spawns are laid on and the day they are laid for: neither is any part of a plan. */
const SPAWN_PIXEL = Object.freeze({ px: 2500, py: -900 });
const SPAWN_DAY = 1;
/** The editor flats an enemy stands at: a rolled one's and a fixed one's. */
const MONSTER_MARKER_RECORDS = Object.freeze([15, 16]);
const CORNERS_OF_TRIANGLE = 3;
/** The census's own seed, so two runs lay the same lairs. */
const CENSUS_SEED = 0xd4e5;

/** Where each side's looks stand, `along` metres down the side. */
const SIDE_LOOKS = Object.freeze({
  lowX: (/** @type {number} */ along) => [EDGE_INSET_M, along],
  highX: (/** @type {number} */ along) => [RDB_SIDE - EDGE_INSET_M, along],
  lowZ: (/** @type {number} */ along) => [along, EDGE_INSET_M],
  highZ: (/** @type {number} */ along) => [along, RDB_SIDE - EDGE_INSET_M],
});

/** The four neighbours of a block: the step to it, this block's side toward it, and its side back. */
const NEIGHBOURS = Object.freeze([
  [1, 0, 'highX', 'lowX'],
  [-1, 0, 'lowX', 'highX'],
  [0, 1, 'highZ', 'lowZ'],
  [0, -1, 'lowZ', 'highZ'],
]);

/**
 * The floors under (x, z) in a collider, highest first.
 * @param {any} collider @param {number} x @param {number} z
 * @returns {number[]}
 */
function floorsUnder(collider, x, z) {
  const floors = [];
  let lookFromY = LOOK_TOP_Y;
  for (let n = 0; n < FLOORS_MAX && lookFromY > LOOK_BOTTOM_Y; n++) {
    const hit = collider.surfaceHit([x, lookFromY, z], [0, -1, 0], lookFromY - LOOK_BOTTOM_Y);
    if (!Number.isFinite(hit.dist)) break;
    const floorY = lookFromY - hit.dist;
    if (hit.normal && hit.normal[1] > FLOOR_NORMAL_MIN) floors.push(floorY);
    lookFromY = floorY - UNDER_FLOOR_M;
  }
  return floors;
}

/**
 * Whether a walker has room over the floor at (x, floorY, z).
 * @param {any} collider @param {number} x @param {number} floorY @param {number} z
 */
function hasHeadroom(collider, x, floorY, z) {
  const hit = collider.surfaceHit([x, floorY + FLOOR_CLEAR_M, z], [0, 1, 0], HEADROOM_M);
  return !Number.isFinite(hit.dist);
}

/**
 * A block's openings on each side: each place along the side, with its floor's height in whole metres, where a floor
 * with headroom runs to the edge.
 * @param {any} layout layoutRdbBlock's answer @param {(id: number) => any} getModel
 * @returns {Record<string, Set<string>>}
 */
export function blockOpenings(layout, getModel) {
  const collider = hostFireCollider([{ originX: 0, originZ: 0, layout }], getModel);
  /** @type {Record<string, Set<string>>} */
  const openings = {};
  for (const [side, lookAt] of Object.entries(SIDE_LOOKS)) {
    const found = new Set();
    for (let along = 0; along <= RDB_SIDE; along += EDGE_STEP_M) {
      const [x, z] = lookAt(along);
      for (const floorY of floorsUnder(collider, x, z)) {
        if (hasHeadroom(collider, x, floorY, z)) found.add(`${along.toFixed(1)}@${Math.round(floorY)}`);
      }
    }
    openings[side] = found;
  }
  return openings;
}

/**
 * What the census asks of a block, read once a name: its openings, whether it holds the way in (a start marker) and
 * the way out (an exit door) when it starts a dungeon, how many quest markers it holds, and what it weighs. An open
 * pack's block is read from the pack.
 * @param {{ blocks: any }} data loadData's files @param {(id: number) => any} getModel
 * @returns {(blockName: string, isStartingBlock: boolean) => { openings: Record<string, Set<string>>, hasStart: boolean, hasExit: boolean, questMarkers: number, monsters: number, triangles: number }}
 */
export function createBlockFacts(data, getModel) {
  /** @type {Map<string, Record<string, Set<string>>>} */
  const openingsByName = new Map();
  /** @type {Map<string, any>} */
  const factsByKey = new Map();
  return (blockName, isStartingBlock) => {
    const key = `${isStartingBlock ? 'start' : 'laid'}:${blockName}`;
    if (!factsByKey.has(key)) {
      const packBlock = getDFBlockReplacementData(-1, blockName);
      const index = packBlock ? packBlock.index : data.blocks.getBlockIndex(blockName);
      const layout = layoutRdbBlock(packBlock ?? data.blocks.getBlock(index), index, isStartingBlock, getModel);
      if (!openingsByName.has(blockName)) openingsByName.set(blockName, blockOpenings(layout, getModel));
      const markersOf = (/** @type {number[]} */ ...records) => layout.markers.filter((/** @type {any} */ marker) => records.includes(marker.record)).length;
      factsByKey.set(key, {
        openings: openingsByName.get(blockName),
        hasStart: layout.startMarkers.length > 0,
        hasExit: layout.exitDoors.some(isDungeonExitDoor),
        questMarkers: markersOf(SPAWN_MARKER_RECORD, ITEM_MARKER_RECORD),
        monsters: markersOf(...MONSTER_MARKER_RECORDS),
        triangles: layout.placements.reduce((/** @type {number} */ sum, /** @type {any} */ placed) => sum + (getModel(placed.modelIdNum)?.indices.length ?? 0) / CORNERS_OF_TRIANGLE, 0),
      });
    }
    return factsByKey.get(key);
  };
}

/** A block's cell in its plan's grid. @param {{ x: number, z: number }} block */
const cellOf = (block) => `${block.x},${block.z}`;

/**
 * How a plan's interior blocks join: each opening its neighbour does not meet (`unmet`, named `<block>:<side>` with a
 * line saying where), and the interior cells each interior block reaches through openings that meet (`joins`).
 * @param {any[]} plan @param {ReturnType<typeof createBlockFacts>} factsOf
 */
export function readJoins(plan, factsOf) {
  const byCell = new Map(plan.map((block) => [cellOf(block), block]));
  const interior = plan.filter((block) => !isBorderBlock(block.blockName));
  /** @type {Map<string, string[]>} */
  const joins = new Map(interior.map((block) => [cellOf(block), []]));
  /** @type {{ key: string, line: string }[]} */
  const unmet = [];
  for (const block of interior) {
    const own = factsOf(block.blockName, block.isStartingBlock).openings;
    for (const [dx, dz, ownSide, theirSide] of NEIGHBOURS) {
      if (!own[ownSide].size) continue;
      const neighbourCell = `${block.x + Number(dx)},${block.z + Number(dz)}`;
      const neighbour = byCell.get(neighbourCell);
      const theirs = neighbour ? factsOf(neighbour.blockName, neighbour.isStartingBlock).openings[theirSide] : null;
      if (theirs && [...own[ownSide]].some((opening) => theirs.has(opening))) {
        if (joins.has(neighbourCell)) joins.get(cellOf(block))?.push(neighbourCell);
        continue;
      }
      const onto = neighbour ? `${neighbour.blockName}, which does not meet it` : 'nothing';
      unmet.push({ key: `${block.blockName}:${ownSide}`, line: `${block.blockName} at ${cellOf(block)} opens toward ${neighbourCell} onto ${onto}` });
    }
  }
  return { unmet, joins };
}

/**
 * The openings Daggerfall's own dungeons leave unmet, `<block>:<side>` each, read off the templates' own plans: a
 * cemetery block's side door onto a border block that does not meet it is the Bay's own (a third of its graveyards).
 * A lair is held only to what the Bay's dungeons do.
 * @param {Map<number | string, any[]>} templates @param {ReturnType<typeof createBlockFacts>} factsOf
 * @returns {Set<string>}
 */
export function daggerfallsOwnUnmet(templates, factsOf) {
  const own = new Set();
  for (const list of templates.values()) for (const template of list) for (const { key } of readJoins(template.dungeon.blocks, factsOf).unmet) own.add(key);
  return own;
}

/**
 * The problems of one dungeon's plan, none when it can be walked: its size's interior blocks, one starting block laid
 * first with the way in and out, no cell laid twice, every opening of an interior block met by its neighbour (save the
 * ones `daggerfallsOwn` names), and every interior block reached from the start through openings that meet.
 * @param {any[]} plan planOfDayRoll's blocks @param {number} expectedInterior
 * @param {ReturnType<typeof createBlockFacts>} factsOf @param {Set<string>} daggerfallsOwn daggerfallsOwnUnmet's answer
 * @returns {string[]}
 */
export function planProblems(plan, expectedInterior, factsOf, daggerfallsOwn) {
  const problems = [];
  const taken = new Set();
  for (const block of plan) {
    if (taken.has(cellOf(block))) problems.push(`two blocks on ${cellOf(block)}`);
    taken.add(cellOf(block));
  }
  const interior = plan.filter((block) => !isBorderBlock(block.blockName));
  if (interior.length !== expectedInterior) problems.push(`${interior.length} interior blocks, not ${expectedInterior}`);
  const starts = plan.filter((block) => block.isStartingBlock);
  if (starts.length !== 1 || plan[0] !== starts[0]) return [...problems, 'not one starting block, laid first'];
  const startFacts = factsOf(starts[0].blockName, true);
  if (!startFacts.hasStart) problems.push(`the starting block ${starts[0].blockName} has no way in`);
  if (!startFacts.hasExit) problems.push(`the starting block ${starts[0].blockName} has no way out`);
  const { unmet, joins } = readJoins(plan, factsOf);
  for (const { key, line } of unmet) if (!daggerfallsOwn.has(key)) problems.push(line);
  const reached = new Set([cellOf(starts[0])]);
  const queue = [cellOf(starts[0])];
  while (queue.length) {
    for (const next of joins.get(String(queue.shift())) ?? []) {
      if (reached.has(next)) continue;
      reached.add(next);
      queue.push(next);
    }
  }
  if (reached.size !== interior.length) problems.push(`${interior.length - reached.size} interior blocks cannot be reached from the start`);
  return problems;
}

/**
 * The odds that draw only one kind, dungeon type and size: the census's way to lay every pair at every size.
 * @param {string} kind @param {string} dungeonType @param {string} size
 */
const oddsOfOne = (kind, dungeonType, size) => ({ kinds: { [kind]: 1 }, dungeonTypes: { [kind]: { [dungeonType]: 1 } }, sizes: { [size]: 1 }, richness: { [DAY_RICHNESS[0]]: 1 }, eliteShare: 0 });

/**
 * The census: lairs laid from `rollsEach` rolls of every kind, dungeon type and size, and `defaultRolls` lairs and as
 * many spawned dungeons on the default odds, each plan checked; the Bay's mix checked against the templates MAPS.BSA
 * gives. Answers the counts and every problem found.
 * @param {string} arena2 the game files' folder
 * @param {{ rollsEach?: number, defaultRolls?: number }} [options]
 */
export function censusDayRolls(arena2, { rollsEach = ROLLS_EACH, defaultRolls = DEFAULT_ROLLS } = {}) {
  const data = loadData(arena2);
  const getModel = hostModelReader(data.arch);
  const templates = lairTemplates(hubRowsOf(data.maps), isMainStoryDungeon);
  const pools = lairPools(templates);
  const factsOf = createBlockFacts(data, getModel);
  const spawnTemplates = spawnIndexOf(data.maps).templates;
  const daggerfallsOwn = daggerfallsOwnUnmet(new Map([...templates, ['spawns', spawnTemplates]]), factsOf);
  /** @type {string[]} */
  const problems = [];
  const templatePairs = new Set([...templates].flatMap(([kind, list]) => list.map((template) => `${kind}:${template.mapTableData.dungeonType}`)));
  const mixPairs = new Set(Object.entries(BAY_LAIR_MIX).flatMap(([kind, mix]) => Object.keys(mix).map((dungeonType) => `${kind}:${dungeonType}`)));
  for (const pair of mixPairs) if (!templatePairs.has(pair)) problems.push(`the Bay's mix holds kind:type ${pair}, which no template has`);
  for (const pair of templatePairs) if (!mixPairs.has(pair)) problems.push(`a template is kind:type ${pair}, which the Bay's mix lacks`);

  const random = seededRng(CENSUS_SEED);
  const rolls = [];
  for (const [kind, mix] of Object.entries(BAY_LAIR_MIX)) {
    for (const dungeonType of Object.keys(mix)) {
      for (const size of DAY_ROLL_SIZES) for (let n = 0; n < rollsEach; n++) rolls.push(rollLairDay(oddsOfOne(kind, dungeonType, size), random));
    }
  }
  for (let n = 0; n < defaultRolls; n++) rolls.push(rollLairDay(DEFAULT_DAY_ODDS, random));

  const counts = { laid: 0, spawnsLaid: 0, questUsable: 0, daggerfallsOwnUnmet: daggerfallsOwn.size, /** @type {Record<string, number>} */ interiorBlocks: {}, /** @type {Record<string, number>} */ byKind: {} };
  /** One dungeon's plan checked and counted. @param {string} label @param {any[]} plan @param {number} expectedInterior */
  const checkPlan = (label, plan, expectedInterior) => {
    for (const problem of planProblems(plan, expectedInterior, factsOf, daggerfallsOwn)) problems.push(`${label}: ${problem}`);
    const interior = plan.filter((block) => !isBorderBlock(block.blockName));
    counts.interiorBlocks[interior.length] = (counts.interiorBlocks[interior.length] ?? 0) + 1;
    if (interior.some((block) => factsOf(block.blockName, block.isStartingBlock).questMarkers > 0)) counts.questUsable += 1;
  };
  for (const roll of rolls) {
    if (!roll) {
      problems.push('a roll drew nothing');
      continue;
    }
    const label = `kind ${roll.kind} type ${roll.dungeonType} ${roll.size} seed ${roll.layoutSeed}`;
    const lair = lairOfDayRoll(roll, { templates, pools });
    if (!lair) {
      problems.push(`${label}: no lair laid`);
      continue;
    }
    const again = lairOfDayRoll(roll, { templates, pools });
    if (again?.pick.template !== lair.pick.template || JSON.stringify(again?.blocks) !== JSON.stringify(lair.blocks)) problems.push(`${label}: the same roll laid another lair`);
    if (lair.pick.template.mapTableData.dungeonType !== roll.dungeonType || !templates.get(roll.kind)?.includes(lair.pick.template)) problems.push(`${label}: a template of another kind or type`);
    counts.laid += 1;
    counts.byKind[roll.kind] = (counts.byKind[roll.kind] ?? 0) + 1;
    checkPlan(label, lair.blocks, interiorBlocksOfRoll(lair.pick.template, roll));
  }
  for (let n = 0; n < defaultRolls; n++) {
    const roll = rollSpawnDay(DEFAULT_DAY_ODDS, random);
    const template = roll && spawnTemplateOfRoll(spawnTemplates, roll);
    const spawn = template && spawnCloneOn(spawnTemplates, { salt: WORLD_SALT, ...SPAWN_PIXEL, dayRoll: { day: SPAWN_DAY, roll } });
    if (!spawn) {
      problems.push('a spawn roll laid nothing');
      continue;
    }
    const label = `spawn of ${template.name} ${roll.size} seed ${roll.layoutSeed}`;
    if (spawn.dungeon.blocks === template.dungeon.blocks) problems.push(`${label}: its template's own plan`);
    counts.spawnsLaid += 1;
    checkPlan(label, spawn.dungeon.blocks, interiorBlocksOfRoll(template, roll));
  }
  return { counts, problems };
}

if (isMain(import.meta.url)) {
  const arena2 = process.argv[2];
  if (!arena2) {
    console.error('usage: node tools/dungeonDayCensus.mjs <arena2> [--rolls N]');
    process.exit(2);
  }
  const rollsAt = process.argv.indexOf('--rolls');
  const defaultRolls = rollsAt > 0 ? Number(process.argv[rollsAt + 1]) : DEFAULT_ROLLS;
  const { counts, problems } = censusDayRolls(arena2, { defaultRolls });
  console.log(`lairs laid: ${counts.laid}; by kind ${JSON.stringify(counts.byKind)}; spawned dungeons laid: ${counts.spawnsLaid}`);
  console.log(`interior blocks: ${JSON.stringify(counts.interiorBlocks)}`);
  console.log(`a quest can use: ${counts.questUsable} of ${counts.laid + counts.spawnsLaid}`);
  console.log(`block sides the Bay's own dungeons leave unmet too: ${counts.daggerfallsOwnUnmet}`);
  for (const problem of problems) console.log(`PROBLEM ${problem}`);
  console.log(problems.length ? `${problems.length} problems` : 'no problems');
  process.exit(problems.length ? 1 : 0);
}
