// The book the realm keeps for a record (a boot answers it) and the book a seat casts from. Each entry is written back
// clean, as an honest book holds it: the live curse's copy of its record, a record's copy or a known spell's, or a made
// spell held to the maker's limits. Only a name, an icon and the no-icon mark come from the entry, so no entry keeps a
// price or a mark of its own, and a spell no shop sells stands only as the live curse's. A spell that is no spell (its
// effects no list of whole effects) is dropped, and so is a made one the maker could not make. A held spell keeps the
// key its record gave it, so a client's cast still names it.
import { spellKey, SPELL_EFFECT_KEYS, GS_BOOK_MAX } from '../../src/net/gsWire.js';
import { canonical } from '../../src/net/realm/saveOwners.js';
import { spellNameOk, iconOk, SPELL_RENAME_MAX } from '../../src/net/realm/actKinds.js';
import { soldInShops } from '../../src/systems/spell/spellMaker.js';
import { madeSpellHeld, madeByMaker, whatItDoes } from '../../src/systems/spell/madeSpell.js';
import { liveCurseGrant, nextMadeIndex } from '../../src/systems/spell/spellActs.js';
import { resurrectionSpell } from '../../src/systems/resurrect.js';
import { sharedCartographySpell } from '../../src/systems/party/partyMap.js';
import { signatureSpell } from '../../src/systems/signatureSpells.js';
import { PATHS, isSignatureSpell } from '../../src/systems/arcanePaths.js';
import { healOtherSpell } from '../../src/systems/chargen.js';
import { RRI_SPELLS } from '../../src/systems/roleplayRealismItems/rriSpells.js';
import { VAMPIRE_BASE_SPELLS, VAMPIRE_CLAN_SPELLS } from '../../src/systems/vampirism.js';
import { LYCANTHROPY_SPELL_ID } from '../../src/systems/lycanthropy.js';

/** The longest effects list a spell may hold, empty slots and all. No record of SPELLS.STD or a mod holds more than 3. */
export const BOOK_EFFECTS_MAX = 8;
/** The highest range and element a spell names: Area at Range, and Magic. */
const RANGE_MAX = 4;
const ELEMENT_MAX = 4;
/** The numbers past the type and subtype: each one a spinner of the maker's. */
const SETTINGS = SPELL_EFFECT_KEYS.slice(2);
/** Every stock spell a curse grants: the three every vampire has, each clan's own, and the werebeast's. */
const CURSE_SPELL_IDS = new Set([...VAMPIRE_BASE_SPELLS, ...Object.values(VAMPIRE_CLAN_SPELLS).flat(), LYCANTHROPY_SPELL_ID]);

const inRange = (n, most) => Number.isInteger(n) && n >= 0 && n <= most;

/** Whether `spell` is a spell at all: a range, an element, and a list of whole effects with at least one real one. An
 *  empty slot (type -1) needs no numbers, for no cast reads them. */
export function wellFormed(spell) {
  if (!spell || typeof spell !== 'object' || !inRange(spell.rangeType, RANGE_MAX) || !inRange(spell.element, ELEMENT_MAX)) return false;
  const effects = spell.effects;
  if (!Array.isArray(effects) || effects.length > BOOK_EFFECTS_MAX || !effects.some((e) => e?.type >= 0)) return false;
  return effects.every(
    (e) => e && typeof e === 'object' && Number.isInteger(e.type) && Number.isInteger(e.subType) && (e.type < 0 || SETTINGS.every((k) => Number.isFinite(e[k]))),
  );
}

const NO_FILES = {};
const knowns = new WeakMap();
/**
 * The spells the game hands out, by what each does: those in `spellsByIndex` (SPELLS.STD and the mods'), the
 * ready-made ones, and the nine a newborn's book starts with (rriSpells.js). Each entry lists every spell that does it,
 * for two paths' signature spells may do the same.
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
  const readyMade = [resurrectionSpell(), sharedCartographySpell(), healOtherSpell(spellsByIndex), ...PATHS.map((p) => signatureSpell(p.id))];
  for (const spell of [...readyMade, ...Object.values(RRI_SPELLS)]) add(spell);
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

/** The book entries that are made spells, as heldMadeSpell answered them. */
const madeEntries = new WeakSet();

/**
 * A made spell held to the maker's limits (src/systems/spell/madeSpell.js), or null for one it could not make,
 * keyed as its record keyed it.
 */
export function heldMadeSpell(spell) {
  const out = madeSpellHeld(spell);
  if (out) {
    recordKeys.set(out, spellKey(spell));
    madeEntries.add(out);
  }
  return out;
}

/**
 * Gives each made spell of `book` an index no other entry holds, and answers the lowest it gave, or null for none. The
 * hotbar and the readied spell name a spell by its index, so two spells under one index cast as one. A made spell
 * with no index of its own, or one that a stock or known spell or an earlier made spell holds, takes the next made
 * index (nextMadeIndex). The first made spell under an index keeps it.
 * @param {any[]} book the cleaned entries, changed in place @param {unknown} lastMadeIndex the save's
 * @returns {number | null}
 */
function ownMadeIndices(book, lastMadeIndex) {
  const takenIndices = new Set(book.filter((spell) => !madeEntries.has(spell)).map((spell) => spell.index));
  let nextIndex = null;
  let lowestGiven = null;
  for (const spell of book) {
    if (!madeEntries.has(spell)) continue;
    if (spell.index != null && !takenIndices.has(spell.index)) {
      takenIndices.add(spell.index);
      continue;
    }
    nextIndex ??= nextMadeIndex({ spells: book, lastMadeIndex });
    lowestGiven = nextIndex--;
    spell.index = lowestGiven;
    takenIndices.add(lowestGiven);
  }
  return lowestGiven;
}

/** `base` with the entry's own name, icon and no-icon mark, each where a book may hold it, and its custom mark. */
function touched(base, spell) {
  const out = { ...base };
  if (spellNameOk(spell.name, SPELL_RENAME_MAX)) out.name = spell.name;
  if (iconOk(spell.icon)) out.icon = spell.icon;
  if (typeof spell.noIcon === 'boolean') out.noIcon = spell.noIcon;
  if (spell.custom === true) out.custom = true;
  return out;
}

/** A stock record as an entry holds it: the shared record when the entry is no other, else a copy the save keeps whole. */
function stockCopy(record, spell) {
  if (spell === record) return record;
  const out = touched(record, spell);
  return canonical(out) === canonical(record) ? record : { ...out, custom: true };
}

/**
 * An entry as an honest book holds it, or null for none. One with the live curse's tag and one of its indices is the
 * curse's copy of that record. One that does what the record at its index does is that record's copy, and a record no
 * shop sells stands only so. One that does what a known spell at its index does is that spell's copy. Else it is a made
 * spell the maker could make, held, or else the spell the shops sell that does what it does, or else a made spell held.
 * @param {{ tag: string, ids: number[], copy: (record: any) => any } | null} grant the live curse's (liveCurseGrant)
 */
function cleanSpell(spell, known, spellsByIndex, grant) {
  const at = Number.isSafeInteger(spell?.index) ? spellsByIndex?.get(spell.index) : null;
  const record = wellFormed(at) ? at : null;
  if (grant && spell?.tag === grant.tag && grant.ids.includes(spell.index)) return record ? touched(grant.copy(record), spell) : null;
  if (!wellFormed(spell)) return null;
  const does = whatItDoes(spell);
  if (record && whatItDoes(record) === does) return soldInShops(record) ? stockCopy(record, spell) : null;
  const alike = known.get(does);
  const twin = alike?.find((sp) => sp.index === spell.index);
  if (twin) return spell === twin ? twin : touched(twin, spell);
  if (madeByMaker(spell)) return heldMadeSpell(spell);
  const sold = knownFor(alike, null);
  return sold && soldInShops(sold) ? touched(sold, spell) : heldMadeSpell(spell);
}

/**
 * A spell as the server casts it for `sheet`: the entry as an honest book holds it (cleanSpell), else null. A path's
 * signature spell is the save's word: it is the known spell it does for `sheet`, its own path's signature first, or
 * the entry's with no path's mark.
 */
function bookSpellOf(spell, known, spellsByIndex, sheet, grant) {
  const kept = cleanSpell(spell, known, spellsByIndex, grant);
  if (!kept || !isSignatureSpell(kept)) return kept;
  return knownFor(known.get(whatItDoes(kept)), sheet) ?? { ...kept, path: null };
}

/**
 * The book a record restores, as the server casts from it for `sheet`: `book`, and the counts of the spells it
 * `dropped` and of the made ones whose numbers it `held` lower. It holds GS_BOOK_MAX spells at most, each made spell
 * under an index of its own (ownMadeIndices), as the boot's book has them.
 */
export function heldBook(spells, spellsByIndex, sheet = null) {
  const known = knownSpells(spellsByIndex);
  const grant = sheet ? liveCurseGrant(sheet) : null;
  const list = Array.isArray(spells) ? spells : [];
  const book = [];
  let dropped = 0;
  let held = 0;
  for (const spell of list) {
    const kept = book.length < GS_BOOK_MAX ? bookSpellOf(spell, known, spellsByIndex, sheet, grant) : null;
    if (!kept) dropped++;
    else {
      if (kept !== spell && wellFormed(spell) && whatItDoes(kept) !== whatItDoes(spell)) held++;
      book.push(kept);
    }
  }
  ownMadeIndices(book, sheet?.lastMadeIndex);
  return { book, dropped, held };
}

/**
 * The book the realm keeps for a record, which a boot answers: each entry as an honest book holds it (cleanSpell), the
 * live curse's read off `entity`, and GS_BOOK_MAX spells at most. Each made spell stands under an index of its own
 * (ownMadeIndices), and `entity.lastMadeIndex` goes down to the lowest index given, so no later spell takes it.
 */
export function storedBook(spells, spellsByIndex, entity = null) {
  const known = knownSpells(spellsByIndex);
  const grant = entity ? liveCurseGrant(entity) : null;
  const book = [];
  for (const spell of Array.isArray(spells) ? spells : []) {
    if (book.length >= GS_BOOK_MAX) break;
    const kept = cleanSpell(spell, known, spellsByIndex, grant);
    if (kept) book.push(kept);
  }
  const given = ownMadeIndices(book, entity?.lastMadeIndex);
  if (entity && given != null) entity.lastMadeIndex = given;
  return book;
}

/** Of the known spells that do what a spell does, the one it is for `sheet`: its own path's signature spell, else one
 *  that is no path's, else null. */
function knownFor(alike, sheet) {
  if (!alike) return null;
  return alike.find((sp) => isSignatureSpell(sp) && sp.path === sheet?.arcanePath) ?? alike.find((sp) => !isSignatureSpell(sp)) ?? null;
}

/**
 * A spell a cast frame carries (gsWire.js readGsCast) when the seat's book holds none with its key: a curse's stock
 * spell alone, for a curse caught since the seat's record was read. `m` must make the cast's key `h` and do what a
 * stock spell some curse grants does, one the shops sell, and that spell is the one cast. Null for any other: the
 * seat casts only what its record's book holds.
 * @param {{ s?: number, m?: { rangeType: number, element: number, effects: object[] } }} cast
 */
export function carriedSpell(cast, h, spellsByIndex) {
  if (!cast.m) return null;
  const spell = { name: '', index: -1, ...cast.m };
  if (spellKey(spell) !== h || !wellFormed(spell)) return null;
  const alike = knownSpells(spellsByIndex).get(whatItDoes(spell)) ?? [];
  return alike.find((sp) => CURSE_SPELL_IDS.has(sp.index) && spellsByIndex?.get(sp.index) === sp && soldInShops(sp)) ?? null;
}
