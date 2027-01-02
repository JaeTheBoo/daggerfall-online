#!/usr/bin/env node
// @ts-check
// How often each Dwemer cell (src/world/dungeonPacks/dwemerCells.js) stands, and what the dungeons that hold them weigh.
// Every size is laid from day rolls on the real odds, as a Dwemer dungeon and as a regular one with its one cell, and
// each plan is held to what a walkable dungeon needs (tools/dungeonDayCensus.mjs planProblems).
//
//   node tools/dwemerCensus.mjs <arena2> [--rolls N]    prints the counts and each problem; exit 1 if any

import { isMain } from './lib/isMain.mjs';
import { loadData } from './climbDungeonProbe.mjs';
import { hostModelReader } from './dungeonFireProbe.mjs';
import { createBlockFacts, daggerfallsOwnUnmet, planProblems } from './dungeonDayCensus.mjs';
import { openServerPacks } from '../game-server/src/dungeonPacks.js';
import { hubRowsOf } from '../game-server/src/pastTheBayLairs.js';
import { LOCATION_TYPES } from '../src/formats/mapsFile.js';
import { seededRng } from '../src/systems/wind/wind.js';
import { customModelFor } from '../src/world/customModels.js';
import { DAY_ROLL_SIZES, DEFAULT_DAY_ODDS, rollLairDay } from '../src/world/dungeon/dungeonDayRoll.js';
import { isBorderBlock } from '../src/world/dungeon/dungeonFires.js';
import { isMainStoryDungeon } from '../src/world/dungeon/dungeonTextures.js';
import { DWEMER_CELLS } from '../src/world/dungeonPacks/dwemerCells.js';
import { openedPacks } from '../src/world/dungeonPacks/openPacks.js';
import { layLentCell, layPackDungeon } from '../src/world/dungeonPacks/packDraw.js';
import { isPackModelId } from '../src/world/dungeonPacks/packNumbers.js';
import { interiorBlocksOfRoll, lairOfDayRoll, lairPools, lairTemplates } from '../src/world/tamrielDungeons.js';

/** The slug of the pack the ledger is of. */
const DWEMER_PACK = 'dwemer-ruin';
/** Dungeons laid of each size, unless asked for more or fewer. */
const DEFAULT_ROLLS = 1000;
/** The census's own seed, so two runs lay the same dungeons. */
const CENSUS_SEED = 0x49e0;

/** The middle and the most of a list of numbers. @param {number[]} values */
function middleAndMost(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return { middle: sorted[sorted.length >> 1], most: sorted[sorted.length - 1] };
}

/**
 * What one size's dungeons came to: how many were laid, the fewest Dwemer inner and border cells one held, the Dwemer
 * share of all their cells, and the middle and the most of what a whole one weighs.
 * @typedef {{ laid: number, fewestInner: number, fewestBorder: number, dwemerShare: number,
 *   monsters: { middle: number, most: number }, triangles: { middle: number, most: number } }} SizeCount
 */

/**
 * The census. `sizes` is each size's Dwemer dungeons; `stands` the share of all of them that hold each cell, and
 * `lent` the same of the regular dungeons that hold one, both by block.
 * @param {string} arena2 the game files' folder @param {{ rolls?: number }} [options] dungeons of each size
 * @returns {{ sizes: Record<string, SizeCount>, stands: Map<string, number>, lent: Map<string, number>, problems: string[] }}
 */
export function censusDwemer(arena2, { rolls = DEFAULT_ROLLS } = {}) {
  const data = loadData(arena2);
  openServerPacks();
  const open = openedPacks().find(({ entry }) => entry.slug === DWEMER_PACK);
  if (!open) throw new Error(`the ${DWEMER_PACK} pack is not open`);
  const daggerfallModel = hostModelReader(data.arch);
  const getModel = (/** @type {number} */ id) => (isPackModelId(id) ? customModelFor(id) : daggerfallModel(id));
  const factsOf = createBlockFacts(data, getModel);
  const templates = lairTemplates(hubRowsOf(data.maps), isMainStoryDungeon);
  const pools = lairPools(templates);
  const daggerfallsOwn = daggerfallsOwnUnmet(templates, factsOf);
  const cellBlocks = new Set(DWEMER_CELLS.map(({ block }) => block));
  const isDwemer = (/** @type {{ blockName: string }} */ { blockName }) => cellBlocks.has(blockName);
  const random = seededRng(CENSUS_SEED);

  /** @type {string[]} */
  const problems = [];
  /** @type {Record<string, SizeCount>} */
  const sizes = {};
  const stood = new Map([...cellBlocks].map((block) => [block, 0]));
  const lentCount = new Map(stood);
  const countCells = (/** @type {Map<string, number>} */ counts, /** @type {any[]} */ cells) => {
    for (const block of new Set(cells.map(({ blockName }) => blockName))) counts.set(block, (counts.get(block) ?? 0) + 1);
  };

  for (const size of DAY_ROLL_SIZES) {
    const counted = { laid: 0, fewestInner: Infinity, fewestBorder: Infinity, cells: 0, dwemer: 0, /** @type {number[]} */ monsters: [], /** @type {number[]} */ triangles: [] };
    while (counted.laid < rolls) {
      const roll = rollLairDay({ ...DEFAULT_DAY_ODDS, sizes: { [size]: 1 }, eliteShare: 0 }, random);
      if (!roll || roll.kind === LOCATION_TYPES.Graveyard) continue;
      const lair = lairOfDayRoll(roll, { templates, pools });
      if (!lair) throw new Error(`a roll laid no lair: ${JSON.stringify(roll)}`);
      const regular = { ...lair.pick.template, dungeon: { ...lair.pick.template.dungeon, blocks: lair.blocks } };
      const inner = interiorBlocksOfRoll(lair.pick.template, roll);
      const ruin = layPackDungeon(regular, open, roll).dungeon.blocks;
      const visited = layLentCell(regular, open, roll).dungeon.blocks;
      for (const [label, plan] of /** @type {[string, any[]][]} */ ([['Dwemer', ruin], ['one-cell', visited]]))
        for (const problem of planProblems(plan, inner, factsOf, daggerfallsOwn)) problems.push(`${label} ${size} seed ${roll.layoutSeed}: ${problem}`);
      if (visited.filter(isDwemer).length !== 1) problems.push(`one-cell ${size} seed ${roll.layoutSeed}: ${visited.filter(isDwemer).length} Dwemer cells`);

      const dwemer = ruin.filter(isDwemer);
      const borders = dwemer.filter(({ blockName }) => isBorderBlock(blockName)).length;
      const facts = ruin.map((/** @type {any} */ block) => factsOf(block.blockName, block.isStartingBlock));
      counted.laid += 1;
      counted.fewestInner = Math.min(counted.fewestInner, dwemer.length - borders);
      counted.fewestBorder = Math.min(counted.fewestBorder, borders);
      counted.cells += ruin.length;
      counted.dwemer += dwemer.length;
      counted.monsters.push(facts.reduce((sum, { monsters }) => sum + monsters, 0));
      counted.triangles.push(facts.reduce((sum, { triangles }) => sum + triangles, 0));
      countCells(stood, dwemer);
      countCells(lentCount, visited.filter(isDwemer));
    }
    const { laid, fewestInner, fewestBorder, cells, dwemer, monsters, triangles } = counted;
    sizes[size] = { laid, fewestInner, fewestBorder, dwemerShare: dwemer / cells, monsters: middleAndMost(monsters), triangles: middleAndMost(triangles) };
  }
  const total = rolls * DAY_ROLL_SIZES.length;
  const sharesOf = (/** @type {Map<string, number>} */ counts) => new Map([...counts].map(([block, count]) => [block, count / total]));
  return { sizes, stands: sharesOf(stood), lent: sharesOf(lentCount), problems };
}

if (isMain(import.meta.url)) {
  const arena2 = process.argv[2];
  if (!arena2) {
    console.error('usage: node tools/dwemerCensus.mjs <arena2> [--rolls N]');
    process.exit(2);
  }
  const rollsAt = process.argv.indexOf('--rolls');
  const { sizes, stands, lent, problems } = censusDwemer(arena2, { rolls: rollsAt > 0 ? Number(process.argv[rollsAt + 1]) : DEFAULT_ROLLS });
  const percent = (/** @type {number} */ share) => `${(share * 100).toFixed(1)}%`;
  for (const [size, { laid, fewestInner, fewestBorder, dwemerShare, monsters, triangles }] of Object.entries(sizes))
    console.log(`${size}: ${laid} laid, at least ${fewestInner} inner and ${fewestBorder} border, ${percent(dwemerShare)} of cells Dwemer; monsters ${monsters.middle} (most ${monsters.most}); triangles ${Math.round(triangles.middle)} (most ${Math.round(triangles.most)})`);
  console.log('\ncell, role: share of Dwemer dungeons that hold it, share of one-cell dungeons it is the cell of');
  for (const { block, name, role } of DWEMER_CELLS) if (role !== 'entrance') console.log(`${block} ${name}, ${role}: ${percent(stands.get(block) ?? 0)}, ${percent(lent.get(block) ?? 0)}`);
  for (const problem of problems) console.log(`PROBLEM ${problem}`);
  console.log(problems.length ? `${problems.length} problems` : 'no problems');
  process.exit(problems.length ? 1 : 0);
}
