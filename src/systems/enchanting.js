// M3 - THE ENCHANTING LAW: DaggerfallItemMakerWindow's cost
// accounting (MIT, Daggerfall Workshop) and FormulaHelper's
// enchantment-power formulas.
//
// E2 ported what an enchantment DOES - the held, used and struck
// payloads, all fifteen of them. What was missing is the MAKER: the
// budget an item carries, what each effect costs against it, and the
// two refusals. Audit-25 listed enchanting among the six systems at
// or near zero, and this is its arithmetic half.
//
// TWO SUMS OVER OVERLAPPING SETS, which is the thing to get right:
//
//   the ENCHANTMENT cost (:229-232) adds BOTH lists - powers and side
//   effects - and EXCLUDES forced enchantments (the ones a chosen
//   effect drags in behind it, marked by a non-zero ParentEnchantment).
//
//   the GOLD cost (:234-237) adds the POWERS ONLY, INCLUDES the forced
//   ones, and multiplies by ten.
//
// AND THE SIGN IS THE MECHANIC. A side effect's EnchantCost is
// NEGATIVE (ItemDeteriorates -3000, UserTakesDamage -6000, BadRepWith
// -5000), so adding it to the enchantment sum REDUCES that sum:
// taking a drawback BUYS you budget. The gold sum skips the side
// effects entirely, so the budget it buys is free - a player who
// loads an item with drawbacks gets a more powerful item at the same
// price, not a cheaper one. A forced enchantment runs the other way:
// it costs gold and costs no points. They are not the same sum with a
// different scale; they are two different walks. M4's catalogue holds
// the costs themselves.
//
// AND THE GOLD IS CHECKED FIRST (:733-746). A player who can afford
// neither is told about the gold, not about the item's limit.
//
// THE POWER FORMULA'S QUIRK (:2660-2678): the item's base power comes
// from its template, and the material MULTIPLIES it -
// `basePower + FloorToInt(basePower * multiplier)`. Iron's multiplier
// is NEGATIVE (-0.25), and flooring a negative rounds AWAY from zero,
// so an iron item loses slightly MORE than a quarter of its points
// whenever basePower is not a multiple of four. That is a real,
// observable off-by-one in the player's favour nowhere.

import { doEnchantedPayloads, classicEnchantmentType } from './enchantments.js'; // SetEnchantments' created-payload callback (:1289-1300) and its ClassicType store (:1316-1320)
import { unequipItem } from './equip.js'; // DaggerfallUnityItem.UnequipItem (:1183-1196)
import { templateByIndex } from './item/itemTemplates.js';
import { ARMOR_MATERIAL } from './armorMaterials.js';
import { WEAPON_MATERIALS } from '../characters/weapons.js';
import { customItemClass } from './roleplayRealismItems/rriItems.js'; // RRI1: GetEnchantmentPower is a virtual the armor classes answer
import { localizedText, t } from './textManager.js'; // L10N3d: DFU's Internal_Strings, read in the player's language
import { enchantGold } from '../net/alchemyLaw.js'; // PROF12: Enchanting's layer - the gold with the rank's share off
import { recipeById, jewelPoints } from '../net/recipeLaw.js'; // AUDIT PROF10 J1: the most a crafted piece's recipe mints
import { chaosPoints } from '../net/gemCraftLaw.js'; // what a craft's chaos did to a piece's points
import { enchantmentSettings, forcedEnchantments } from './enchantmentCatalogue.js'; // AUDIT PROF10 J2: a crafted piece's own enchantments, costed as the maker costs a row
import { ENCHANTMENT_TYPES } from '../formats/magicDef.js'; // and their classic type back to the catalogue's key
import { isAetheric, isMakerAetheric } from './aetheric.js';
import {
  isCursed,
  legendaryById,
  lootRarityOn,
  RARE_FLAVOURS,
  isGemCrafted,
  enchantmentsBesideGems,
} from './loot/lootRarity.js'; // MAKER-RARE: a Rare's own rows - its flavour, a curse's drawback - and the ladder's switch

/** SetEnchantments' `maxEnchantments` (:1273) - and the same ten the
 *  two picker buttons test against (DaggerfallItemMakerWindow.cs:629,
 *  :675). DFU truncates rather than refusing; see applyEnchantments
 *  for why the truncation keeps eleven rows, not ten. */
export const MAX_ENCHANTMENTS = 10;
/** An Overcharged piece has no such limit, only its points. This is the wire's and the save's own bound, past what the
 *  points of any piece with one such gem buy. */
export const OVERCHARGED_ENCHANTMENTS_MAX = 40;
/** Whether chaos took the limit of ten off a piece (gemCraftLaw.js CHAOS_MARKS). @param {any} item */
export const isOvercharged = (item) => Array.isArray(item?.chaos) && item.chaos.includes('overcharged');
/** The most enchantments the picker lets a bound soul fill a piece to (enchantmentCatalogue.js pickEnchantment). @param {any} item */
export const enchantmentRoom = (item) => (isOvercharged(item) ? OVERCHARGED_ENCHANTMENTS_MAX : MAX_ENCHANTMENTS);
/** The most enchantment rows a piece stores: DFU's eleven (applyEnchantments), or an Overcharged piece's. @param {any} item */
export const enchantmentRowsMax = (item) => (isOvercharged(item) ? OVERCHARGED_ENCHANTMENTS_MAX : MAX_ENCHANTMENTS + 1);

/** GetTotalGoldCost's scale (:236). */
export const GOLD_PER_ENCHANTMENT_POINT = 10;

/** GetWeaponEnchantmentMultiplier (:2680-2708). Steel is the BASE and
 *  the switch's own default, so an unknown material reads as steel
 *  rather than as zero power. Note Silver and Adamantium share +75%,
 *  and Elven and Mithril share +25% - the progression is not
 *  monotonic in the material order, which is why this is a table and
 *  not an index. */
export const WEAPON_ENCHANTMENT_MULTIPLIER = Object.freeze({
  [WEAPON_MATERIALS.Iron]: -0.25,
  [WEAPON_MATERIALS.Steel]: 0,
  [WEAPON_MATERIALS.Silver]: 0.75,
  [WEAPON_MATERIALS.Elven]: 0.25,
  [WEAPON_MATERIALS.Dwarven]: 0.5,
  [WEAPON_MATERIALS.Mithril]: 0.25,
  [WEAPON_MATERIALS.Adamantium]: 0.75,
  [WEAPON_MATERIALS.Ebony]: 1.0,
  [WEAPON_MATERIALS.Orcish]: 1.5,
  [WEAPON_MATERIALS.Daedric]: 2.0,
});

/** GetArmorEnchantmentMultiplier (:2711-2744). The SAME progression,
 *  but a bigger base set: Leather, Chain, Chain2 AND Steel all sit at
 *  the base where weapons have only Steel. DFU's own comment says it
 *  is "not entirely confident in accuracy of UESP information here"
 *  and uses a consistent progression deliberately. */
export const ARMOR_ENCHANTMENT_MULTIPLIER = Object.freeze({
  [ARMOR_MATERIAL.Leather]: 0,
  [ARMOR_MATERIAL.Chain]: 0,
  [ARMOR_MATERIAL.Chain2]: 0,
  [ARMOR_MATERIAL.Steel]: 0,
  [ARMOR_MATERIAL.Iron]: -0.25,
  [ARMOR_MATERIAL.Silver]: 0.75,
  [ARMOR_MATERIAL.Elven]: 0.25,
  [ARMOR_MATERIAL.Dwarven]: 0.5,
  [ARMOR_MATERIAL.Mithril]: 0.25,
  [ARMOR_MATERIAL.Adamantium]: 0.75,
  [ARMOR_MATERIAL.Ebony]: 1.0,
  [ARMOR_MATERIAL.Orcish]: 1.5,
  [ARMOR_MATERIAL.Daedric]: 2.0,
});

/** Both switches fall through to their BASE case on anything they do
 *  not name - `default:` shares the Steel/Leather arm - so an unknown
 *  material is base power and never zero power. */
export const weaponEnchantmentMultiplier = (material) => WEAPON_ENCHANTMENT_MULTIPLIER[material] ?? 0;
export const armorEnchantmentMultiplier = (material) => ARMOR_ENCHANTMENT_MULTIPLIER[material] ?? 0;

/** GetItemEnchantmentPower (:2660-2678). The material multiplies only
 *  for WEAPONS and ARMOR; everything else (a ring, a robe) takes its
 *  template's base points untouched, because the multiplier stays 0.
 *  The FloorToInt is the quirk - see the header.
 *  PROF10 (bible/06-Systems/Professions-Arc.md 9.3, 36): a CRAFTED
 *  piece of jewellery carries its own base - the item's own
 *  `enchantmentPoints` (DFU's item field, itemFields.js), its template's
 *  and the share its metal and its gem add (net/recipeLaw.js
 *  jewelPoints, written at its mint). Every other item reads its
 *  template's, as before; the maker's law is untouched. */
export function craftedJewelPoints(item) {
  const r = craftedJewelRecipe(item);
  if (!r || !Number.isSafeInteger(item.enchantmentPoints) || item.enchantmentPoints < 0) return null;
  // AUDIT PROF10 J1: never more than its recipe could have minted - the template's and the share its jeweller's hand adds
  // (a Goldsmith's Silver, a Gemcutter's gem): a piece forged over the wire or in a save carries no budget of its own.
  // AUDIT PROF-541 J6: the piece's OWN hand (written at its mint, smithItems.js setJewel) - no hand, no hand's share
  const tpl = templateByIndex(r.templateIndex)?.enchantmentPoints ?? 0;
  const most = chaosPoints(jewelPoints(r, tpl, item.hand ?? null), item.chaos);
  // an Overcharged piece may store the points of an older, smaller bonus: its marks are its record's, so they decide
  return isOvercharged(item) ? most : Math.min(item.enchantmentPoints, most);
}
/** AUDIT PROF10 J1: a CRAFTED piece of jewellery's recipe - DFU's Jewellery with the service's 16-hex provenance, its
 *  record a jeweller's (recipeLaw JEWELCRAFTING_RECIPES) of the very template it is - or null for every other item. */
export function craftedJewelRecipe(item) {
  if (item?.group !== 'Jewellery' || !/^[0-9a-f]{16}$/.test(item.provenance ?? '') || typeof item.recipe !== 'string')
    return null;
  const r = recipeById(item.recipe);
  return r?.kind === 'jewel' && r.templateIndex === item.templateIndex ? r : null;
}
const TYPE_KEY = Object.freeze(Object.fromEntries(Object.entries(ENCHANTMENT_TYPES).map(([k, v]) => [v, k])));
/** AUDIT PROF-541 J4: what a row costs the item maker - the catalogue's (enchantmentSettings), by its classic type or
 *  its key - or null where the catalogue cannot cost it. A crafted piece's Rare roll is drawn among those its points hold. */
export function enchantmentRowCost(e) {
  return enchantmentSettings(TYPE_KEY[e?.type] ?? e?.type, e?.param)?.enchantCost ?? null;
}
/** A row the item maker laid - the catalogue's settings row, which carries its `enchantCost` (applyEnchantments); the
 *  item law reads a row so (itemLaw.js isMakerRow), and the temple's lift never takes one (lootCurse.js liftCurse). */
export const makerLaid = (e) => e?.enchantCost !== undefined;
/** A BOUND SOUL'S SET MADE WHOLE on
 *  load. The window's Remove took a soul's forced row with a chosen row of its kind (enchantmentCatalogue.js
 *  removeEnchantment), so a piece could carry a Daedra Lord without its drawbacks - and the item law held its owner. Each
 *  missing forced row is laid back after the rest; where that passes DFU's eleven rows, the newest rows the player chose
 *  give way (never the soul, its set or the piece's own roll) - the window never let them all stand - and what laying a
 *  row runs once runs (Extra Weight's weight). Answers how many
 *  pieces it mended; a whole piece is left as it is. */
export function repairSoulSets(list) {
  let mended = 0;
  const chosen = (row) => makerLaid(row) && !row.parentEnchantment;
  for (const item of Array.isArray(list) ? list : []) {
    const rows = Array.isArray(item?.enchantments) ? item.enchantments : [];
    const missing = [];
    for (const soul of rows.filter((row) => chosen(row) && TYPE_KEY[row.type] === 'SoulBound')) {
      const set = forcedEnchantments('SoulBound', soul.param);
      for (const wanted of set ? [...set.powers, ...set.sideEffects] : []) {
        const laid = rows.some(
          (row) =>
            row?.parentEnchantment === wanted.parentEnchantment &&
            TYPE_KEY[row.type] === wanted.type &&
            row.param === wanted.param,
        );
        if (!laid) missing.push({ ...wanted, type: classicEnchantmentType(wanted.type) });
      }
    }
    if (!missing.length) continue;
    const kept = rows.slice();
    let over = kept.length + missing.length - enchantmentRowsMax(item);
    for (let at = kept.length - 1; over > 0 && at >= 0; at--) {
      if (chosen(kept[at]) && TYPE_KEY[kept[at].type] !== 'SoulBound') {
        kept.splice(at, 1);
        over--;
      }
    }
    item.enchantments = [...kept, ...missing];
    doEnchantedPayloads(item, missing); // what laying them runs once - Extra Weight's fourfold weight
    mended++;
  }
  return mended;
}
/**
 * MAKER-RARE (FIELD BUGS 2026-10-26, the owner: "You cant enchant masterwork/rare armor"): A RARE THE ITEM MAKER TAKES.
 * A Rare - a loot door's, or a Masterwork's (smithItems.js mintPiece) - carries one of DFU's catalogue enchantments as
 * its flavour (lootRarity.js applyRarity) and a cursed one its drawback beside it (cursePiece), so DFU's refusal of an
 * enchanted item (AddFilteredItem :419-422) left every Rare out of every tab; J2 had opened the door for a crafted
 * jewel alone. A DEPARTURE (Port-Ledger A): an identified Rare is taken with the rows the ladder rolled on it - and the
 * maker's own laid since - and no other. Unidentified it stays out: the maker would show its rows and identify it
 * (DaggerfallUnityItem.cs:1341) for nothing (tradeModes.js itemIsIdentified - a Rare is enchanted, so its flag alone).
 * DFU's own magic and its artifacts keep DFU's refusal. AUDIT MAKER-RARE A2: and with the ladder switched off the item maker is DFU's (Loot-Rarity.md: "Off ... DFU's loot, exactly"), as a garment and
 * a Masterwork are DFU's off (AUDIT LOOT II A9) - online the lane forces the ladder on.
 */
export function rareKeeps(item) {
  if (
    !lootRarityOn() ||
    item?.rarity !== 'rare' ||
    item.magic === true ||
    item.artifact === true ||
    item.isIdentified !== true
  )
    return false;
  if (isGemCrafted(item)) return gemCraftKeeps(item);
  // AUDIT MAKER-RARE C5: the ladder's rows, as the item law reads them (itemLaw.js tierFindings, enchantmentFindings) - its
  // flavour first, one of its group's, and a curse's drawback after it, the curse's own; a row its ladder never rolls is
  // no row this door keeps free
  const [flavour, ...rest] = (item.enchantments ?? []).filter((e) => !makerLaid(e));
  const flavours = RARE_FLAVOURS[item.group] ?? RARE_FLAVOURS.Jewellery;
  if (flavour && !flavours.some((f) => f.type === flavour.type && f.param === flavour.param)) return false;
  return isCurseAlone(rest, item);
}
/**
 * Whether the item maker takes a Legendary, or Aetheric armour or a shield, by a Rare's rules: once it is identified, with
 * the enchantments its record gave it, its curse's drawback and the maker's own rows, and no other. An Aetheric piece and a
 * Master's work, a Legendary with no record, have only the maker's. @param {any} item @returns {boolean}
 */
export function recordKeeps(item) {
  if (!lootRarityOn() || item?.isIdentified !== true || item.magic === true || item.artifact === true) return false;
  const own = (item.enchantments ?? []).filter((row) => !makerLaid(row));
  if (isAetheric(item)) return isMakerAetheric(item) && own.length === 0;
  if (item.rarity !== 'legendary') return false;
  const given = legendaryById(item.legendary)?.enchantment;
  const isGiven = !!given && own[0]?.type === given.type && own[0]?.param === given.param;
  return isCurseAlone(isGiven ? own.slice(1) : own, item);
}
/** Whether rows are none, or the one drawback of a piece's own curse. @param {any[]} rows @param {any} item */
const isCurseAlone = (rows, item) =>
  rows.length === 0 ||
  (rows.length === 1 && isCursed(item) && rows[0]?.type === item.cursed.type && rows[0]?.param === item.cursed.param);
/** Whether a piece made with gems carries nothing beside its own affixes' enchantments and the maker's rows but its
 *  curse's drawback. @param {any} item */
const gemCraftKeeps = (item) =>
  isCurseAlone(
    enchantmentsBesideGems(item).filter((row) => !makerLaid(row)),
    item,
  );
/**
 * GILDED-MAKER (2026-10-29, #feature-feedback: "feels like gilded items are missing something ... making them enchantable
 * would close this gap"): A GILDED PIECE THE ITEM MAKER TAKES, as it takes a Rare. Its record's lines stay as minted -
 * the maker lays DFU rows beside them, paid from the piece's own points like any piece of its make - so no line, rung or
 * power grows (bible/05-Combat/Power-Ceiling.md). Only the maker's own rows may stand on it (gilded.js validGildedMarks).
 * With the ladder switched off the maker is DFU's, as for a Rare (AUDIT MAKER-RARE A2).
 */
export function gildedKeeps(item) {
  if (!lootRarityOn() || item?.rarity !== 'gilded') return false;
  return (item.enchantments ?? []).every(makerLaid);
}
/** The item maker leaves the name of a Legendary, an Aetheric or a Gilded piece alone: it is its record's or its
 *  Master's, and the codex row, the card and the lore are found by it. @param {any} item */
export const makerKeepsName = (item) => ['legendary', 'aetheric', 'gilded'].includes(item?.rarity);
/** What the maker says when a player asks to rename one of them. */
export const keepsNameText = () => t('enchant.ownName', 'This piece keeps its own name.');
/**
 * THE ENCHANTMENTS A PIECE KEEPS in the item maker. DFU's maker refuses any enchanted item (AddFilteredItem :415-443);
 * four doors take one with its rows: each at its list's head, counted in the guard and the filters, never taken off:
 * - AUDIT PROF10 J2 (DECIDED, Mac: "Item maker can add to it" - bible/06-Systems/Professions-Arc.md 36): a crafted piece
 *   of jewellery (craftedJewelRecipe), every row costed as the maker costs a row (the catalogue's - never a cost the item
 *   says of itself) against its budget - its Rare roll was drawn among those its points hold (J4).
 * - An identified Rare (rareKeeps): the rows its ladder rolled cost none of its points, since its flavour was drawn
 *   whatever the points and many would start over budget; the maker's own cost as ever. The item law counts the same way
 *   (itemLaw.js makerFindings).
 * - GILDED-MAKER: a Gilded piece (gildedKeeps), whose rows are all the maker's own, each costing as ever.
 * - An identified Legendary, or Aetheric armour or shield (recordKeeps), its record's own rows free as a Rare's are.
 * A piece made with gems, an accessory too, is taken as a Rare is: the enchantments its gems gave are free.
 * Answers [] for an item with none, the rows as EnchantmentSettings for any of the doors, and null for any other
 * enchanted item (DFU's refusal), a Legendary or Aetheric piece recordKeeps refuses, or a row the catalogue cannot cost.
 */
export function keptEnchantments(item) {
  const list = item?.enchantments ?? [];
  const hasRecord = item?.rarity === 'legendary' || isAetheric(item);
  if (hasRecord && !recordKeeps(item)) return null;
  if (!list.length) return [];
  const jewel = !isGemCrafted(item) && craftedJewelRecipe(item) != null;
  if (!hasRecord && !jewel && !rareKeeps(item) && !gildedKeeps(item)) return null;
  const out = [];
  for (const e of list) {
    const parent = typeof e?.parentEnchantment === 'string' ? e.parentEnchantment : 0;
    const row = enchantmentSettings(TYPE_KEY[e?.type] ?? e?.type, e?.param, { parent });
    if (!row) return null;
    out.push({ ...row, kept: true });
    if (!jewel && !makerLaid(e)) out[out.length - 1].enchantCost = 0; // MAKER-RARE: the ladder's row rides free
  }
  return out;
}
/** INT1: `lookup` the template reader - the item law's (systems/item/itemLaw.js lawTemplate) knows the rows a headless reader
 *  never registers. */
export function itemEnchantmentPower(item, lookup = templateByIndex) {
  if (!item) throw new Error('itemEnchantmentPower: item is null');
  const jewel = craftedJewelPoints(item); // its metal's and its chaos's share are in it
  if (jewel !== null) return jewel;
  const basePower = lookup(item.templateIndex)?.enchantmentPoints ?? 0;
  const cls = customItemClass(item.templateIndex);
  if (cls?.enchantmentPower)
    return chaosPoints(
      cls.enchantmentPower(item, { enchantmentPoints: basePower, armorEnchantmentMultiplier }),
      item.chaos,
    );
  let multiplier = 0;
  if (item.group === 'Weapons') multiplier = weaponEnchantmentMultiplier(item.material);
  else if (item.group === 'Armor') multiplier = armorEnchantmentMultiplier(item.material);
  return chaosPoints(basePower + Math.floor(basePower * multiplier), item.chaos);
}

/** EnchantmentListPicker.GetTotalEnchantmentCost (:138-151). A FORCED
 *  enchantment - one a chosen effect dragged in, marked by a non-zero
 *  parentEnchantment - is skipped unless the caller asks for it. */
export const enchantmentListCost = (list = [], { countForced = false } = {}) =>
  list.reduce((sum, e) => (!countForced && (e.parentEnchantment ?? 0) !== 0 ? sum : sum + (e.enchantCost ?? 0)), 0);

/** GetTotalEnchantmentCost (:229-232) - BOTH lists, forced excluded. */
export const totalEnchantmentCost = (powers = [], sideEffects = []) =>
  enchantmentListCost(powers) + enchantmentListCost(sideEffects);

/** GetTotalGoldCost (:234-237) - the POWERS ONLY, forced INCLUDED,
 *  times ten. Side effects are free in gold, which is what makes them
 *  worth taking. */
export const totalGoldCost = (powers = []) =>
  enchantmentListCost(powers, { countForced: true }) * GOLD_PER_ENCHANTMENT_POINT;

/** What the maker speaks. Five come straight off TEXT.RSC 1650-1658,
 *  verified against the real ARENA2 file; ONE does not. DFU replaced
 *  the empty-lists line with its own localized "noEnchantments"
 *  string, and classic's record 1654 reads "No enchantments have been
 *  placed on the item." instead - the same refusal, differently
 *  worded. DFU's is the one this port speaks, as with M2's mixing
 *  lines (Ledger B). */
export const NOT_ENOUGH_GOLD_TO_ENCHANT = 'You do not have the gold to properly pay the enchanter.'; // 1650
export const BEYOND_ITEM_LIMIT = 'You cannot enchant this item beyond its limit.'; // 1651
export const ITEM_ENCHANTED = 'The item has been enchanted.'; // 1652
export const ITEM_MUST_BE_SELECTED = 'An item must be selected to be enchanted.'; // 1653
export const NO_ENCHANTMENTS_PREPARED = 'You have not prepared enchantments for this item.'; // DFU's own
export const CANNOT_ENCHANT_MORE_POWERS = 'You cannot enchant this item with any more powers.'; // 1657
export const NO_MORE_SIDE_EFFECTS = 'No further side-effects may be enchanted in this item.'; // 1658
/** What an Overcharged piece says when a list past ten would hold a second drawback or bound soul. */
export const oneGiverText = () =>
  t('enchant.overcharged.one', 'Past ten enchantments, an Overcharged piece takes one drawback or bound soul.');

/** How many rows of a list give points instead of costing them: each drawback and each soul the player chose. A soul's own
 *  forced rows are the soul's, and the rows a piece came with cost nothing (keptEnchantments). @param {readonly any[]} rows */
export const pointGivers = (rows) => rows.filter((e) => (e.parentEnchantment ?? 0) === 0 && e.enchantCost < 0).length;
/**
 * Whether an Overcharged piece may not hold a list: past ten rows, only one of them may give points, since each gives room
 * for more. @param {any} item @param {readonly any[]} rows every row the piece would hold
 */
export const pastTenRefused = (item, rows) =>
  isOvercharged(item) &&
  rows.length > MAX_ENCHANTMENTS &&
  (pointGivers(rows) > 1 || rows.length > OVERCHARGED_ENCHANTMENTS_MAX);

/** What the maker says of a piece it does not take ({@link keptEnchantments} answers null). */
export const makerRefusesText = () => t('enchant.refused', 'The enchanter cannot work on this piece.');

/**
 * PowersButton / SideEffectsButton_OnMouseClick's guard (:614-633,
 * :660-679). The two buttons share a ladder and differ only in the
 * line they speak at the top.
 *
 * THE COUNT TEST IS `== 10`, NOT `>= 10` - and that matters, because
 * nothing else stops the lists growing past ten. The picker's own
 * room check runs ONLY for a bound soul (see the catalogue), so a
 * player who adds eleven plain enchantments walks straight past this
 * guard, which no longer matches, and keeps adding. Verbatim.
 *
 * Answers { kind: 'refuse', text } or { kind: 'open' }.
 */
export function openPickerDecision(selectingPowers, { item = null, powers = [], sideEffects = [] } = {}) {
  if (!item) return { kind: 'refuse', text: ITEM_MUST_BE_SELECTED };
  const rows = [...powers, ...sideEffects];
  if (isOvercharged(item)) {
    // the row the picker would add: a drawback gives points, and a power does not
    const next = { enchantCost: selectingPowers ? 1 : -1 };
    return pastTenRefused(item, [...rows, next]) ? { kind: 'refuse', text: oneGiverText() } : { kind: 'open' };
  }
  if (rows.length === MAX_ENCHANTMENTS) {
    return { kind: 'refuse', text: selectingPowers ? CANNOT_ENCHANT_MORE_POWERS : NO_MORE_SIDE_EFFECTS };
  }
  return { kind: 'open' };
}

/**
 * EnchantItemButton_OnMouseClick's ladder (:705-751) as a decision, its arms in DFU's order: no item, nothing prepared,
 * the gold, then the item's power - so a player who can afford neither is told about the gold. Answers one of
 *   { kind: 'noItem', text }
 *   { kind: 'refused', text }   (an item the maker does not take, the port's own arm)
 *   { kind: 'noEnchantments', text }
 *   { kind: 'soulGone', text }   (RPT1026-PROGRESS: a bound soul the pack no longer holds, the port's own arm)
 *   { kind: 'noGold', text, goldCost }
 *   { kind: 'pastTen', text }   (an Overcharged piece's list past ten, with a second drawback or soul)
 *   { kind: 'overLimit', text, cost, power }
 *   { kind: 'enchant', text, goldCost, cost, power }
 * `souls` (mysticism.js enumerateFilledTraps over the pack, now) - when given, every Soul Bound row must name a soul the
 * pack still holds.
 */
export function enchantDecision(item, powers = [], sideEffects = [], { gold = 0, discountPct = 0, souls = null } = {}) {
  if (!item) return { kind: 'noItem', text: ITEM_MUST_BE_SELECTED };
  const kept = keptEnchantments(item);
  if (!kept) return { kind: 'refused', text: makerRefusesText() };
  if (powers.length === 0 && sideEffects.length === 0) {
    return { kind: 'noEnchantments', text: localizedText('noEnchantments', NO_ENCHANTMENTS_PREPARED) }; // L10N3d: DaggerfallItemMakerWindow.cs:724
  }
  // RPT1026-PROGRESS (a private report: one filled gem bound several items): A SOUL IS BOUND ONLY FROM A GEM IN HAND. DFU's
  // RemoveFilledTrap has no gem left to take for a soul already spent, and the bind goes ahead (SoulBound.cs:129-155) - with its
  // negative cost, a whole budget from a gem that was gone. The window's lists read the pack live (itemMakerWindow.js
  // `_souls`); this is the law's own refusal, whatever list the rows came from. Port-Ledger A.
  if (souls !== null) {
    const held = new Set(souls);
    if ([...powers, ...sideEffects].some((e) => e?.type === 'SoulBound' && !held.has(e.param)))
      return { kind: 'soulGone', text: t('enchant.soulGone', 'That soul is no longer in your pack.') };
  }
  // AUDIT PROF10 J2: a kept piece's enchantments count against its points (GetTotalEnchantmentCost's own walk - a Rare's own
  // at nothing, MAKER-RARE), and cost no gold - they are on it already
  if (pastTenRefused(item, [...kept, ...powers, ...sideEffects])) return { kind: 'pastTen', text: oneGiverText() };
  const cost = totalEnchantmentCost(powers, sideEffects) + enchantmentListCost(kept);
  // PROF12 (bible/06-Systems/Professions-Arc.md 9.3: "Enchanting (DFU's item maker, unchanged): cost -10% at Journeyman,
  // -20% at Master (Efficient -5% more)"): online, the enchanter's gold with the rank's share off (net/alchemyLaw.js
  // enchantGold) - none offline and none asked, DFU's own ladder whole
  const goldCost = enchantGold(totalGoldCost(powers), discountPct);
  const power = itemEnchantmentPower(item);
  if (gold < goldCost) {
    return { kind: 'noGold', text: NOT_ENOUGH_GOLD_TO_ENCHANT, goldCost };
  }
  if (power < cost) {
    return { kind: 'overLimit', text: BEYOND_ITEM_LIMIT, cost, power };
  }
  return { kind: 'enchant', text: ITEM_ENCHANTED, goldCost, cost, power };
}

/** SetEnchantments (DaggerfallUnityItem.cs:1271-1341). The cap is a
 *  CAP, not a refusal: DFU truncates and drops the rest silently. An
 *  empty list THROWS there rather than making a plain item.
 *
 *  AND THE CAP KEEPS ELEVEN, NOT TEN. The loop ADDS the row first and
 *  tests afterwards - `if (++count > maxEnchantments) break` (:1324-
 *  1325) with `maxEnchantments = 10` (:1273). On the tenth pass count
 *  becomes 10 and `10 > 10` is false, so the loop takes an ELEVENTH
 *  pass, adds the eleventh row, and only then breaks. DFU's own
 *  doc-comment says "Maximum of 10 enchantments are applied" (:1270)
 *  and the code applies eleven; the port follows the code.
 *
 *  AND IT IS NOT JUST A COPY. Four things ride the same call:
 *
 *  1. THE CREATED PAYLOAD (:1289-1300). Every settings row whose
 *     effect carries EnchantmentPayloadFlags.Enchanted fires its
 *     callback here, with this item as sourceItem. That flag is the
 *     ONLY way FeatherWeight (weight -> 0.25kg) and ExtraWeight
 *     (weight x4) ever write anything, and it is where HealthLeech
 *     starts its day/week clock so a fresh daily item does not leech
 *     from its first round.
 *
 *  2. THE UNEQUIP (:1338-1341). "Unequip item - entity must equip
 *     again. This ensures 'on equip' effect payloads execute
 *     correctly" - DFU's own comment. `owner` is SetEnchantments'
 *     second parameter and its default is null (no owner, nothing to
 *     unequip). */
export function applyEnchantments(item, enchantments, { owner = null, ctx = null, nowMinutes = null } = {}) {
  if (!enchantments || enchantments.length === 0) {
    throw new Error('applyEnchantments: enchantments cannot be null or empty');
  }
  // The cap loop verbatim (:1281-1325) - add, then `if (++count >
  // maxEnchantments) break`, which is why the eleventh row survives.
  const applied = [];
  let count = 0;
  for (const e of enchantments) {
    applied.push({ ...e });
    if (++count >= enchantmentRowsMax(item)) break;
  }
  // AUDIT PROF10 J2: a kept piece's own rows (a crafted jewel's, a Rare's) stay ahead of the new (keptEnchantments) - their
  // created payloads ran when they were laid on, and run no second time
  const kept = keptEnchantments(item)?.length ? item.enchantments : [];
  // AUDIT PROF-541 R2-C5: and count in the cap - DFU's eleven rows the most the item stores, kept and new together
  applied.length = Math.min(applied.length, Math.max(0, enchantmentRowsMax(item) - kept.length));
  doEnchantedPayloads(item, applied, { entity: owner, ctx, nowMinutes });
  unequipItem(owner, item);
  // 3. AND WHAT IS STORED IS THE CLASSIC TYPE (:1316-1320). The
  //    settings rows name their effect by key (the catalogue's own
  //    'FeatherWeight'); `legacyEnchantment.type = settings
  //    .ClassicType` writes the NUMBER, which is the form every
  //    runtime reader - the payload dispatcher, the value sum, the
  //    held fold - looks the effect up by. A made item whose rows
  //    kept their keys is an item whose enchantments do nothing.
  item.enchantments = [...kept, ...applied.map((e) => ({ ...e, type: classicEnchantmentType(e.type) }))];
  // 4. AND THE ITEM COMES OUT IDENTIFIED (:1341). SetEnchantments
  //    ends with IdentifyItem(), `flags |= identifiedMask` (:1253-
  //    1256), so a just-made item never needs the Identify service -
  //    which is the flag itemIsIdentified (tradeModes.js) reads.
  item.isIdentified = true;
  return item;
}

/** The cost label the window shows (:206): "used/available". */
export const enchantmentCostLabel = (cost, power) => `${cost}/${power}`;

// M4 closed both of M3's flags: systems/enchantmentCatalogue.js
// gathers every effect's EnchantmentSettings and SoulBound's forced
// sets, and ui/item/itemMakerWindow.js is the window.
