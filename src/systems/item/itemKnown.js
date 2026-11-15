// @ts-check
// Whether a piece is known: one with no enchantment always is, an enchanted one once identified. The trade window's
// rule (tradeModes.js, which re-exports it); a leaf, so the character's home reads it without the trade window.
import { isEnchanted } from '../inventory.js';

/** Whether `item` is identified, as the trade window's Identify mode reads it. @param {any} item */
export const itemIsIdentified = (item) => !isEnchanted(item) || item?.isIdentified === true;
