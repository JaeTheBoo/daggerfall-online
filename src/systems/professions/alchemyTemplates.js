// @ts-check
// Alchemy's items as templates: the apparatus (700-715) and the new ingredients (720-813), in DFU's ItemTemplates.txt
// columns. The rows are the mixing tables' (net/mixTables.js MIX_APPARATUS, MIX_INGREDIENTS); this file only writes
// them. Registered at import: professions/profTemplates.js imports it, so the save, the item law and the account
// service know every row. Rarity 10 keeps them off shelves and out of loot piles until their sources are added.
import { registerCustomTemplates } from '../item/itemTemplates.js';
import { MIX_APPARATUS, MIX_INGREDIENTS } from '../../net/mixTables.js';

/** The first template of the new ingredients: every row from here on is Alchemy's own. */
export const ALCHEMY_INGREDIENT_FIRST = 720;

/**
 * A new ingredient's price in gold by its tier, 1 to 5: the median of DFU's own ingredients at that tier.
 * @type {readonly number[]}
 */
export const ALCHEMY_TIER_PRICE = Object.freeze([4, 16, 40, 200, 400]);
/**
 * A new ingredient's weight in kilograms by its tier, 1 to 5: the median of DFU's own ingredients at that tier.
 * @type {readonly number[]}
 */
export const ALCHEMY_TIER_WEIGHT = Object.freeze([0.25, 0.25, 0.25, 0.25, 0.5]);

/**
 * A picture's archive and record, frozen.
 * @param {number} archive @param {number} record
 * @returns {readonly [number, number]}
 */
const pictureAt = (archive, record) => /** @type {readonly [number, number]} */ (Object.freeze([archive, record]));

/**
 * Each apparatus kind's picture. The Alembic, Retort and Calcinator are Daggerfall's own: its flask on a burner, its
 * flask with a bent neck, its covered pot. Daggerfall has no mortar, so the Mortar and Pestle stands on archive 700,
 * which exists only as its found picture (systems/professions/alchemyArt.js).
 * @type {Readonly<Record<string, readonly [number, number]>>}
 */
export const APPARATUS_ICONS = Object.freeze({
  mortar: pictureAt(700, 0),
  alembic: pictureAt(208, 2),
  retort: pictureAt(253, 41),
  calcinator: pictureAt(205, 41),
});

/**
 * A new ingredient's picture: an archive of its template's own number, which exists only as its found picture.
 * @param {number} template
 * @returns {readonly [number, number]}
 */
export const alchemyIngredientIcon = (template) => pictureAt(template, 0);

/**
 * One row in DFU's columns, with the fields every Alchemy item shares.
 * @param {{ index: number, name: string, baseWeight: number, basePrice: number, icon: readonly [number, number],
 *   ingredient: boolean }} item
 */
const rowOf = ({ index, name, baseWeight, basePrice, icon, ingredient }) =>
  Object.freeze({
    index,
    name,
    baseWeight,
    hitPoints: 50,
    capacityOrTarget: 0,
    basePrice,
    enchantmentPoints: 0,
    rarity: 10,
    variants: 0,
    drawOrderOrEffect: 0,
    isBluntWeapon: false,
    isLiquid: false,
    isOneHanded: false,
    isIngredient: ingredient,
    worldTextureArchive: icon[0],
    worldTextureRecord: icon[1],
    playerTextureArchive: 0,
    playerTextureRecord: 0,
    stackable: ingredient,
  });

/** The sixteen apparatus: one to a slot, as a tool is, at the design's price and weight. */
export const APPARATUS_TEMPLATE_ROWS = Object.freeze(
  MIX_APPARATUS.map((tool) =>
    rowOf({
      index: tool.template,
      name: tool.name,
      baseWeight: tool.weight,
      basePrice: tool.price,
      icon: APPARATUS_ICONS[tool.kind],
      ingredient: false,
    }),
  ),
);
registerCustomTemplates(APPARATUS_TEMPLATE_ROWS);

/** The new ingredients: DFU's ingredient flag, so they stack, draw their own picture and sit on the Ingredients page. */
export const INGREDIENT_TEMPLATE_ROWS = Object.freeze(
  MIX_INGREDIENTS.filter((g) => g.template >= ALCHEMY_INGREDIENT_FIRST).map((g) =>
    rowOf({
      index: g.template,
      name: g.name,
      baseWeight: ALCHEMY_TIER_WEIGHT[g.tier - 1],
      basePrice: ALCHEMY_TIER_PRICE[g.tier - 1],
      icon: alchemyIngredientIcon(g.template),
      ingredient: true,
    }),
  ),
);
registerCustomTemplates(INGREDIENT_TEMPLATE_ROWS);
