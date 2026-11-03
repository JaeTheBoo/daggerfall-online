// The Armory's law: what a form made of a material is. Each axis of a material maps onto a span Daggerfall's own
// metals reach - edge -1..+6, plate guard 7..21, weight x0.5..x1.25, condition x1..x8, enchantment -25%..+200% - so a
// piece is never past the ceiling those set (POWER-CEILING). Light and mail guards are the plate span's lower rungs.
import { ARMORY_FORMS, armoryForm, armoryFormByTemplate, formReady } from './armoryForms.js';
import { ARMORY_MATERIALS, armoryMaterial, armoryMaterialByCode } from './armoryMaterials.js';
import { WEAPON_CONDITION_POOL } from '../../characters/weapons.js';

/** Armour value by might, a row a construction: light from leather's 3, mail from chain's 6, plate on
 *  Daggerfall's own plate ladder. */
export const GUARD = Object.freeze({
  light: Object.freeze([3, 4, 5, 6, 7, 8, 9, 10]),
  mail: Object.freeze([6, 7, 8, 10, 11, 12, 14, 15]),
  plate: Object.freeze([7, 9, 11, 13, 15, 17, 19, 21]),
});
/** Weight multiplier by lightness: Daggerfall's heaviest metal's x1.25 down to its lightest's x0.5. */
export const LIGHTNESS_WEIGHT = Object.freeze([1.25, 1.125, 1, 0.875, 0.75, 0.6875, 0.625, 0.5]);
/** Enchantment power multiplier by arcana: Daggerfall's own eight steps, Iron's -25% to Daedric's +200%. */
export const ARCANA_ENCHANT = Object.freeze([-0.25, 0, 0.25, 0.5, 0.75, 1, 1.5, 2]);
/** Worth multiplier by tier, tier 1 first: inside Daggerfall's x1 (Iron) to x512 (Daedric). */
export const TIER_WORTH = Object.freeze([1, 2, 4, 12, 32, 128, 512]);

/** Whether a form may be made of a material. */
export function canMake(/** @type {any} */ form, /** @type {any} */ material) {
  return !!form && !!material && material.makes.includes(form.family);
}

/** The art key every view looks a piece's picture up by: `<form>.<material>`, e.g. `longsword.ebony`. */
export const artKey = (/** @type {any} */ form, /** @type {any} */ material) => `${form.id}.${material.id}`;

/** The piece's name as the player reads it: the material, then the form. */
export const pieceName = (/** @type {any} */ form, /** @type {any} */ material) => `${material.name} ${form.name}`;

/** A form's weight times its material's, to the nearest quarter kilogram and never under one quarter: Daggerfall
 *  counts weight in quarters too, but rounds a half to even, and this rounds it up. */
const weighed = (/** @type {number} */ kg, /** @type {number} */ mult) =>
  Math.max(1, Math.round(Math.round(kg * 4) * mult)) / 4;

/**
 * What a form made of a material is: its numbers, name and art key, or null when the form cannot be made of it.
 * A weapon's damage is the form's span, and its material's edge adds to each blow and its to-hit, as Daggerfall's
 * metal modifier does. A shield's guard is the form's alone, as Daggerfall's is.
 */
export function armoryPiece(/** @type {any} */ form, /** @type {any} */ material) {
  if (!canMake(form, material)) return null;
  const p = material.points;
  const base = {
    form: form.id,
    material: material.id,
    templateIndex: form.templateIndex,
    code: material.code,
    group: form.group,
    name: pieceName(form, material),
    key: artKey(form, material),
    ready: formReady(form),
    weightKg: weighed(form.weightKg, LIGHTNESS_WEIGHT[p.lightness]),
    value: form.price * 3 * TIER_WORTH[material.tier - 1],
    enchantMultiplier: ARCANA_ENCHANT[p.arcana],
    enchantPoints: form.enchantPoints,
    strike: material.strike,
    bane: material.bane,
  };
  const condition = (/** @type {number} */ pool) => pool * (1 + p.durability);
  if (form.group === 'Weapons') {
    const edge = p.might - 1;
    return Object.freeze({
      ...base,
      skill: form.skill,
      hands: form.hands,
      swing: form.swing,
      minDamage: form.minDamage,
      maxDamage: form.maxDamage,
      edge,
      toHit: edge * 10,
      maxCondition: condition(WEAPON_CONDITION_POOL),
    });
  }
  return Object.freeze({
    ...base,
    slot: form.slot,
    construction: form.family,
    armorValue: form.family === 'shield' ? form.shieldGuard : GUARD[form.family][p.might],
    maxCondition: condition(form.hitPoints),
  });
}

/** A piece by its template and material code, as an item carries them; null for anything else. */
export function armoryPieceOf(/** @type {number} */ templateIndex, /** @type {number} */ code) {
  return armoryPiece(armoryFormByTemplate(templateIndex), armoryMaterialByCode(code));
}

/** A piece by its form and material ids. */
export function armoryPieceById(/** @type {string} */ formId, /** @type {string} */ materialId) {
  return armoryPiece(armoryForm(formId), armoryMaterial(materialId));
}

/** Every piece the catalog holds, form by form, material by material. */
export function armoryPieces() {
  return ARMORY_FORMS.flatMap((f) => ARMORY_MATERIALS.map((m) => armoryPiece(f, m)).filter((x) => x !== null));
}
