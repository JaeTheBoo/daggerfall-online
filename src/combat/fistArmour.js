// @ts-check
// The fists' and the kicks' armour in first person. The forge draws each armour set's gauntlets over the punching arm
// and its boots over the kicking leg (tools/sprite-forge/fparmour.py): WEAPON10.CIF's frames again, named for the set
// (`_Daedric`, `_Chain`). A punch wears the gauntlets' set, a kick the boots'; with none worn, the frames as they were.
// The forge draws plate and mail grey, so each record is dyed as the paper doll dyes the piece it shows.

import { EQUIP_SLOTS } from '../systems/equip.js';
import { isChain, isLeather, plateMetal } from '../systems/armorMaterials.js';
import { armorDyeColor } from '../systems/item/itemDye.js';
import { MATERIAL_NAMES } from '../systems/item/itemInfo.js';
import { GAUNTLETS_TEMPLATE } from './technique/techniqueRoster.js';
import { GUILD_SETS } from '../systems/guildSets.js';

/** Each guild's set by its name in any case, as the forge names its frames. */
const GUILD_OF = new Map(GUILD_SETS.map((set) => [set.toLowerCase(), set]));

/** WEAPON10.CIF's kicks (StrikeDown, StrikeLeft, StrikeUp); every other record is a punch. */
export const KICK_RECORDS = Object.freeze([1, 3, 6]);
/** The item templates whose sets the fists and the kicks show (the gauntlets' the technique roster's own). */
export { GAUNTLETS_TEMPLATE };
export const BOOTS_TEMPLATE = 108;

/**
 * A worn piece's set as the forge names its frames: a guild's own (`set`), its plate metal's name, `Leather` or
 * `Chain`; null for no piece, a piece of another template, or a material past the forge's sets.
 * @param {any} item @param {number} template
 * @returns {string | null}
 */
export function armourSetOf(item, template) {
  if (!item || item.templateIndex !== template) return null;
  const guild = item.set != null ? GUILD_OF.get(String(item.set).toLowerCase()) : null;
  if (guild) return guild;   // a guild's own set, as third person draws it (forgeWardrobe.js armourSet)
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

/** The sets drawn in their own colours: a guild's is its own, leather and chain have no metal to dye, and the band is
 *  steel's already (the first-person weapon leaves steel undyed for the same reason). Their dye, Unchanged, would read
 *  as silver's. */
const UNDYED = new Set(['Leather', 'Chain', 'Steel', ...GUILD_SETS]);

/**
 * The set a record of the fists wears and the dye its metal takes (null: none), or null to keep the atlas's own.
 * @param {ReturnType<typeof fistArmourOf>} armour @param {number} record
 * @returns {{ set: string, dye: number | null } | null}
 */
export function fistRecordLook(armour, record) {
  const kick = KICK_RECORDS.includes(record);
  const set = kick ? armour.foot : armour.hand;
  if (!set) return null;
  return { set, dye: UNDYED.has(set) ? null : armorDyeColor(kick ? armour.footMaterial : armour.handMaterial) };
}
