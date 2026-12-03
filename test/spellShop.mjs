// A spell shop for the tests of a sale: the price as the host wires it (worldModes guildServiceSpellbook) and the
// stock the page loads, so the price a book window shows is the one the realm's spellBuy act charges.
import { setSpellRecordsByIndex } from '../src/systems/loot/loot.js';
import { offerCastCost, shopSkills, shopMinutes } from '../src/systems/spell/spellPrices.js';

/** The host's three price deps for `entity`: the shop's cast cost, the haggler's skills and the calendar. @param {any} entity */
export const shopPriceDeps = (entity) => ({
  offerCost: (/** @type {any} */ sp) => offerCastCost(sp, entity),
  skills: () => shopSkills(entity),
  classicMinutes: shopMinutes,
});

/** An effect as SPELLS.STD gives one, every setting a number. @param {number} type @param {number} subType @param {object} [over] */
export const stockEffect = (type, subType, over = {}) => ({
  type, subType,
  durationBase: 1, durationMod: 0, durationPerLevel: 1,
  chanceBase: 0, chanceMod: 0, chancePerLevel: 1,
  magnitudeBaseLow: 2, magnitudeBaseHigh: 8, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
  ...over,
});
const EMPTY = Object.freeze({ type: -1, subType: -1 });

/** A stock record: Damage Health by default, its other two slots empty. @param {string} name @param {number} index @param {object} [over] */
export const stockSpell = (name, index, over = {}) => ({
  name, index, icon: 3, element: 0, rangeType: 2, cost: 0,
  effects: [stockEffect(4, 0), { ...EMPTY }, { ...EMPTY }],
  ...over,
});

/** `spells` loaded as the stock records, by their index; answers the unload. @param {any[]} spells */
export function stockOf(spells) {
  setSpellRecordsByIndex(new Map(spells.map((s) => [s.index, s])));
  return () => setSpellRecordsByIndex(null);
}

/** Every answer already given has been read: a realm act answers through a promise, even with no home. */
export const settled = () => new Promise((resolve) => setImmediate(resolve));
