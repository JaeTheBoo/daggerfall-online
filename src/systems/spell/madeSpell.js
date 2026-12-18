// @ts-check
// A made spell and the spell maker's limits: one to three effects the maker offers, each number no higher than its
// spinner, and a range and an element its effects allow. The realm's spellMake act makes only what the maker could
// (madeByMaker), on the page and on the server alike. The game server casts a book's made spells as madeSpellHeld
// holds them (game-server/src/spellBook.js).
import { SPELL_EFFECT_KEYS } from '../../net/gsWire.js';
import { spellNameOk, iconOk, SPELL_RENAME_MAX } from '../../net/realm/actKinds.js';
import {
  spinnerRange,
  allowedTargetsOf,
  allowedElementsOf,
  flagOfIndex,
  isReadyMadeSpellIndex,
  emptyEffect,
  effectJoins,
  effectsJoin,
  MAX_EFFECTS_PER_SPELL,
  DEFAULT_SPELL_ICON,
  TARGET_FLAGS_ALL,
  ELEMENT_FLAGS_MAGIC_ONLY,
} from './spellMaker.js';
import { SPELL_MAKER_EFFECTS } from './spellEffects.js';
import { isStoneThrowEffect, stoneCountOf, STONE_COUNT_FIELD, STONE_COUNT_MIN, STONE_COUNT_MAX } from './stoneEffect.js';

/** The numbers past an effect's type and subtype, in the wire's order: each one a spinner of the maker's. */
export const MADE_SETTINGS = Object.freeze(SPELL_EFFECT_KEYS.slice(2));
/** The highest index SPELLS.STD gives a record: one byte. A mod's own spell stands past it (RRI's 990 and on). */
const STOCK_INDEX_MAX = 255;

/** @type {Set<string> | null} */
let makerKeys = null;
/** The effects the maker offers, by their `type,subType` key; read at the first ask, so no import order matters. */
const offered = () => (makerKeys ??= new Set(SPELL_MAKER_EFFECTS.filter((e) => e.craftable).map((e) => e.key)));

/** @param {any} e */
const real = (e) => e?.type >= 0;
/** An effect's key as the maker lists it. @param {{ type: number, subType: number }} e */
export const madeEffectKey = (e) => `${e.type & 0xff},${e.subType & 0xff}`;

/** An effect's numbers as text, a Stone's Throw's stones last where it names them. @param {any} e */
const effectNumbers = (e) => [...SPELL_EFFECT_KEYS.map((k) => e[k]), ...(e[STONE_COUNT_FIELD] == null ? [] : [`s${e[STONE_COUNT_FIELD]}`])].join(',');

/** What a spell does, as text: its range, its element and each real effect's numbers. Two spells alike do the same. @param {any} spell */
export const whatItDoes = (spell) =>
  `${spell.rangeType};${spell.element}${spell.effects
    .filter(real)
    .map((/** @type {any} */ e) => `|${effectNumbers(e)}`)
    .join('')}`;

/**
 * Whether an effect's stones are ones the maker gives: a whole number on its Stones spinner for Stone's Throw, where it
 * names them, and none at all on any other effect.
 * @param {any} e
 */
export const madeStonesOk = (e) => {
  const stones = e[STONE_COUNT_FIELD];
  if (stones == null) return true;
  return isStoneThrowEffect(e) && Number.isSafeInteger(stones) && stones >= STONE_COUNT_MIN && stones <= STONE_COUNT_MAX;
};

/** A made spell's own index, kept when it can name no stock record and no ready-made band. @param {unknown} i */
const ownIndex = (i) =>
  Number.isSafeInteger(i) && (/** @type {number} */ (i) < 0 ? !isReadyMadeSpellIndex(i) : /** @type {number} */ (i) > STOCK_INDEX_MAX);

/** A range or an element's index: 0 to 4. @param {unknown} n */
const fiveWay = (n) => Number.isSafeInteger(n) && /** @type {number} */ (n) >= 0 && /** @type {number} */ (n) <= 4;

/**
 * Whether a spell's range and element stand with what its effects allow, `targets` and `elements` as flags. Where the
 * effects allow no range at all, the maker keeps the range it had (spellMaker.js enforceSelected), so any range stands.
 * @param {any} spell @param {number} targets @param {number} elements
 */
const allowedBy = (spell, targets, elements) =>
  (!targets || !!(targets & flagOfIndex(spell.rangeType))) && !!(elements & flagOfIndex(spell.element));

/**
 * Whether the spell maker could have made `spell`: one to three effects it offers, each able to join the ones before it
 * (effectJoins: one Stone's Throw at most), each number a whole one from 0 to its spinner's most, and a range and an
 * element its effects allow (allowedBy).
 * @param {any} spell
 */
export function madeByMaker(spell) {
  const used = Array.isArray(spell?.effects) ? spell.effects.filter((/** @type {any} */ e) => e && e.type >= 0) : [];
  if (!used.length || used.length > MAX_EFFECTS_PER_SPELL || !fiveWay(spell.rangeType) || !fiveWay(spell.element)) return false;
  if (!effectsJoin(used)) return false;
  let targets = TARGET_FLAGS_ALL;
  let elements = ELEMENT_FLAGS_MAGIC_ONLY;
  for (const e of used) {
    if (!Number.isSafeInteger(e.type) || !Number.isSafeInteger(e.subType)) return false;
    const key = madeEffectKey(e);
    if (!offered().has(key)) return false;
    if (!MADE_SETTINGS.every((k) => Number.isSafeInteger(e[k]) && e[k] >= 0 && e[k] <= spinnerRange(k, key)[1])) return false;
    if (!madeStonesOk(e)) return false;
    targets &= allowedTargetsOf(e.type & 0xff, e.subType & 0xff);
    elements |= allowedElementsOf(e.type & 0xff, e.subType & 0xff);
  }
  return allowedBy(spell, targets, elements);
}

/**
 * `spell` held to the maker's limits in its shape (spellMaker.js buildCustomSpell), or null for one it could not make:
 * each number within its spinner, a range and an element madeByMaker takes, and no effect that could not have joined
 * those before it (effectJoins: a second Stone's Throw is left out). Only its name (1 to SPELL_RENAME_MAX characters,
 * else none), icon (else the maker's first), no-icon mark and own index come with it; an index not its own comes out
 * null, for its book to number (game-server/src/spellBook.js ownMadeIndices). An honest made spell comes out as is.
 * @param {any} spell a spell whose effects are a list of whole effects
 */
export function madeSpellHeld(spell) {
  const used = spell.effects.filter(real);
  if (used.length > MAX_EFFECTS_PER_SPELL) return null;
  let targets = TARGET_FLAGS_ALL;
  let elements = ELEMENT_FLAGS_MAGIC_ONLY;
  const effects = [];
  for (const e of used) {
    const key = madeEffectKey(e);
    if (!offered().has(key)) return null;
    if (!effectJoins(e, effects)) continue;
    targets &= allowedTargetsOf(e.type & 0xff, e.subType & 0xff);
    elements |= allowedElementsOf(e.type & 0xff, e.subType & 0xff);
    /** @type {Record<string, number>} */
    const held = { type: e.type, subType: e.subType };
    for (const k of MADE_SETTINGS) held[k] = Math.max(0, Math.min(spinnerRange(k, key)[1], Math.trunc(e[k])));
    if (isStoneThrowEffect(e) && e[STONE_COUNT_FIELD] != null) held[STONE_COUNT_FIELD] = stoneCountOf(e);
    effects.push(held);
  }
  if (!allowedBy(spell, targets, elements)) return null;
  while (effects.length < MAX_EFFECTS_PER_SPELL) effects.push(emptyEffect());
  /** @type {Record<string, unknown>} */
  const out = {
    effects,
    element: spell.element,
    rangeType: spell.rangeType,
    name: spellNameOk(spell.name, SPELL_RENAME_MAX) ? spell.name : '',
    icon: iconOk(spell.icon) ? spell.icon : DEFAULT_SPELL_ICON,
    cost: 0,
    index: ownIndex(spell.index) ? spell.index : null,
    custom: true,
  };
  if (typeof spell.noIcon === 'boolean') out.noIcon = spell.noIcon;
  return out;
}
