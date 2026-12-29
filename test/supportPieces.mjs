// @ts-check
// Players who wear the affixes that add no damage (src/systems/loot/supportAffixes.js), for the tests: one Rare ring or
// amulet for each list of affixes, put on through the equip table's own door. What an affix does never asks which gear it
// is on, so one kind of gear serves every kind here.
import { equipItem } from '../src/systems/equip.js';
import { mintCondition } from '../src/systems/item/itemTemplates.js';

/** The jewellery that is worn two at a time: amulets, bracelets, marks and rings. */
const TEMPLATES = Object.freeze([133, 134, 135, 138]);

/** One affix, as a piece holds it. @param {string} id @param {number} value @param {string} [param] */
export const affix = (id, value, param) => (param ? { id, param, value } : { id, value });

/** A Rare, identified piece of jewellery with `affixes`. @param {any[]} affixes @param {number} [templateIndex] */
export const supportPiece = (affixes, templateIndex = TEMPLATES[0]) =>
  mintCondition({ group: 'Jewellery', templateIndex, flags: 0, rarity: 'rare', isIdentified: true, affixes });

/** Puts one piece on `entity` for each list of affixes, and answers the pieces. @param {any} entity @param {...any[]} lists */
export function wearSupport(entity, ...lists) {
  return lists.map((affixes, index) => {
    const piece = supportPiece(affixes, TEMPLATES[Math.floor(index / 2) % TEMPLATES.length]);
    entity.items.push(piece);
    equipItem(entity, piece);
    return piece;
  });
}
