// @ts-check
// ItemBuilder.RandomizeArmorVariant (:813-844): the style a shop's or a Create Item's armour is minted in. Its long
// account is shopStock.js's, which re-exports it; a leaf, so a conjured piece is minted without the shop.
import { isLeather, isPlate } from '../armorMaterials.js';
import { ITEM_TEMPLATES } from './itemTemplates.js';

/** A variant of armour template `templateIndex` in `material`, drawn on `rolls`. @param {number} templateIndex
 *  @param {number} material @param {() => number} [rolls] */
export function randomizeArmorVariant(templateIndex, material, rolls = Math.random) {
  const range = (/** @type {number} */ lo, /** @type {number} */ hi) => lo + Math.floor(rolls() * (hi - lo)); // UnityEngine.Random.Range(int, int)
  if (templateIndex === 102 && isPlate(material)) return range(1, 4); // Cuirass
  if (templateIndex === 104) {
    // Greaves
    if (isLeather(material)) return range(0, 2);
    if (isPlate(material)) return range(2, 6);
    return 0;
  }
  if ((templateIndex === 105 || templateIndex === 106) && isPlate(material)) return range(1, 4); // Pauldrons
  if (templateIndex === 108 && isPlate(material)) return range(1, 3); // Boots
  if (templateIndex === 107) return range(0, ITEM_TEMPLATES[107]?.variants ?? 0); // Helm
  return 0;
}
