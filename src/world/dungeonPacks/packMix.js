// @ts-check
// How a pack's cells stand among Daggerfall's. A pack's dungeon keeps the plan its day's roll laid (world/
// tamrielDungeons.js planOfDayRoll): the same size and shape, with cells of the pack in place of some of its blocks.
// Every cell opens at the places Daggerfall's own blocks do, so the two kinds stand side by side. A regular dungeon may
// hold one such cell. Each draw reads the roll's layout seed, so every machine lays the same dungeon. Pure.
import { hash32 } from '../blockHash.js';
import { HUGE_DAY_SIZE } from '../dungeon/dungeonDayRoll.js';
import { isBorderBlock } from '../dungeon/dungeonFires.js';

/** @typedef {import('./packFormat.js').PackCell} PackCell */
/** @typedef {{ x: number, z: number, blockName: string, isStartingBlock: boolean }} LaidBlock */
/** @typedef {{ monsters: number, triangles: number }} Weight */

/** The salts the draws read a layout seed under: the cells of a pack's dungeon, and a regular dungeon's one cell. */
const PACK_PLAN_SALT = 0x4b17;
const LENT_CELL_SALT = 0x4b18;

/**
 * For each size of the day's roll: the fewest inner and border cells of the pack a dungeon has, and the most monsters
 * and triangles all its pack cells hold together. Daggerfall's blocks are not counted: a whole huge dungeon of them is
 * lighter than one heavy cell.
 * @type {Readonly<Record<string, Readonly<{ inner: number, border: number, most: Weight }>>>}
 */
export const PACK_PART_OF_SIZE = Object.freeze({
  small: Object.freeze({ inner: 1, border: 2, most: Object.freeze({ monsters: 75, triangles: 170_000 }) }),
  medium: Object.freeze({ inner: 2, border: 2, most: Object.freeze({ monsters: 95, triangles: 170_000 }) }),
  full: Object.freeze({ inner: 2, border: 3, most: Object.freeze({ monsters: 110, triangles: 220_000 }) }),
  [HUGE_DAY_SIZE]: Object.freeze({ inner: 4, border: 4, most: Object.freeze({ monsters: 150, triangles: 300_000 }) }),
});
/** The chance each block past the fewest becomes a cell of the pack too, where the budget holds one. */
const MORE_INNER_CHANCE = 1 / 3;
const MORE_BORDER_CHANCE = 1 / 4;

/** The numbers a hash answers, and what a cell weighs by. */
const HASH_SPAN = 2 ** 32;
const WEIGHTS = Object.freeze(/** @type {const} */ (['monsters', 'triangles']));

/** The draws of one dungeon: each call the next number below `n`. @param {number} salt @param {number} seed */
export function drawsOn(salt, seed) {
  let drawn = 0;
  return (/** @type {number} */ n) => hash32(salt, seed, drawn++) % n;
}

/**
 * What picks a pack's cells for one dungeon and keeps count of what they weigh.
 * @param {Weight} most the budget @param {(n: number) => number} draw
 */
function createCellPicker(most, draw) {
  /** @type {Set<string>} */
  const laid = new Set();
  const spent = { monsters: 0, triangles: 0 };

  /** The least `count` of `cells` can weigh, those not laid yet first.
   *  @param {readonly PackCell[]} cells @param {number} count @param {'monsters' | 'triangles'} weight */
  const leastOf = (cells, count, weight) => {
    if (!count || !cells.length) return 0;
    const fresh = cells.filter((cell) => !laid.has(cell.block)).map((cell) => cell[weight]).sort((a, b) => a - b).slice(0, count);
    const repeated = (count - fresh.length) * Math.min(...cells.map((cell) => cell[weight]));
    return fresh.reduce((sum, value) => sum + value, repeated);
  };
  const shareOfBudget = (/** @type {PackCell} */ cell) => WEIGHTS.reduce((sum, weight) => sum + cell[weight] / most[weight], 0);

  /**
   * A cell of `cells` that fits with the cells `after` still to come, one not laid yet where one fits. Where none fits,
   * the lightest when `isNeeded`, else null.
   * @param {readonly PackCell[]} cells
   * @param {{ after?: ReadonlyArray<readonly [readonly PackCell[], number]>, isNeeded?: boolean }} [terms]
   * @returns {?PackCell}
   */
  return function pick(cells, { after = [], isNeeded = false } = {}) {
    const kept = Object.fromEntries(WEIGHTS.map((weight) => [weight, after.reduce((sum, [list, count]) => sum + leastOf(list, count, weight), 0)]));
    const fits = (/** @type {PackCell} */ cell) => WEIGHTS.every((weight) => spent[weight] + cell[weight] + kept[weight] <= most[weight]);
    const fitting = cells.filter(fits);
    const fresh = fitting.filter((cell) => !laid.has(cell.block));
    const choices = fresh.length ? fresh : fitting;
    let cell = choices.length ? choices[draw(choices.length)] : null;
    if (!cell && isNeeded) {
      const unlaid = cells.filter((one) => !laid.has(one.block));
      cell = (unlaid.length ? unlaid : cells).reduce((lightest, one) => (shareOfBudget(one) < shareOfBudget(lightest) ? one : lightest));
    }
    if (!cell) return null;
    laid.add(cell.block);
    for (const weight of WEIGHTS) spent[weight] += cell[weight];
    return cell;
  };
}

/** A list in an order of the draw's own. @template T @param {readonly T[]} list @param {(n: number) => number} draw */
function shuffled(list, draw) {
  const left = [...list];
  return list.map(() => left.splice(draw(left.length), 1)[0]);
}

/** A plan's block as it is laid, with a pack's cell in its place where it has one.
 *  @param {LaidBlock} block @param {PackCell | null | undefined} cell */
const standIn = (block, cell) => (cell ? { x: block.x, z: block.z, blockName: cell.block, isStartingBlock: !!block.isStartingBlock } : block);

/**
 * A day's plan with a pack's cells in it: the inner cells its size asks for, from the start outward, then the borders
 * beside them, then more by chance while the budget holds them. The fewest are laid whatever they weigh, and so is one
 * for each inner block of `neverKept`. A pack with no border leaves the plan's own, and one with no start answers null.
 * @param {readonly LaidBlock[]} plan in laying order, the start first @param {readonly PackCell[]} cells
 * @param {{ size: string, layoutSeed: number }} roll @param {readonly string[]} [neverKept] blocks by name
 * @returns {?LaidBlock[]}
 */
export function mixPackCells(plan, cells, { size, layoutSeed }, neverKept = []) {
  const usable = cells.filter((cell) => cell.random);
  const borderCells = usable.filter((cell) => isBorderBlock(cell.block));
  const innerCells = usable.filter((cell) => !isBorderBlock(cell.block));
  const startCells = innerCells.filter((cell) => cell.start);
  const inner = plan.filter((block) => !isBorderBlock(block.blockName));
  if (!startCells.length || !inner.length) return null;
  const part = PACK_PART_OF_SIZE[size] ?? PACK_PART_OF_SIZE.full;
  const draw = drawsOn(PACK_PLAN_SALT, layoutSeed);
  const isDrawn = (/** @type {number} */ chance) => draw(HASH_SPAN) / HASH_SPAN < chance;
  const pick = createCellPicker(part.most, draw);
  /** @type {Map<LaidBlock, ?PackCell>} */
  const cellOf = new Map();

  const core = inner.filter((block, place) => place < part.inner || neverKept.includes(block.blockName));
  const borders = plan.filter((block) => isBorderBlock(block.blockName));
  const closing = borderCells.length ? Math.min(part.border, borders.length) : 0;
  core.forEach((block, place) => {
    const after = /** @type {const} */ ([[innerCells, core.length - place - 1], [borderCells, closing]]);
    cellOf.set(block, pick(place === 0 ? startCells : innerCells, { after, isNeeded: true }));
  });
  const isBesideCore = (/** @type {LaidBlock} */ block) => core.some((one) => Math.abs(one.x - block.x) + Math.abs(one.z - block.z) === 1);
  const ordered = [...shuffled(borders.filter(isBesideCore), draw), ...shuffled(borders.filter((block) => !isBesideCore(block)), draw)];
  ordered.slice(0, closing).forEach((block, place) => cellOf.set(block, pick(borderCells, { after: [[borderCells, closing - place - 1]], isNeeded: true })));

  for (const block of inner) if (!core.includes(block) && isDrawn(MORE_INNER_CHANCE)) cellOf.set(block, pick(innerCells));
  for (const block of ordered.slice(closing)) if (isDrawn(MORE_BORDER_CHANCE)) cellOf.set(block, pick(borderCells));
  return plan.map((block) => standIn(block, cellOf.get(block)));
}

/**
 * A regular day's plan with one cell of a pack in it: in place of an inner block that is not the start, or of a border
 * where the start is the only inner block. Null where the pack lends none that goes there.
 * @param {readonly LaidBlock[]} plan @param {readonly PackCell[]} cells
 * @param {readonly string[]} lent the blocks the pack lends @param {{ layoutSeed: number }} roll
 * @returns {?LaidBlock[]}
 */
export function lendPackCell(plan, cells, lent, { layoutSeed }) {
  const inner = plan.filter((block) => !isBorderBlock(block.blockName) && !block.isStartingBlock);
  const places = inner.length ? inner : plan.filter((block) => isBorderBlock(block.blockName));
  const choices = cells.filter((cell) => lent.includes(cell.block) && isBorderBlock(cell.block) === !inner.length);
  if (!places.length || !choices.length) return null;
  const draw = drawsOn(LENT_CELL_SALT, layoutSeed);
  const place = places[draw(places.length)];
  const cell = choices[draw(choices.length)];
  return plan.map((block) => (block === place ? standIn(block, cell) : block));
}
