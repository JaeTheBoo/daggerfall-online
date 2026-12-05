// @ts-check
// The lanes' tallies made into the bestiary's data: for each enemy its rates in every place and at every Luck, the
// class foes' grids by level, Luck and Renown, the metals pooled over the enemies with no metal drop of their own, and
// the stats rows and game rules beside them. The page (staff/app/bestiaryTab.js) reads this and nothing else.
import { isHumanoid } from '../../src/systems/survival/loot.js';
import { BOSS_LEVEL } from '../../src/systems/loot/lootRarity.js';
import { groupOfEnemy } from '../../staff/app/bestiaryModel.js';
import { PLACES, GRID_LEVELS, RENOWN_SAMPLES } from './bestiaryLanes.mjs';
import { LUCK_STEPS } from './gameRules.mjs';

/** The fields of a grid cell, in its order: the shares of bodies, the gear pieces a body leaves, then the share of
 *  pieces at least Magic, at least Rare, and Legendary. */
export const GRID_FIELDS = Object.freeze(['anyGear', 'weapon', 'armour', 'jewellery', 'clothing', 'piecesPerBody', 'magicOrBetter', 'rareOrBetter',
  'legendary', 'magicPieces', 'rarePieces', 'legendaryPieces']);
/** The tiers above Legendary that a body's piece can be, counted with Legendary. */
const ABOVE_LEGENDARY = Object.freeze(['aetheric', 'artifact', 'gilded']);

const percentOf = (part, whole) => (whole ? Math.round((10000 * part) / whole) / 100 : 0);
/** Each count as its share of their sum. @param {Record<string, number>} counts */
function sharesOf(counts) {
  const total = Object.values(counts).reduce((sum, count) => sum + count, 0);
  return Object.fromEntries(Object.entries(counts).map(([name, count]) => [name, percentOf(count, total)]));
}
const sumOf = (counts) => Object.values(counts).reduce((sum, count) => sum + count, 0);

/** A tally (simulateLane.mjs) as the page's rates. */
export function ratesOf(tally) {
  return {
    bodies: tally.bodies,
    anyGear: percentOf(tally.anyGear, tally.bodies),
    weapon: percentOf(tally.weapon, tally.bodies),
    armour: percentOf(tally.armour, tally.bodies),
    jewellery: percentOf(tally.jewellery, tally.bodies),
    clothing: percentOf(tally.clothing, tally.bodies),
    magicOrBetter: percentOf(tally.magicOrBetter, tally.bodies),
    rareOrBetter: percentOf(tally.rareOrBetter, tally.bodies),
    legendary: percentOf(tally.legendary, tally.bodies),
    piecesPerBody: tally.bodies ? Math.round((100 * tally.pieces) / tally.bodies) / 100 : 0,
    weaponPieces: sumOf(tally.weaponMetals),
    armourPieces: sumOf(tally.armourMaterials),
    weaponMetals: sharesOf(tally.weaponMetals),
    armourMaterials: sharesOf(tally.armourMaterials),
    tiers: sharesOf(tally.tiers),
  };
}

/** A tally as a grid cell, in GRID_FIELDS' order. */
export function gridCellOf(tally) {
  const rates = ratesOf(tally);
  const tiers = rates.tiers;
  const legendary = (tiers.legendary ?? 0) + ABOVE_LEGENDARY.reduce((sum, tier) => sum + (tiers[tier] ?? 0), 0);
  const rare = legendary + (tiers.rare ?? 0);
  const round = (value) => Math.round(value * 100) / 100;
  return [rates.anyGear, rates.weapon, rates.armour, rates.jewellery, rates.clothing, rates.piecesPerBody, rates.magicOrBetter,
    rates.rareOrBetter, rates.legendary, round(rare + (tiers.magic ?? 0)), round(rare), round(legendary)];
}

/** The online dungeons' quality is left out: the server lanes run at low room levels, where the rarity gate holds
 *  Rare and Legendary back, and the page never shows the gate. */
function withoutQuality(rates) {
  const { magicOrBetter, rareOrBetter, legendary, tiers, ...rest } = rates;
  return rest;
}

/** The metals of every enemy without its own metal drop, pooled: what a lane's ordinary roll gives. */
function pooledMetals(tallies, specialIds) {
  /** @type {Record<string, number>} */
  const weaponMetals = {};
  /** @type {Record<string, number>} */
  const armourMaterials = {};
  for (const [id, tally] of Object.entries(tallies)) {
    if (specialIds.has(Number(id))) continue;
    for (const [name, count] of Object.entries(tally.weaponMetals)) weaponMetals[name] = (weaponMetals[name] ?? 0) + count;
    for (const [name, count] of Object.entries(tally.armourMaterials)) armourMaterials[name] = (armourMaterials[name] ?? 0) + count;
  }
  return { weaponMetals: sharesOf(weaponMetals), armourMaterials: sharesOf(armourMaterials) };
}

/**
 * The bestiary's data from every lane's tallies, the stats rows and the rules.
 * @param {{ lanes: Map<string, Record<number, any>>, stats: any[], rules: any, generated: Record<string, any> }} parts
 */
export function mergeBestiary({ lanes, stats, rules, generated }) {
  const lane = (id) => {
    const tallies = lanes.get(id);
    if (!tallies) throw new Error(`the lane ${id} did not run`);
    return tallies;
  };
  const specialIds = new Set(Object.keys(rules.metalDrops).map(Number));
  const placeLane = (place) => lane(place.lane);
  const monsters = stats.map((row) => {
    const places = Object.fromEntries(PLACES.map((place) => {
      const rates = ratesOf(placeLane(place)[row.id]);
      return [place.id, place.kind === 'server' ? withoutQuality(rates) : rates];
    }));
    return {
      id: row.id,
      // the base game has two Dragonlings; the second is DFU's Dragonling_Alternate
      name: row.id === 40 ? `${row.name} (variant)` : row.name,
      source: row.id < 256 ? 'base' : 'expansion',
      levelAbovePlayer: row.levelAbovePlayer,
      group: groupOfEnemy(row.id, row.family),
      family: row.family,
      level: row.level,
      boss: row.affinity === 'Daedra' || (row.level ?? 0) >= BOSS_LEVEL,
      humanoid: isHumanoid({ mobileType: row.id, basics: { team: row.team, affinity: row.affinity } }),
      lootTable: row.lootTable,
      places,
      luck: Object.fromEntries(LUCK_STEPS.map((luck) => [luck, ratesOf(lane(`luck${luck}`)[row.id])])),
    };
  });
  const classIds = stats.filter((row) => row.isClass).map((row) => row.id);
  const levelGrid = {
    levels: GRID_LEVELS, lucks: LUCK_STEPS, fields: GRID_FIELDS,
    enemies: Object.fromEntries(classIds.map((id) => [id, GRID_LEVELS.map((level) => LUCK_STEPS.map((luck) => gridCellOf(lane(`levelGrid${level}_${luck}`)[id])))])),
  };
  const renown = {
    renowns: RENOWN_SAMPLES, levels: GRID_LEVELS, fields: GRID_FIELDS,
    everyEnemy: Object.fromEntries(stats.map((row) => [row.id, RENOWN_SAMPLES.map((value) => gridCellOf(lane(`renown${value}`)[row.id]))])),
    classByLevel: Object.fromEntries(classIds.map((id) => [id, RENOWN_SAMPLES.map((value) => GRID_LEVELS.map((level) => gridCellOf(lane(`renownGrid${value}_${level}`)[id])))])),
  };
  return {
    version: 1,
    generated,
    places: PLACES.map(({ id, label, kind }) => ({ id, label, kind })),
    monsters,
    pooled: Object.fromEntries(PLACES.map((place) => [place.id, pooledMetals(placeLane(place), specialIds)])),
    pooledByLuck: Object.fromEntries(LUCK_STEPS.map((luck) => [luck, pooledMetals(lane(`luck${luck}`), specialIds)])),
    levelGrid,
    renown,
    rules,
    stats,
  };
}
