// @ts-check
// What a character wears, as the forge's layers (tools/sprite-forge/clothes.py, armour.py): each clothing template and
// its variant the garment it is drawn as, each piece of armour its set's piece, and the rules where they meet. A helm
// lays a hood down and paints the face under it as Daggerfall paints its helmed faces. A raised hood paints it in its
// own deeper shade. Armour lays a cloak, a robe or a skirt over it, not over the body. A cloak over a skirt to the
// ankles hangs clear of it. Armour with no clothing under it has the set's padding under it. A garment takes its
// item's dye; a set's metal its material's.

import { EQUIP_SLOTS } from '../equip.js';
import { isChain, isLeather, plateMetal } from '../armorMaterials.js';
import { MATERIAL_NAMES } from '../item/itemInfo.js';
import { DYE_COLORS } from '../../characters/dyes.js';
import { GUILD_SETS } from '../guildSets.js';
import { forgeBowDye, forgeBowLayerOf } from './forgeBows.js';
import { forgeStaffDye, forgeStaffLayerOf } from './forgeStaffs.js';
import { THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE } from '../../characters/thunderlockIds.js';
import { CROSSBOW_TEMPLATE } from '../../characters/crossbowIds.js';
import { forgeCrossbowLayerOf } from './forgeCrossbows.js';

/** The armour templates and the piece each is drawn as. Both pauldrons are one piece, worn as either is. */
export const ARMOUR_PIECE = Object.freeze({ 102: 'cuirass', 103: 'gauntlets', 104: 'greaves', 105: 'pauldrons',
  106: 'pauldrons', 107: 'helm', 108: 'boots' });

const SHORT = ['shirt_short_deep', 'shirt_short_long_hem', 'shirt_short_deep vest', 'shirt_short_long_hem vest',
  'shirt_short_v'];
const SHORT_BELTED = ['shirt_short_v belt', 'shirt_short_v belt', 'shirt_short_v vest belt',
  'shirt_short_v vest belt', 'shirt_short_v waist_sash', 'shirt_short_v waist_sash', 'shirt_short_v vest waist_sash',
  'shirt_short_v vest waist_sash'];
const LONG = ['shirt_long_deep', 'shirt_long_long_hem', 'shirt_long_deep vest', 'shirt_long_long_hem vest',
  'shirt_long_v'];
const LONG_BELTED = ['shirt_long_v belt', 'shirt_long_v belt', 'shirt_long_v vest belt', 'shirt_long_v vest belt'];
const CLOSED_SHORT = ['shirt_short_round', 'shirt_short_round', 'shirt_short_round vest', 'shirt_short_round vest'];
const CLOSED_SHORT_BELTED = ['shirt_short_round belt', 'shirt_short_round belt', 'shirt_short_round vest belt',
  'shirt_short_round vest belt', 'shirt_short_round waist_sash', 'shirt_short_round waist_sash',
  'shirt_short_round vest waist_sash', 'shirt_short_round vest waist_sash'];
const CLOSED_LONG = ['shirt_long_round', 'shirt_long_round', 'shirt_long_round vest', 'shirt_long_round vest'];
const CLOSED_LONG_BELTED = ['shirt_long_round belt', 'shirt_long_round waist_sash', 'shirt_long_round vest belt',
  'shirt_long_round vest waist_sash'];
// a variant's record is the one after the cloak's inside (paperdollArt.js resolvePaperdollRecord): Daggerfall's hooded
// ones are its second, third and sixth (TEXTURE.239-242 records 23, 24, 27, each with a hair mask)
const CASUAL_CLOAK = ['casual_cloak', 'casual_cloak_hooded', 'casual_cloak_hooded', 'casual_cloak_short',
  'casual_cloak_short', 'casual_cloak_hooded'];

/** Each clothing template's garments by its variant (a variant past the list takes the list's own in turn): each a
 *  space-separated list of the forge's garments, laid together. Men's then women's (itemTemplates.json). */
export const GARMENTS_OF_TEMPLATE = Object.freeze({
  141: ['straps', 'straps_disc', 'straps_cross', 'straps'], 142: ['armbands'], 143: ['kimono'],
  144: ['fancy_armbands'], 145: ['sash'], 146: ['eodoric'], 147: ['shoes'], 148: ['tall_boots'],
  149: ['boots', 'boots_laced', 'boots'], 150: ['sandals'], 151: ['casual_pants'], 152: ['breeches'],
  153: ['short_skirt'], 154: CASUAL_CLOAK, 155: ['formal_cloak', 'formal_cloak_hooded'], 156: ['khajiit_suit'],
  157: ['dwynnen_surcoat'], 158: ['short_tunic'], 159: ['formal_tunic'], 160: ['toga'], 161: ['reversible_tunic'],
  162: ['loincloth', 'loincloth_long', 'loincloth'], 163: ['plain_robes_hooded', 'plain_robes'],
  164: ['priest_robes'], 165: SHORT, 166: SHORT_BELTED, 167: LONG, 168: LONG_BELTED, 169: CLOSED_SHORT,
  170: CLOSED_SHORT_BELTED, 171: CLOSED_LONG, 172: CLOSED_LONG_BELTED, 173: ['open_tunic'], 174: ['wrap'],
  175: ['long_skirt', 'long_skirt_slit'], 176: ['anticlere_surcoat'], 177: ['challenger_straps'],
  178: ['shirt_short_round belt'], 179: ['shirt_long_round belt'], 180: ['vest'], 181: ['champion_straps'],
  182: ['brassiere'], 183: ['formal_brassiere'], 184: ['peasant_blouse'], 185: ['eodoric'], 186: ['shoes'],
  187: ['tall_boots'], 188: ['boots', 'boots_laced', 'boots'], 189: ['sandals'], 190: ['casual_pants'],
  191: CASUAL_CLOAK, 192: ['formal_cloak', 'formal_cloak_hooded'], 193: ['khajiit_suit'], 194: ['formal_eodoric'],
  195: ['evening_gown'], 196: ['day_gown'], 197: ['casual_dress'], 198: ['strapless_dress'],
  199: ['loincloth', 'loincloth_long', 'loincloth'], 200: ['plain_robes', 'plain_robes_hooded'],
  201: ['priestess_robes'], 202: SHORT, 203: SHORT_BELTED, 204: LONG, 205: LONG_BELTED, 206: CLOSED_SHORT,
  207: CLOSED_SHORT_BELTED, 208: CLOSED_LONG, 209: CLOSED_LONG_BELTED, 210: ['open_tunic'], 211: ['wrap'],
  212: ['long_skirt', 'long_skirt_slit'], 213: ['tights'], 214: ['shirt_short_round belt'],
  215: ['shirt_long_round belt'], 216: ['vest'],
});

/** The garments whose skirt falls to the ankles: a cloak worn with one hangs clear of it (`<cloak>_skirted`). */
export const FULL_SKIRT = new Set(['evening_gown', 'day_gown', 'casual_dress', 'strapless_dress', 'long_skirt',
  'long_skirt_slit', 'formal_eodoric', 'plain_robes', 'plain_robes_hooded', 'priest_robes', 'priestess_robes']);

/** A hooded garment and what it is under a helm: its hood down. */
export const HOOD_DOWN = Object.freeze({ casual_cloak_hooded: 'casual_cloak', formal_cloak_hooded: 'formal_cloak',
  plain_robes_hooded: 'plain_robes' });

/** Each weapon template's place on the body while it is not in the hand (tools/sprite-forge/sheaths.py): a dagger, a
 *  sword or a Pistolet at the hip across from its hand, a great sword, an axe, a staff, a bow, the Thunderlock or a
 *  crossbow on the back. Maces, flails and hammers have none. */
export const SHEATH_OF_TEMPLATE = Object.freeze({ 113: 'dagger', 114: 'dagger', 115: 'staff', 116: 'sword', 117: 'sword',
  118: 'sword', 119: 'sword', 120: 'sword', 121: 'sword', 122: 'greatsword', 123: 'greatsword', 127: 'axe', 128: 'axe',
  129: 'bow', 130: 'bow', [THUNDERLOCK_TEMPLATE]: 'thunderlock', [PISTOLET_TEMPLATE]: 'pistolet',
  [CROSSBOW_TEMPLATE]: 'crossbow' });

/** The kinds the left hand's weapon is worn as: a blade or a Pistolet at the right hip, a crossbow on the back. */
const LEFT_WORN = new Set(['dagger', 'sword', 'pistolet', 'crossbow']);

/**
 * The layers a hand's weapon is worn as: a sword or a dagger sheathed or its sheath empty while drawn (`<state>_dagger_
 * <metal>`); a Pistolet holstered or its holster empty; an axe, a staff, the Thunderlock or a crossbow on the back while
 * sheathed; a bow too, and its quiver drawn or not. A gun keeps its finish (`_gilded`); the left hand's (`left`) blade
 * or Pistolet is at the right hip (`_l`). Only layers drawn.
 * @param {any} weapon @param {boolean} drawnOut @param {Record<string, string[]>} drawn the body's layers
 * @param {boolean} [left] @returns {string[]}
 */
export function sheathOf(weapon, drawnOut, drawn, left = false) {
  const kind = SHEATH_OF_TEMPLATE[weapon?.templateIndex];
  if (left && !LEFT_WORN.has(kind)) return [];
  const metal = (MATERIAL_NAMES[weapon?.material ?? 0] ?? '').toLowerCase();
  const state = drawnOut ? 'scabbard' : 'sheath';
  const hand = left ? '_l' : '', finish = weapon?.rarity === 'gilded' ? '_gilded' : '';
  let layers = [];
  if (kind === 'bow') layers = [drawnOut ? null : `sheath_${forgeBowLayerOf(weapon)}`, 'quiver'];
  else if (kind === 'staff') layers = [drawnOut ? null : `sheath_${forgeStaffLayerOf(weapon)}`];
  else if (kind === 'axe') layers = [drawnOut ? null : 'sheath_axe'];
  else if (kind === 'thunderlock') layers = [drawnOut ? null : `sheath_thunderlock${finish}`];
  else if (kind === 'crossbow') layers = [drawnOut ? null : `sheath_${forgeCrossbowLayerOf(weapon)}`];   // either hand's
  else if (kind === 'pistolet') layers = [drawnOut ? `scabbard_pistolet${hand}` : `sheath_pistolet${finish}${hand}`];
  else if (kind === 'dagger') layers = [`${state}_dagger_${metal}${hand}`];
  else if (kind) layers = [`${state}_${kind}${hand}`];
  return layers.filter((layer) => layer && drawn[layer]);
}

/** The slots a character's clothing and armour are worn in. */
const WORN = [EQUIP_SLOTS.Head, EQUIP_SLOTS.Cloak1, EQUIP_SLOTS.Cloak2, EQUIP_SLOTS.ChestClothes,
  EQUIP_SLOTS.ChestArmor, EQUIP_SLOTS.LegsClothes, EQUIP_SLOTS.LegsArmor, EQUIP_SLOTS.Feet, EQUIP_SLOTS.Gloves,
  EQUIP_SLOTS.RightArm, EQUIP_SLOTS.LeftArm];

/** The guilds' own sets as the forge names their layers. */
const GUILD_SET_NAMES = new Set(GUILD_SETS.map((set) => set.toLowerCase()));

/**
 * A piece of armour's set as the forge names its layers: a guild's own (`set`, guildSets.js), else its plate metal's
 * name, `leather` or `chain` (lower case), or null past the forge's sets. @param {any} item
 */
export function armourSet(item) {
  if (item?.set != null) return GUILD_SET_NAMES.has(String(item.set).toLowerCase()) ? String(item.set).toLowerCase() : null;
  const material = item?.material ?? 0;
  if (isLeather(material)) return 'leather';
  if (isChain(material)) return 'chain';
  const metal = plateMetal(material);
  return metal == null ? null : (MATERIAL_NAMES[metal] ?? '').toLowerCase() || null;
}

/**
 * The dye a set's metal is laid on (forgeLayers.js `dyeRamp`, the armour tables): its own metal's. Leather's buckles
 * and chain's mail take the steel band Daggerfall draws a sprite's metal in, as their own dye (Unchanged) is
 * silver's. A guild's set keeps its own colours: none. @param {string} set a set as `armourSet` names it
 * @returns {number | null}
 */
export function metalDye(set) {
  if (GUILD_SET_NAMES.has(set)) return null;
  const name = set.charAt(0).toUpperCase() + set.slice(1);
  return set === 'leather' || set === 'chain' ? DYE_COLORS.Steel : DYE_COLORS[name] ?? DYE_COLORS.Steel;
}

/** A clothing item's garments: its template's, by its variant. @param {any} item @returns {string[]} */
export function garmentsOf(item) {
  const list = GARMENTS_OF_TEMPLATE[item?.templateIndex];
  if (!list) return [];
  const variant = Math.max(0, item.variant | 0);
  return list[variant % list.length].split(' ');
}

/** What is worn, as layers and dyes (armour's its metal's), and each hand's weapon on the body (`sheathOf`). A helm
 *  lays a hood down and shades the face, as a raised hood does (`face_hooded`); drapes hang over armour (`plated`).
 *  `drawnOut`: the right hand's weapon is drawn, its empty sheath worn; `leftOut` the left's, as the right's unless said.
 *  @param {any} slots an equip table's slots @param {Record<string, string[]>} drawn the body's layers
 *  @param {boolean} [drawnOut] @param {boolean} [leftOut]
 *  @returns {{ gear: string[], dyes: Record<string, number>, plated: boolean, pauldrons: boolean }} */
export function wornLook(slots, drawn, drawnOut = false, leftOut = drawnOut) {
  const items = WORN.map((slot) => slots?.[slot]).filter(Boolean);
  const armour = items.filter((it) => ARMOUR_PIECE[it.templateIndex] && armourSet(it));
  const clothes = items.filter((it) => GARMENTS_OF_TEMPLATE[it.templateIndex]);
  const helm = armour.find((it) => ARMOUR_PIECE[it.templateIndex] === 'helm');
  const helmed = !!helm;
  const plated = armour.some((it) => ['cuirass', 'greaves', 'boots'].includes(ARMOUR_PIECE[it.templateIndex]));
  const skirted = clothes.some((it) => garmentsOf(it).some((garment) => FULL_SKIRT.has(garment)));
  const hangs = plated ? (skirted ? ['plated_skirted', 'plated'] : ['plated']) : skirted ? ['skirted', 'drape'] : ['drape'];
  const gear = [];
  const dyes = {};
  const add = (layer, dye = null) => {
    if (!drawn[layer] || gear.includes(layer)) return;
    gear.push(layer);
    if (dye != null) dyes[layer] = dye;
  };
  if (helm) add(`face_${armourSet(helm)}`);   // the face in the helm's shade, its eyes and mouth dark
  // greaves under a skirt to the ankles are hidden by it, and their knees would poke through its cloth
  const shown = skirted ? armour.filter((it) => ARMOUR_PIECE[it.templateIndex] !== 'greaves') : armour;
  for (const it of shown) add(`${ARMOUR_PIECE[it.templateIndex]}_${armourSet(it)}`, metalDye(armourSet(it)));
  const body = shown.find((it) => ['cuirass', 'greaves'].includes(ARMOUR_PIECE[it.templateIndex]));
  if (body && !slots?.[EQUIP_SLOTS.ChestClothes]) add(`under_${armourSet(body)}`, metalDye(armourSet(body)));
  for (const it of clothes) {
    for (const garment of garmentsOf(it)) {
      const name = helmed ? (HOOD_DOWN[garment] ?? garment) : garment;
      if (name in HOOD_DOWN) add('face_hooded');   // a raised hood: the face deep in its shade, as Daggerfall's are
      add(name, it.dye);
      // a skirt to the ankles keeps its own fitted drape over armour: its hang clear of every set reads as a box
      const own = FULL_SKIRT.has(garment) ? ['drape'] : hangs;
      const hang = own.map((hangName) => `${name}_${hangName}`).find((layer) => drawn[layer]);
      if (hang) add(hang, it.dye);
    }
  }
  for (const layer of sheathOf(slots?.[EQUIP_SLOTS.RightHand], drawnOut, drawn)) {
    const held = layer.replace(/^sheath_/, '');   // a metal's own bow or staff dyed as the one in the hand is
    add(layer, forgeBowDye(held) ?? forgeStaffDye(held));
  }
  for (const layer of sheathOf(slots?.[EQUIP_SLOTS.LeftHand], leftOut, drawn, true)) add(layer);   // never dyed
  const pauldrons = armour.some((it) => ARMOUR_PIECE[it.templateIndex] === 'pauldrons');
  return { gear, dyes, plated, pauldrons };
}
