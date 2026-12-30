// @ts-check
// Where the gem veins and Amber Trees of a square stand, and what each is. They stand beside its ore veins and its trees
// (nodeLaw.js) as nodes of their own kinds, by the gem table in force (gemTables.js), and only on ground the game server
// has read: a region's gems are never a claimed climate's. A dungeon the server knows holds a Diamond vein on some days.
// Both ends work a node out from its id by this law, so the service knows each one is real. Pure.
import { TREE_GEM, DUNGEON_VEIN_GEM, GEM_DEFAULTS, amberShare, gemsOnGround } from './gemTables.js';
import { gemQualityAt } from './gemVeins.js';
import { dungeonOk, nodeRoll, nodeSlots } from './nodeLaw.js';
import { richness } from './provinceNodes.js';
import { PINE_WOOD, pickByWeight } from './commonDraws.js';

/** The three node kinds of the gems, as a node's id writes them. */
export const GEM_VEIN = 'gemvein';
export const AMBER_TREE = 'ambertree';
export const DEEP_GEM_VEIN = 'dgemvein';
/** Whether a node kind is one of the gems' own. @param {unknown} kind */
export const isGemNode = (kind) => kind === GEM_VEIN || kind === AMBER_TREE || kind === DEEP_GEM_VEIN;

/** A node's own rolls, by what each decides. */
const ROLL = Object.freeze({ east: 1, north: 2, gem: 3, quality: 4, count: 5 });
/** A dungeon's rolls stand on its id alone: it has no second coordinate. */
const NO_ROW = 0;
const UNITS = 2 ** 32;
/** How many times as often a Prospector finds a gem vein, on the surface and in a dungeon. */
const PROSPECTOR_VEINS = 2;
/** The narrowest edge of a square a node keeps clear of, as a share of the square. */
const EDGE = 0.04;

/**
 * A square's ground as a gem node reads it. `rareShare` is what Rare spawns gave the square's roll (toolGifts.js).
 * @typedef {{ x: number, y: number, day: number, seed?: number, climate: number, region?: number | null, confirmed?: boolean, jungle?: boolean, prospector?: boolean, rareShare?: number, tables?: { gems?: import('./gemTables.js').GemTables } }} GemGround
 * @typedef {{ slot: number, u: number, v: number, gem: string, quality: import('./gemVeins.js').GemQuality }} GemNode
 */

const unit = (
  /** @type {string} */ kind,
  /** @type {number} */ x,
  /** @type {number} */ y,
  /** @type {number} */ seed,
  /** @type {number} */ slot,
  /** @type {number} */ roll,
) => nodeRoll(kind, x, y, seed, slot, roll) / UNITS;
const tableOf = (/** @type {GemGround['tables']} */ tables) => tables?.gems ?? GEM_DEFAULTS;

/** A count that averages `average`: its whole part, and one more on the roll `chance`. @param {number} average @param {number} chance */
const countOf = (average, chance) => Math.floor(average) + (chance < average % 1 ? 1 : 0);

/** @param {string} kind @param {GemGround} ground @param {number} slot @param {string} gem @returns {GemNode} */
function nodeAt(kind, { x, y, day, seed = day, rareShare = 0 }, slot, gem) {
  const along = (/** @type {number} */ roll) => EDGE + (1 - 2 * EDGE) * unit(kind, x, y, seed, slot, roll);
  return {
    slot,
    u: along(ROLL.east),
    v: along(ROLL.north),
    gem,
    quality: gemQualityAt(unit(kind, x, y, seed, slot, ROLL.quality), rareShare),
  };
}

/** How many gem veins a square stands: its climate's average times its province's richness in veins, and twice that for a
 *  Prospector, or none where its
 *  region holds no gem on that climate. @param {GemGround} ground */
export function gemVeinCount({
  x,
  y,
  day,
  seed = day,
  climate,
  region = null,
  confirmed = false,
  prospector = false,
  tables,
}) {
  const table = tableOf(tables);
  if (!confirmed || region === null || !gemsOnGround(table, region, climate).length) return 0;
  const average = (table.counts[climate] ?? 0) * richness(region, 'vein') * (prospector ? PROSPECTOR_VEINS : 1);
  return countOf(average, unit(GEM_VEIN, x, y, seed, 0, ROLL.count));
}

/** One gem vein of a square, or null past its count. Its gem is drawn from its region's by weight.
 *  @param {GemGround & { slot: number }} ground @returns {GemNode | null} */
export function gemVein({ slot, ...ground }) {
  if (!Number.isSafeInteger(slot) || slot < 0 || slot >= gemVeinCount(ground)) return null;
  const { x, y, day, seed = day, climate, region = null, tables } = ground;
  const found = pickByWeight(
    gemsOnGround(tableOf(tables), region, climate),
    unit(GEM_VEIN, x, y, seed, slot, ROLL.gem),
  );
  return nodeAt(GEM_VEIN, ground, slot, found.gem);
}

/** How many Amber Trees a square stands: its region's share of the trees it stands. @param {GemGround} ground */
export function amberTreeCount({
  x,
  y,
  day,
  seed = day,
  climate,
  region = null,
  confirmed = false,
  jungle = false,
  tables,
}) {
  if (!confirmed) return 0;
  const trees = nodeSlots('tree', { x, y, climate, region, confirmed, jungle });
  return countOf(trees * amberShare(tableOf(tables), region, climate), unit(AMBER_TREE, x, y, seed, 0, ROLL.count));
}

/** One Amber Tree of a square, or null past its count. It is a Pine, whose sap Amber is; its quality sets its rank.
 *  @param {GemGround & { slot: number }} ground @returns {(GemNode & { material: string }) | null} */
export function amberTree({ slot, ...ground }) {
  if (!Number.isSafeInteger(slot) || slot < 0 || slot >= amberTreeCount(ground)) return null;
  return { ...nodeAt(AMBER_TREE, ground, slot, TREE_GEM), material: PINE_WOOD };
}

/** Every node of a square its counter names, slot 0 first.
 *  @template Node @param {number} count @param {(slot: number) => Node | null} nodeOf @returns {Node[]} */
const allOf = (count, nodeOf) =>
  Array.from({ length: count }, (_, slot) => nodeOf(slot)).filter((node) => node !== null);
/** Every gem vein of a square. @param {GemGround} ground */
export const gemVeins = (ground) => allOf(gemVeinCount(ground), (slot) => gemVein({ ...ground, slot }));
/** Every Amber Tree of a square. @param {GemGround} ground */
export const amberTrees = (ground) => allOf(amberTreeCount(ground), (slot) => amberTree({ ...ground, slot }));

/**
 * A dungeon's Diamond vein of a day, or null for none: one in a dungeon at most, only in a dungeon the game server
 * knows. `marker` and `bearing` say where it stands, as a dungeon's ore vein's do (nodeLaw.js dungeonVein).
 * @param {{ dungeon: number, day: number, slot?: number, confirmed?: boolean, prospector?: boolean, tables?: GemGround['tables'] }} place
 * @returns {{ slot: number, gem: string, quality: import('./gemVeins.js').GemQuality, marker: number, bearing: number } | null}
 */
export function dungeonGemVein({ dungeon, day, slot = 0, confirmed = false, prospector = false, tables }) {
  if (!confirmed || slot !== 0 || !dungeonOk(dungeon)) return null;
  const roll = (/** @type {number} */ what) => unit(DEEP_GEM_VEIN, dungeon, NO_ROW, day, slot, what);
  if (roll(ROLL.count) >= tableOf(tables).dungeon * (prospector ? PROSPECTOR_VEINS : 1)) return null;
  return {
    slot,
    gem: DUNGEON_VEIN_GEM,
    quality: gemQualityAt(roll(ROLL.quality)),
    marker: roll(ROLL.east),
    bearing: 2 * Math.PI * roll(ROLL.north),
  };
}
