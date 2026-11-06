// The book a seat casts from on the server: its record's spells, each one the game sells or the spell maker can make.
// A spell that does what a known spell does (SPELLS.STD's, a mod's or a ready-made one) stands as the record keeps
// it, but a path's signature spell is its path's only as that path's own known spell. Any other is a made spell, held
// to the maker's limits: one to three effects the maker offers, each number in its spinner's range, and a range and
// an element its effects allow. A spell that is no spell (its effects no list of whole effects) is dropped, and so is
// a made one the maker could not make. A held spell keeps the key its record gave it, so a client's cast still names it.
import { spellKey, SPELL_EFFECT_KEYS } from '../../src/net/gsWire.js';
import { spinnerRange, allowedTargetsOf, allowedElementsOf, flagOfIndex, isReadyMadeSpellIndex, soldInShops, MAX_EFFECTS_PER_SPELL, TARGET_FLAGS_ALL, ELEMENT_FLAGS_MAGIC_ONLY } from '../../src/systems/spell/spellMaker.js';
import { SPELL_MAKER_EFFECTS } from '../../src/systems/spell/spellEffects.js';
import { resurrectionSpell } from '../../src/systems/resurrect.js';
import { sharedCartographySpell } from '../../src/systems/party/partyMap.js';
import { signatureSpell } from '../../src/systems/signatureSpells.js';
import { PATHS, isSignatureSpell } from '../../src/systems/arcanePaths.js';
import { healOtherSpell } from '../../src/systems/chargen.js';

/** The longest effects list a spell may hold, empty slots and all. No record of SPELLS.STD or a mod holds more than 3. */
export const BOOK_EFFECTS_MAX = 8;
/** The highest range and element a spell names: Area at Range, and Magic. */
const RANGE_MAX = 4;
const ELEMENT_MAX = 4;
/** The numbers past the type and subtype: each one a spinner of the maker's. */
const SETTINGS = SPELL_EFFECT_KEYS.slice(2);
/** The effects the maker offers, by their registry key. */
const MAKER_KEYS = new Set(SPELL_MAKER_EFFECTS.filter((e) => e.craftable).map((e) => e.key));

const real = (e) => e.type >= 0;
const effectKey = (e) => `${e.type & 0xff},${e.subType & 0xff}`;
const inRange = (n, most) => Number.isInteger(n) && n >= 0 && n <= most;

/** Whether `spell` is a spell at all: a range, an element, and a list of whole effects with at least one real one. */
export function wellFormed(spell) {
  if (!spell || typeof spell !== 'object' || !inRange(spell.rangeType, RANGE_MAX) || !inRange(spell.element, ELEMENT_MAX)) return false;
  const effects = spell.effects;
  if (!Array.isArray(effects) || effects.length > BOOK_EFFECTS_MAX || !effects.some((e) => e?.type >= 0)) return false;
  return effects.every((e) => e && typeof e === 'object' && Number.isInteger(e.type) && Number.isInteger(e.subType) && SETTINGS.every((k) => Number.isFinite(e[k])));
}

/** What a spell does, as text: its range, its element and each real effect's numbers. Two spells alike do the same. */
const whatItDoes = (spell) => `${spell.rangeType};${spell.element}${spell.effects.filter(real).map((e) => `|${SPELL_EFFECT_KEYS.map((k) => e[k]).join(',')}`).join('')}`;

const NO_FILES = {};
const knowns = new WeakMap();
/**
 * The spells the game sells, by what each does: those in `spellsByIndex` (SPELLS.STD and the mods') and the ready-made
 * ones. Each entry lists every spell that does it, for two paths' signature spells may do the same.
 */
export function knownSpells(spellsByIndex) {
  const at = spellsByIndex ?? NO_FILES;
  let known = knowns.get(at);
  if (known) return known;
  known = new Map();
  const add = (spell) => {
    if (!wellFormed(spell)) return;
    const alike = known.get(whatItDoes(spell));
    if (alike) alike.push(spell);
    else known.set(whatItDoes(spell), [spell]);
  };
  for (const spell of spellsByIndex?.values() ?? []) add(spell);
  for (const spell of [resurrectionSpell(), sharedCartographySpell(), healOtherSpell(spellsByIndex), ...PATHS.map((p) => signatureSpell(p.id))]) add(spell);
  knowns.set(at, known);
  return known;
}

const recordKeys = new WeakMap();
/** A book spell's key: the one its record gave it, for a made spell the server held, else its own. */
export function bookKey(spell) {
  let key = recordKeys.get(spell);
  if (key == null) recordKeys.set(spell, (key = spellKey(spell)));
  return key;
}

/**
 * A made spell held to the maker's limits, or null for one it could not make. Each number goes to the most its
 * spinner allows (and no lower than 0). Only its name, icon and a made spell's index come with it.
 */
export function heldMadeSpell(spell) {
  const used = spell.effects.filter(real);
  if (used.length > MAX_EFFECTS_PER_SPELL) return null;
  let targets = TARGET_FLAGS_ALL;
  let elements = ELEMENT_FLAGS_MAGIC_ONLY;
  const effects = [];
  for (const e of used) {
    const key = effectKey(e);
    if (!MAKER_KEYS.has(key)) return null;
    targets &= allowedTargetsOf(e.type & 0xff, e.subType & 0xff);
    elements |= allowedElementsOf(e.type & 0xff, e.subType & 0xff);
    const held = { type: e.type, subType: e.subType };
    for (const k of SETTINGS) held[k] = Math.max(0, Math.min(spinnerRange(k, key)[1], Math.trunc(e[k])));
    effects.push(held);
  }
  if (!(targets & flagOfIndex(spell.rangeType)) || !(elements & flagOfIndex(spell.element))) return null;
  const index = Number.isInteger(spell.index) && spell.index < 0 && !isReadyMadeSpellIndex(spell.index) ? spell.index : -1;
  const out = { name: typeof spell.name === 'string' ? spell.name : '', icon: spell.icon | 0, index, rangeType: spell.rangeType, element: spell.element, effects, custom: true };
  recordKeys.set(out, spellKey(spell));
  return out;
}

/**
 * A spell as the server casts it: the record's own when it does what a known spell does, else held as made, else
 * null. A record's spell that names a path's signature (`path`, `index`) is the save's word: it is the known spell it
 * does for `sheet`, its own path's signature first, or the record's with no path's mark.
 */
function bookSpellOf(spell, known, sheet) {
  if (!wellFormed(spell)) return null;
  const alike = known.get(whatItDoes(spell));
  if (!alike) return heldMadeSpell(spell);
  if (alike.includes(spell) || !isSignatureSpell(spell)) return spell;
  return knownFor(alike, sheet) ?? { ...spell, path: null };
}

/**
 * The book a record restores, as the server casts from it for `sheet`: `book`, and the counts of the spells it
 * `dropped` and of the made ones whose numbers it `held` lower.
 */
export function heldBook(spells, spellsByIndex, sheet = null) {
  const known = knownSpells(spellsByIndex);
  const book = [];
  let dropped = 0;
  let held = 0;
  for (const spell of Array.isArray(spells) ? spells : []) {
    const kept = bookSpellOf(spell, known, sheet);
    if (!kept) dropped++;
    else {
      if (kept !== spell && whatItDoes(kept) !== whatItDoes(spell)) held++;
      book.push(kept);
    }
  }
  return { book, dropped, held };
}

/** Of the known spells that do what a spell does, the one it is for `sheet`: its own path's signature spell, else one
 *  that is no path's, else null. With `sold`, only a spell the shops sell. */
function knownFor(alike, sheet, sold = false) {
  if (!alike) return null;
  const ok = (sp) => !sold || soldInShops(sp);
  return alike.find((sp) => isSignatureSpell(sp) && sp.path === sheet?.arcanePath && ok(sp)) ?? alike.find((sp) => !isSignatureSpell(sp) && ok(sp)) ?? null;
}

/**
 * A spell a cast frame carries (gsWire.js readGsCast) for the record `sheet`: `s` the index in `spellsByIndex` of a
 * spell the shops sell, or `m` a made spell. It must have the cast's key `h`. A made one that does what a spell the
 * shops sell does is that spell, its own path's signature first; any other, one the shops never sell among them, is
 * held to the maker's limits. Null when it is none.
 * @param {{ s?: number, m?: { rangeType: number, element: number, effects: object[] } }} cast
 */
export function carriedSpell(cast, h, spellsByIndex, sheet = null) {
  if (cast.s != null) {
    const stock = spellsByIndex?.get(cast.s) ?? null;
    return stock && soldInShops(stock) && bookKey(stock) === h ? stock : null;
  }
  if (!cast.m) return null;
  const spell = { name: '', index: -1, ...cast.m };
  if (spellKey(spell) !== h || !wellFormed(spell)) return null;
  return knownFor(knownSpells(spellsByIndex).get(whatItDoes(spell)), sheet, true) ?? heldMadeSpell(spell);
}
