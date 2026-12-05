// @ts-check
// What a caravan on the road can honestly hand a character, by the game's own tables: the home holds the watched words
// (claimBook.js CLAIM_WATCHED, server/src/homeWatched.js) to it. An escort pays at most the longest walk a merchant's
// cycle allows at the character's level, and the most foes a fight on the road holds. A caravan's counter is a General
// Store's or a Pawn Shop's shelf at quality 20 at most: its groups, its stacks, its metals by the character's level, and
// each piece as the mint makes it. Its regular magic items are MAGIC.DEF's, each power at its own worth. The numbers are
// the page's own (systems/livingWorld/caravanDoor.js, trips.js, trouble.js, systems/shopStock.js), held equal by test.
import { skyMinutesPerMsAt } from '../skyLaw.js';
import { setItemFields, mintCondition, isAmmunition } from '../../systems/item/itemTemplates.js';
import { createWeapon, MATERIALS_BY_MODIFIER, withoutDaedric } from '../../combat/enemyEquipment.js';
import { PIECE_FREE_FIELDS } from './pieceBook.js';

/** The escort's terms: a day's base and a level's more, a foe's pay, the most foes, a merchant's cycle, the paces. */
export const ROAD_ESCORT = Object.freeze({
  day: 60,
  level: 15,
  fight: 100,
  foes: 6,
  cycleDays: 7,
  calendarMpm: 1.3 / 0.2,
  walkMpm: 1.3,
});

/**
 * The most an escort pays a character of `level`: every day of a merchant's whole cycle walked, and a fight's most foes.
 * @param {number} level @param {number} [nowMs] the sky's rate at that instant sets the cycle's days
 */
export function escortMost(level, nowMs = Date.now()) {
  const E = ROAD_ESCORT;
  const mpm = E.walkMpm / Math.max(1e-9, skyMinutesPerMsAt(nowMs) * 1000);
  const days = Math.max(2, Math.round(E.cycleDays * Math.max(1, E.calendarMpm / Math.max(0.1, mpm))));
  return days * (E.day + E.level * Math.max(1, level | 0)) + E.fight * E.foes;
}

/** The most coin a caravan counter's purse holds: its quality's (300 a quality) at quality 20. */
export const COUNTER_PURSE_MOST = 300 * 20;
/** The groups a General Store's or a Pawn Shop's shelf stocks, and the most of one stack (else one). */
export const COUNTER_GROUPS = Object.freeze([
  'Armor',
  'Books',
  'Gems',
  'Jewellery',
  'MensClothing',
  'Paintings',
  'ReligiousItems',
  'UselessItems1',
  'UselessItems2',
  'Weapons',
  'WomensClothing',
]);
export const COUNTER_STACK_MOST = Object.freeze({ Weapons: 120, UselessItems2: 99, UselessItems1: 3, Books: 5 });
/** A shelf's Potion of Healing's worth (healingSupply.js mintHealingPotion). */
export const COUNTER_POTION_WORTH = 50;
/** A regular magic item's uses, and each power (`type.param`) at its worth. */
export const COUNTER_MAGIC_USES = 1500;
export const COUNTER_MAGIC = Object.freeze({
  '0.23': 1530,
  '1.83': 1200,
  '0.33': 1020,
  '0.36': 3030,
  '0.5': 250,
  '0.19': 1740,
  '0.18': 900,
  '0.15': 1020,
  '6.1': 1000,
  '0.7': 480,
  '10.7': 900,
  '1.41': 170,
  '9.-1': 1500,
  '0.40': 130,
  '0.37': 240,
  '0.17': 1040,
  '0.8': 380,
  '0.29': 1020,
  '0.28': 2290,
  '0.4': 330,
  '0.14': 470,
  '0.20': 1420,
  '0.31': 760,
  '0.25': 840,
  '0.64': 360,
  '1.82': 1020,
  '0.10': 50,
  '1.84': 1200,
  '1.85': 1200,
  '1.86': 1200,
  '1.87': 1200,
  '1.88': 1200,
  '1.89': 1200,
  '2.55': 4230,
  '0.35': 2140,
  '2.50': 1620,
});
/** The fields a shelf's piece is minted with, and its place on a caravan's shelf (caravanDoor.js WARE_KEY). */
const SHELF_FIELDS = new Set([
  'group',
  'templateIndex',
  'name',
  'value',
  'material',
  'variant',
  'dye',
  'flags',
  'message',
  'minDamage',
  'maxDamage',
  'maxCondition',
  'currentCondition',
  'potionRecipeKey',
  'worldTextureRecord',
  'stackCount',
  'magic',
  'enchantments',
  'water',
  'rriVariant',
  'weightInKg',
  '_lwWare',
]);
const PLATE = 0x0200;

/** The most of one stack of `it` a counter stocks: a weapon's only where it is ammunition. @param {any} it */
export const counterStackMost = (it) =>
  it?.group === 'Weapons' && !isAmmunition(it)
    ? 1
    : /** @type {Record<string, number>} */ (COUNTER_STACK_MOST[it?.group] ?? 1);

/** The rung of DFU's material table a combined roll lands on (FormulaHelper.RandomMaterial's walk). */
function materialRung(combined) {
  let left = combined;
  let rung = 0;
  while (rung < MATERIALS_BY_MODIFIER.length - 1 && MATERIALS_BY_MODIFIER[rung] < left)
    left -= MATERIALS_BY_MODIFIER[rung++];
  return rung;
}
/** The best metal a shelf's RandomMaterial gives at `level`, over every roll it can draw. A shelf's Daedric is Ebony
 *  (combat/enemyEquipment.js withoutDaedric), so where Daedric tops the roll the best is the rung under it the roll
 *  still reaches. @param {number} level */
export function metalMost(level) {
  const levelOffset = (level | 0) - 10;
  const levelLift = levelOffset * (levelOffset >= 0 ? 2 : 4);
  let most = 0;
  for (let roll = 0; roll < 256; roll++)
    most = Math.max(most, withoutDaedric(materialRung(Math.max(0, Math.min(256, levelLift + roll)))));
  return most;
}

/**
 * Why `it` is no piece a caravan's counter stocks for a character of `level`, or null where it is one.
 * @param {any} it @param {number} level @returns {string | null}
 */
export function counterRefusal(it, level) {
  if (!it || typeof it !== 'object' || Array.isArray(it)) return 'shape';
  if (!COUNTER_GROUPS.includes(it.group) || !Number.isSafeInteger(it.templateIndex)) return 'group';
  for (const k of Object.keys(it)) if (!SHELF_FIELDS.has(k) && !PIECE_FREE_FIELDS.has(k)) return 'field';
  const n = it.stackCount ?? 1;
  if (!Number.isSafeInteger(n) || n < 1 || n > counterStackMost(it)) return 'stack';
  const metal = metalMost(level);
  const mat = it.material ?? 0;
  if (it.group === 'Weapons' && !isAmmunition(it) && !(Number.isSafeInteger(mat) && mat >= 0 && mat <= metal))
    return 'metal';
  if (it.group === 'Armor' && !(mat === 0 || mat === 0x0100 || (mat >= PLATE && mat - PLATE <= metal))) return 'metal';
  const base =
    it.group === 'Weapons'
      ? createWeapon(it.templateIndex, mat, () => 0)
      : { group: it.group, templateIndex: it.templateIndex, material: mat, variant: it.variant ?? 0 };
  const made = mintCondition(setItemFields(base));
  for (const f of ['minDamage', 'maxDamage']) if (it[f] != null && it[f] !== made[f]) return 'mint';
  const magic = it.magic === true || it.enchantments != null;
  const uses = magic ? COUNTER_MAGIC_USES : made.maxCondition;
  if (uses != null && it.maxCondition !== uses) return 'mint';
  if (it.currentCondition != null && !(it.currentCondition >= 0 && it.currentCondition <= (uses ?? 0))) return 'mint';
  if (!Number.isFinite(it.value) || it.value < 0) return 'worth';
  if (magic) {
    const powers = Array.isArray(it.enchantments) && it.enchantments.length === 1 ? it.enchantments : null;
    const worth = powers
      ? /** @type {Record<string, number>} */ (COUNTER_MAGIC)[`${powers[0]?.type}.${powers[0]?.param}`]
      : undefined;
    return worth != null && it.magic === true && it.value === worth ? null : 'magic';
  }
  const worth = it.group === 'UselessItems1' ? COUNTER_POTION_WORTH : made.value;
  return it.value <= worth ? null : 'worth';
}
