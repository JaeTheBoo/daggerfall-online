// @ts-check
// The fists' and the kicks' armour in first person. The forge draws each armour set's gauntlets over the punching arm
// and its boots over the kicking leg (tools/sprite-forge/fparmour.py): WEAPON10.CIF's frames again, named for the set
// (`_Daedric`, `_Chain`). A punch wears the gauntlets' set, a kick the boots'; with none worn, the frames as they were.
// The forge polishes plate and mail in each set's own colours, never the metal band's grey, so no dye touches them.

import { EQUIP_SLOTS } from '../systems/equip.js';
import { isChain, isLeather, plateMetal } from '../systems/armorMaterials.js';
import { MATERIAL_NAMES } from '../systems/item/itemInfo.js';

/** WEAPON10.CIF's kicks (StrikeDown, StrikeLeft, StrikeUp); every other record is a punch. */
export const KICK_RECORDS = Object.freeze([1, 3, 6]);
/** The item templates whose sets the fists and the kicks show. */
export const GAUNTLETS_TEMPLATE = 103;
export const BOOTS_TEMPLATE = 108;

/**
 * A worn piece's set as the forge names its frames: its plate metal's name, `Leather` or `Chain`; null for no piece, a
 * piece of another template, or a material past the forge's sets.
 * @param {any} item @param {number} template
 * @returns {string | null}
 */
export function armourSetOf(item, template) {
  if (!item || item.templateIndex !== template) return null;
  const material = item.material ?? 0;
  if (isLeather(material)) return 'Leather';
  if (isChain(material)) return 'Chain';
  const metal = plateMetal(material);
  return metal == null ? null : MATERIAL_NAMES[metal] ?? null;
}

/**
 * The sets the fists and the kicks wear, read from an equip table's slots without changing it.
 * @param {any} slots
 * @returns {{ hand: string | null, foot: string | null, handMaterial: number | null, footMaterial: number | null }}
 */
export function fistArmourOf(slots) {
  const gloves = slots?.[EQUIP_SLOTS.Gloves] ?? null, feet = slots?.[EQUIP_SLOTS.Feet] ?? null;
  const hand = armourSetOf(gloves, GAUNTLETS_TEMPLATE), foot = armourSetOf(feet, BOOTS_TEMPLATE);
  return { hand, foot, handMaterial: hand ? gloves.material ?? 0 : null, footMaterial: foot ? feet.material ?? 0 : null };
}

/** What an atlas of the fists is cached by: the sets they wear. @param {ReturnType<typeof fistArmourOf>} armour */
export const fistArmourKey = (armour) => `${armour.hand ?? ''}/${armour.foot ?? ''}`;

/**
 * The set a record of the fists wears and the dye it takes, or null to keep the atlas's own. Every set is drawn in its
 * own colours, so none takes a dye: a leather set's linen sleeve stays as the forge drew it.
 * @param {ReturnType<typeof fistArmourOf>} armour @param {number} record
 * @returns {{ set: string, dye: number | null } | null}
 */
export function fistRecordLook(armour, record) {
  const set = KICK_RECORDS.includes(record) ? armour.foot : armour.hand;
  return set ? { set, dye: null } : null;
}
