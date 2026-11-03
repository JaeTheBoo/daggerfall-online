// Daggerfall's weapons and armour as the Armory's pieces: each classic piece, and each of Roleplay & Realism's, by
// its template and material, to the nearest form and material. The owner's call is that every owned piece converts;
// this is the map that conversion reads. Arrows and the game's own weapons (the guns, the Hand Wraps) are not
// Daggerfall's catalog and do not convert.
import { ARMOR_FORMS } from './armoryForms.js';
import { DAGGERFALL_METALS } from './armoryMaterials.js';

/** Daggerfall's weapon templates, and Roleplay & Realism's two, to forms. Daggerfall's one-handed Battle Axe is the
 *  War Axe here and its two-handed War Axe the Battle Axe, so each name says its size. */
export const WEAPON_FROM = Object.freeze({
  113: 'dagger',
  114: 'dagger',
  115: 'staff',
  116: 'shortsword',
  117: 'shortsword',
  118: 'arming-sword',
  119: 'sabre',
  120: 'longsword',
  121: 'katana',
  122: 'greatsword',
  123: 'greatsword',
  124: 'mace',
  125: 'flail',
  126: 'warhammer',
  127: 'war-axe',
  128: 'battle-axe',
  129: 'short-bow',
  130: 'long-bow',
  513: 'hand-axe',
  514: 'flail',
});

/** Each armour template's slot, and which Roleplay & Realism set it is in. */
const ARMOR_FROM = Object.freeze({
  102: ['ChestArmor', 'classic'],
  103: ['Gloves', 'classic'],
  104: ['LegsArmor', 'classic'],
  105: ['LeftArm', 'classic'],
  106: ['RightArm', 'classic'],
  107: ['Head', 'classic'],
  108: ['Feet', 'classic'],
  515: ['ChestArmor', 'chain'],
  516: ['LegsArmor', 'chain'],
  517: ['LeftArm', 'chain'],
  518: ['RightArm', 'chain'],
  519: ['Feet', 'chain'],
  520: ['ChestArmor', 'light'],
  521: ['LegsArmor', 'light'],
  522: ['Head', 'light'],
  523: ['Feet', 'light'],
  524: ['Gloves', 'light'],
  525: ['LeftArm', 'light'],
  526: ['RightArm', 'light'],
});
export const SHIELD_FROM = Object.freeze({ 109: 'buckler', 110: 'round-shield', 111: 'kite-shield', 112: 'tower-shield' });

const LEATHER = 0x0000;
const CHAIN = new Set([0x0100, 0x0103]);
const PLATE_FIRST = 0x0200;

const formAt = new Map(ARMOR_FORMS.filter((f) => f.slot !== 'LeftHand').map((f) => [`${f.family}:${f.slot}`, f.id]));

/** Daggerfall's weapon metal, 0 Iron .. 9 Daedric, as a material id. A piece minted with none reads as Iron, as
 *  Daggerfall's zero default does; anything past Daedric does not convert. */
function metalOf(/** @type {unknown} */ m) {
  if (m == null) return DAGGERFALL_METALS[0];
  return Number.isInteger(m) ? (DAGGERFALL_METALS[/** @type {number} */ (m)] ?? null) : null;
}

/** A classic armour material as [construction, material id], for the set the piece is in. Roleplay & Realism names
 *  a plate metal on its chain set "Mail" and on its light set "Brigandine", and chain on its light set "Fur". */
function armorMaterialOf(/** @type {unknown} */ m, /** @type {string} */ set) {
  const v = m == null ? LEATHER : m;
  if (!Number.isInteger(v)) return null;
  const n = /** @type {number} */ (v);
  if (n === LEATHER) return ['light', 'leather'];
  if (CHAIN.has(n)) return set === 'light' ? ['light', 'fur'] : ['mail', 'steel'];
  const metal = n >= PLATE_FIRST ? (DAGGERFALL_METALS[n - PLATE_FIRST] ?? null) : null;
  if (!metal) return null;
  return [set === 'classic' ? 'plate' : 'mail', metal];
}

/**
 * The Armory piece a Daggerfall piece converts to, as `{ form, material }` ids, or null for a template outside
 * Daggerfall's weapons and armour or a material no Daggerfall piece carries.
 */
export function fromDaggerfall(/** @type {number} */ templateIndex, /** @type {unknown} */ material) {
  const weaponForm = WEAPON_FROM[/** @type {keyof typeof WEAPON_FROM} */ (templateIndex)];
  if (weaponForm) {
    const metal = metalOf(material);
    return metal ? { form: weaponForm, material: metal } : null;
  }
  const shield = SHIELD_FROM[/** @type {keyof typeof SHIELD_FROM} */ (templateIndex)];
  if (shield) {
    const made = armorMaterialOf(material, 'classic');
    return made ? { form: shield, material: made[1] } : null;
  }
  const at = ARMOR_FROM[/** @type {keyof typeof ARMOR_FROM} */ (templateIndex)];
  if (!at) return null;
  const made = armorMaterialOf(material, at[1]);
  const form = made ? formAt.get(`${made[0]}:${at[0]}`) : null;
  return made && form ? { form, material: made[1] } : null;
}
