// @ts-check
// A pack's cells among Daggerfall's (src/world/dungeonPacks/packMix.js): the day's plan keeps its shape, holds at least
// the cells its size asks for and no more than it can carry, and is the same from one roll on every machine. Then the
// one cell a regular dungeon may hold. The cells and the plans are made up, so no game file is needed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { lendPackCell, mixPackCells, PACK_PART_OF_SIZE } from '../../src/world/dungeonPacks/packMix.js';
import { DAY_ROLL_SIZES } from '../../src/world/dungeon/dungeonDayRoll.js';
import { isBorderBlock } from '../../src/world/dungeon/dungeonFires.js';
import { plannedLair, seedList } from './dungeonPackFixture.mjs';

/** @typedef {import('../../src/world/dungeonPacks/packFormat.js').PackCell} PackCell */

const seeds = seedList(300);
const isPackBlock = (/** @type {{ blockName: string }} */ { blockName }) => blockName.startsWith('NP') || blockName.startsWith('BP');
/** A cell of the made-up pack. @param {string} block @param {number} monsters @param {any} [more] @returns {PackCell} */
const cell = (block, monsters, more = {}) => ({ id: 0, block: `${block}.RDB`, name: block, random: true, start: true, triangles: monsters * 1000, monsters, objects: new Map(), ...more });
/** Twelve inner cells and five borders, light ones and heavy ones, and a quest's that no random dungeon lays. */
const CELLS = [
  ...[8, 12, 15, 18, 20, 24, 30, 35, 40, 50, 70].map((monsters, i) => cell(`NP${i}`, monsters)),
  cell('NPDEEP', 10, { start: false }),
  ...[2, 4, 8, 15, 30].map((monsters, i) => cell(`BP${i}`, monsters, { start: false })),
  cell('NPQUEST', 1, { random: false }),
];
const cellOfBlock = new Map(CELLS.map((one) => [one.block, one]));
/** @param {string} size @param {number} layoutSeed */
const planOf = (size, layoutSeed) => plannedLair({ size, layoutSeed }).dungeon.blocks;
/** @param {any} laid what mixPackCells laid, split into the pack's inner cells and borders */
const packPartOf = (laid) => {
  const cells = laid.filter(isPackBlock).map((/** @type {any} */ block) => block.blockName);
  return { inner: cells.filter((/** @type {string} */ name) => !isBorderBlock(name)), border: cells.filter(isBorderBlock) };
};
const weightOf = (/** @type {string[]} */ blocks, /** @type {'monsters' | 'triangles'} */ key) => blocks.reduce((sum, block) => sum + (cellOfBlock.get(block)?.[key] ?? 0), 0);

test('a pack\'s dungeon is the day\'s own plan with cells of the pack in it, at least as many as its size asks for', () => {
  for (const size of DAY_ROLL_SIZES) {
    const { inner: leastInner, border: leastBorder, most } = PACK_PART_OF_SIZE[size];
    const shares = [];
    for (const layoutSeed of seeds) {
      const plan = planOf(size, layoutSeed);
      const laid = mixPackCells(plan, CELLS, { size, layoutSeed });
      assert.ok(laid);
      assert.deepEqual(laid.map(({ x, z, isStartingBlock }) => [x, z, isStartingBlock]), plan.map((/** @type {any} */ b) => [b.x, b.z, b.isStartingBlock]), 'the same shape');
      laid.forEach((block, i) => {
        assert.equal(isBorderBlock(block.blockName), isBorderBlock(plan[i].blockName), 'an inner cell for an inner block, a border for a border');
        if (!isPackBlock(block)) assert.equal(block, plan[i], 'the rest are the plan\'s own');
      });
      assert.ok(cellOfBlock.get(laid[0].blockName)?.start, 'the player arrives in the ruin');
      const { inner, border } = packPartOf(laid);
      assert.ok(inner.length >= leastInner && border.length >= leastBorder, `${size}: ${inner.length} inner, ${border.length} border`);
      for (const key of /** @type {const} */ (['monsters', 'triangles'])) assert.ok(weightOf([...inner, ...border], key) <= most[key], `${size}: ${key} over its budget`);
      assert.ok(![...inner, ...border].includes('NPQUEST.RDB'), 'a quest\'s cell waits for its quest');
      assert.deepEqual(mixPackCells(plan, CELLS, { size, layoutSeed }), laid, 'the same roll, the same dungeon');
      shares.push((inner.length + border.length) / laid.length);
    }
    assert.ok(shares.some((share) => share < 1), `${size}: Daggerfall's cells stand among them`);
  }
});

test('the inner cells hold together from the start, and the needed borders stand beside them', () => {
  for (const layoutSeed of seeds) {
    const laid = mixPackCells(planOf('huge', layoutSeed), CELLS, { size: 'huge', layoutSeed }) ?? [];
    const core = laid.filter((block) => !isBorderBlock(block.blockName)).slice(0, PACK_PART_OF_SIZE.huge.inner);
    assert.ok(core.every(isPackBlock), 'the first ones laid');
    const beside = laid.filter((block) => isBorderBlock(block.blockName) && core.some((one) => Math.abs(one.x - block.x) + Math.abs(one.z - block.z) === 1));
    assert.ok(beside.filter(isPackBlock).length >= Math.min(PACK_PART_OF_SIZE.huge.border, beside.length));
  }
});

test('no cell stands twice while another would fit, and the fewest are laid whatever they weigh', () => {
  const light = CELLS.map((one) => ({ ...one, monsters: 1, triangles: 1 }));
  for (const layoutSeed of seeds) {
    const { inner } = packPartOf(mixPackCells(planOf('huge', layoutSeed), light, { size: 'huge', layoutSeed }));
    assert.equal(new Set(inner).size, inner.length, 'twelve to choose from');
  }
  const heavy = [cell('NP1', 500), cell('NP2', 400), cell('BP1', 300, { start: false })];
  const { inner, border } = packPartOf(mixPackCells(planOf('medium', 7), heavy, { size: 'medium', layoutSeed: 7 }));
  assert.deepEqual([...inner].sort(), ['NP1.RDB', 'NP2.RDB']);
  assert.deepEqual(border, ['BP1.RDB', 'BP1.RDB'], 'its only border, twice, and no more than asked for');
});

test('a block that is never kept gives way to a cell wherever it is laid', () => {
  let seen = 0;
  for (const layoutSeed of seeds) {
    const plan = planOf('huge', layoutSeed);
    seen += plan.filter((/** @type {any} */ block) => block.blockName === 'N0000003.RDB').length;
    const laid = mixPackCells(plan, CELLS, { size: 'huge', layoutSeed }, ['N0000003.RDB']) ?? [];
    assert.ok(laid.length && laid.every((block) => block.blockName !== 'N0000003.RDB'));
  }
  assert.ok(seen > seeds.length / 2, 'and the plans held it');
});

test('a pack with no border of its own keeps the plan\'s, and one with nothing to arrive in lays nothing', () => {
  const roll = { size: 'small', layoutSeed: 1 };
  const plan = planOf('small', 1);
  const innerOnly = mixPackCells(plan, CELLS.filter((one) => !isBorderBlock(one.block)), roll);
  assert.deepEqual(innerOnly?.slice(1), plan.slice(1), 'every side still closed');
  assert.ok(innerOnly && isPackBlock(innerOnly[0]));
  assert.equal(mixPackCells(plan, CELLS.filter((one) => !one.start), roll), null);
  assert.equal(mixPackCells([], CELLS, roll), null);
});

test('a regular dungeon is lent no cell where none of the lent ones goes there', () => {
  const small = planOf('small', 1);
  assert.equal(lendPackCell(small, CELLS, ['NP1.RDB'], { layoutSeed: 1 }), null, 'only its borders can give way');
  assert.equal(lendPackCell(small, CELLS, [], { layoutSeed: 1 }), null);
  assert.equal(lendPackCell(small, CELLS, ['BP1.RDB'], { layoutSeed: 1 })?.filter(isPackBlock).length, 1);
});
