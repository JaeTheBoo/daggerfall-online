// What raises a seat's attributes, blows and vitals on the server. The page writes the save's list of effects
// (src/net/realm/sheetSlice.js), so a told entry could lift Strength past any spell: a record reads none that raises
// an attribute as it was told (toldOff). What counts is what the server took itself, a Fortify the seat casts, is given
// or drinks (seatMagic.js selfCast); a told Fortify held to what the record casts on itself (savedBuffs); and what its
// worn pieces cast while held (heldBuffs). They stand on the seat's magic target, run the room's rounds and go with
// the character to its next room. The sheet every roll reads wears what the target holds (wearBuffs).
import { isFortifyAttribute, rollDuration, settingsKeyOf } from '../../src/systems/effects.js';
import { rollMagnitude } from '../../src/systems/spellcast.js';
import { castHelpOf, helpedRounds } from '../../src/systems/spell/spellHelp.js';
import { POTION_ENTRY_KINDS, POTION_EFFECT_KINDS, landsPotionEntry } from '../../src/systems/spell/potionEffects.js';
import { STAT_KEYS_ORDER, isSpellFortify } from '../../src/systems/statMods.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { BOON } from '../../src/systems/survival/needs.js';
import { heldEffects, ownCasts, MOST } from './recordCasts.js';

/** An effect of a self cast or a bottle that the server takes onto the seat's target: a Fortify Attribute, or a keyed
 *  potion effect that lands an entry (potionEffects.js), the Fortify of a vital, a Blind and a temporary Drain among them. */
export const isBuffEffect = (/** @type {any} */ e) => !!e && (isFortifyAttribute(e) || landsPotionEntry(e));
/** The kinds of entry such an effect lands as (effects.js applySpell), which the sheet wears. */
const WORN_KINDS = new Set(['fortifyAttribute', ...POTION_ENTRY_KINDS]);
/** A live entry such an effect lands as. */
export const isBuffEntry = (/** @type {any} */ a) => WORN_KINDS.has(a?.kind) && !a.ended;

/** What a drink adds to Personality at the most (survival/needs.js: the drink makes a little friendlier). */
export const DRINK_FRIENDLY_TOP = 5;
/**
 * The most the needs raise each attribute: a boon's points, Well fed's, Quenched's, Well rested's and Thriving's
 * (needs.js BOON), and a drink's on Personality.
 */
export const NEEDS_TOP = Object.freeze(
  Object.values(BOON).reduce(
    (top, gives) => {
      for (const [stat, v] of Object.entries(gives)) top[stat] = Math.max(top[stat] ?? 0, v);
      return top;
    },
    /** @type {Record<string, number>} */ ({ personality: DRINK_FRIENDLY_TOP }),
  ),
);
/** The needs' map as the needs can make it: what lowers whole, and what raises up to the needs' most for the stat. */
export const needsHeld = (/** @type {any} */ mods) =>
  Object.fromEntries(
    Object.entries(mods && typeof mods === 'object' ? mods : {})
      .map(([k, v]) => [k, Number(v) < 0 ? v : Math.min(Number(v) || 0, NEEDS_TOP[k] ?? 0)])
      .filter(([, v]) => v !== 0),
  );

/**
 * A told Fortify a spell put on the character: its own cast or a mate's gift. A potion's is left out, since the page
 * says each bottle it drinks and its rounds run on the world's clock.
 */
const isToldFortify = (/** @type {any} */ a) => isSpellFortify(a) && !a.ended && !a.bundlePotion && !a.onePotion && a.magnitude > 0 && a.roundsRemaining > 0;

/** A map of stat mods with only what lowers. */
const lowersOnly = (/** @type {any} */ mods) => Object.fromEntries(Object.entries(mods && typeof mods === 'object' ? mods : {}).filter(([, v]) => Number(v) < 0));

/**
 * The record's list without what the page told of an attribute raised: no Fortify and no artifact's gain; a disease's
 * or a poison's map held to what it takes away, and the needs' to what the needs give. No entry a potion's keyed
 * effect lands as is read: the server wears the ones it judged. The Fortify spells it told are kept apart as
 * `toldFortifies` (savedBuffs, roundsOnArrival); its wards are read on their own (seatMagic.js savedWards), and a
 * curse's entry is clipped already (character.js clipCurses). Answers how many entries raised something.
 * @param {any} sheet
 */
export function toldOff(sheet) {
  const list = Array.isArray(sheet?.activeEffects) ? sheet.activeEffects : [];
  let raised = 0;
  const kept = [];
  for (const a of list) {
    if (!a || typeof a !== 'object') continue;
    if (a.kind === 'fortifyAttribute' || a.kind === 'artifact') {
      raised++;
      continue;
    }
    if (WORN_KINDS.has(a.kind)) {
      if (POTION_EFFECT_KINDS.includes(a.kind)) raised++;
      continue;
    }
    const entry = { ...a };
    if (a.kind === 'disease' || a.kind === 'poison') entry.statMods = lowersOnly(a.statMods);
    if (a.kind === 'survival') entry.statMods = needsHeld(a.statMods);
    kept.push(entry);
  }
  if (sheet) {
    sheet.activeEffects = kept;
    sheet.toldFortifies = list.filter(isToldFortify).map(({ stat, settingsKey, magnitude, roundsRemaining, bundleAlly }) => ({ stat, settingsKey, magnitude, roundsRemaining, gift: bundleAlly === true }));
  }
  return raised;
}

/**
 * The most of a Fortify on each attribute that the record casts on itself at its casting level: its points and its
 * rounds, by the attribute's name.
 * @param {any} sheet @param {import('./recordCasts.js').StockSpells} std
 * @returns {Map<string, { magnitude: number, rounds: number }>}
 */
function ownFortifies(sheet, std) {
  const level = castingLevel(sheet);
  const { longer } = castHelpOf(sheet);
  const most = new Map();
  for (const spell of ownCasts(sheet, std)) {
    for (const e of spell?.effects ?? []) {
      if (!e || !isFortifyAttribute(e)) continue;
      const stat = STAT_KEYS_ORDER[e.subType];
      const had = most.get(stat);
      most.set(stat, { magnitude: Math.max(had?.magnitude ?? 0, rollMagnitude(e, level, MOST)), rounds: Math.max(had?.rounds ?? 0, helpedRounds(e, rollDuration(e, level), longer)) });
    }
  }
  return most;
}

/**
 * The Fortify spells the record told that still run at `nowMs`, each held to what the record casts on itself: one cast
 * where no room of the server's heard it, such as a gate boss's court, or before a long time away. Their rounds run
 * from `openedMs`, when the server first saw the sheet, as a saved ward's do (seatMagic.js savedWards).
 * @param {any} sheet @param {number} openedMs @param {number} nowMs @param {import('./recordCasts.js').StockSpells} std @param {number} roundMs
 * @returns {any[]}
 */
export function savedBuffs(sheet, openedMs, nowMs, std, roundMs) {
  const told = sheet?.toldFortifies ?? [];
  if (!told.length) return [];
  const gone = Math.max(0, Math.floor((nowMs - openedMs) / roundMs));
  const most = ownFortifies(sheet, std);
  const out = [];
  for (const { stat, settingsKey, magnitude, roundsRemaining } of told) {
    const own = most.get(stat);
    const rounds = own ? Math.min(own.rounds, roundsRemaining) - gone : 0;
    if (own && rounds > 0) out.push({ kind: 'fortifyAttribute', stat, settingsKey, magnitude: Math.min(own.magnitude, magnitude), roundsRemaining: rounds, bundleSelfCast: true, saved: true });
  }
  return out;
}

/**
 * The Fortify each worn piece of the record casts while held, at the record's level, as the page's held cast lands it
 * (enchantments.js assignHeldSpell): beside any spell's, and at its most, since the page rolls its own. Each stands
 * while its piece is worn.
 * @param {any} sheet @param {import('./recordCasts.js').StockSpells} std
 * @returns {any[]}
 */
export function heldBuffs(sheet, std) {
  return heldEffects(sheet, std)
    .filter(isFortifyAttribute)
    .map((e) => ({ kind: 'fortifyAttribute', stat: STAT_KEYS_ORDER[e.subType], settingsKey: settingsKeyOf(e), magnitude: rollMagnitude(e, sheet.level ?? 1, MOST), bundleType: 'HeldMagicItem', permanent: true, held: true }));
}

/**
 * The rounds a carried buff has left as its character arrives, `away` rounds after it left. A page keeps a spell's
 * rounds while its player is logged out, so a Fortify spell the record still tells stands for the rounds told, never
 * for more than it left with. Any other buff ran on, a potion's on the world's clock.
 * @param {any} buff @param {number} away @param {any} sheet
 */
export function roundsOnArrival(buff, away, sheet) {
  const ran = buff.roundsRemaining - away;
  if (!isToldFortify(buff)) return ran;
  const told = (sheet?.toldFortifies ?? []).find((/** @type {any} */ f) => f.stat === buff.stat && f.settingsKey === buff.settingsKey && f.gift === (buff.bundleAlly === true));
  return told ? Math.max(ran, Math.min(buff.roundsRemaining, told.roundsRemaining)) : ran;
}

/**
 * The sheet wears the buffs its magic target holds now, and no other: each live Fortify and potion entry the server
 * took, the same entries, so the rolls read their magnitudes and the rounds end them. So a blow reads Fortify Attack and
 * Blind, the maxima a Fortify of a vital, and an attribute a temporary Drain. Nothing where either is missing.
 * @param {any} sheet @param {any} target
 */
export function wearBuffs(sheet, target) {
  if (!sheet || !target || !Array.isArray(sheet.activeEffects)) return;
  const buffs = (target.activeEffects ?? []).filter(isBuffEntry);
  const had = sheet.activeEffects.filter((/** @type {any} */ a) => WORN_KINDS.has(a?.kind));
  if (!buffs.length && !had.length) return;
  sheet.activeEffects = [...sheet.activeEffects.filter((/** @type {any} */ a) => !WORN_KINDS.has(a?.kind)), ...buffs];
}
