// @ts-check
// What worn armour adds to the magicka of a player's own spells. A piece adds by its kind, never by its metal: leather
// and Brigandine nothing, chain and Mail half of plate. The Unburdened affix takes part of what the armour adds off
// again, and never all of it, so plate is never as cheap to cast in as leather. Only the magicka changes: a cast is as
// fast as before. A fight with a player has numbers of its own (pvpArmourCasting.js), and the two are never added
// together. A departure: Daggerfall Unity's armour does nothing to a spell's cost. A leaf: the loot's cost rule
// (systems/loot/lootPowers.js) reads it on the page and on the game server, so both ask one price.
import { MATERIAL_FAMILY, familyOfNative, isShieldTemplate } from '../systems/armorMaterials.js';
import { rriNativeMaterialValue } from '../systems/roleplayRealismItems/rriItems.js';

/** Per cent that one worn piece of body armour adds to a spell's magicka, by its family. */
export const SPELL_COST_A_PIECE = Object.freeze({
  [MATERIAL_FAMILY.Leather]: 0,
  [MATERIAL_FAMILY.Chain]: 1.5,
  [MATERIAL_FAMILY.Plate]: 3,
});
/** The most, per cent, that all the Unburdened a player wears takes off what the armour adds. */
export const UNBURDENED_MOST = 75;

/**
 * The family of a piece of body armour (MATERIAL_FAMILY), or null for a shield and for anything that is not armour.
 * @param {any} item @returns {number | null}
 */
export const bodyArmourFamily = (item) =>
  item?.group === 'Armor' && !isShieldTemplate(item.templateIndex)
    ? familyOfNative(rriNativeMaterialValue(item))
    : null;

/** The per cent that wearing this piece adds to a spell's magicka, before Unburdened. @param {any} item @returns {number} */
export const pieceSpellCost = (item) => SPELL_COST_A_PIECE[bodyArmourFamily(item) ?? MATERIAL_FAMILY.Leather];

/**
 * The per cent that everything worn adds to a spell's magicka.
 * @param {readonly any[]} worn the equip table's pieces, its empty places among them
 * @param {number} [unburdened] the Unburdened worn, summed, in per cent
 * @returns {number}
 */
export function armourSpellCost(worn, unburdened = 0) {
  const added = worn.reduce((sum, item) => sum + pieceSpellCost(item), 0);
  return (added * (100 - Math.min(UNBURDENED_MOST, unburdened))) / 100;
}
