// @ts-check
// The item templates a Stores material stands in a pack under. A module of its own, so the relay's homes can count a
// material in a save without the code that mints one.
import { material } from '../../net/nodeLaw.js';
import { FT, fishTemplate, fruitTemplate } from '../foraging/foragingLaw.js';
import { TEMPLATE as SURVIVAL_TEMPLATE } from '../survival/food.js';

/**
 * The template a food key withdraws as, with Climates & Calories (`survival`) on or off, or null for no food. A
 * butchered body gives Climates & Calories' Raw Meat either way. A Slaughterfish gives its Raw Fish while it is on,
 * else Foraging's Fish.
 * @param {string} key @param {boolean} survival @returns {number | null}
 */
export function foodTemplate(key, survival) {
  if (key === 'food:apple') return fruitTemplate('Apple', survival);
  if (key === 'food:orange') return fruitTemplate('Orange', survival);
  if (key === 'food:mushroom') return FT.Mushroom;
  if (key === 'food:egg') return FT.Egg;
  if (key === 'food:meat') return SURVIVAL_TEMPLATE.RawMeat;
  if (key === 'food:fish') return fishTemplate(survival);
  return null;
}

/**
 * Every template an item of material `key` may have: one, or two for a food that Climates & Calories makes its own.
 * None for a key that names no material.
 * @param {string} key @returns {number[]}
 */
export function materialTemplatesOf(key) {
  const row = /** @type {{ family: string, templateIndex?: number } | null} */ (material(key));
  if (!row) return [];
  const templates = row.family === 'food' ? [foodTemplate(key, true), foodTemplate(key, false)] : [row.templateIndex];
  return [...new Set(templates)].filter((template) => typeof template === 'number');
}
