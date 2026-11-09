// @ts-check
// A newborn realm character's spellbook at its first save. Online, creation hands every character the book Roleplay &
// Realism: Items gives its career's skills (rriSpells.js assignSkillSpellbook), a stock class and a custom one alike:
// the mod is the room's whole online, and its starting spellbook ships on. The server keeps the book from the first
// save on (saveOwners.js), so a spell slipped in here would stay. The save holds a classic spell as its SPELLS.STD
// index and the mod's own spells whole, so the book is judged with no game files.
import { assignSkillSpellbook } from '../../systems/roleplayRealismItems/rriSpells.js';
import { spellNameOk, iconOk, SPELL_RENAME_MAX } from './actKinds.js';

/** SPELLS.STD as the judge needs it: each classic spell the mod picks, by its index alone. */
const CLASSIC_BY_INDEX = Object.freeze({ get: (/** @type {number} */ index) => ({ index }) });

const listOf = (/** @type {unknown} */ v) => (Array.isArray(v) ? v : []);
/** The marks an edited copy carries beside the record's own fields (spellActs.js editBookSpell). */
const COPY_MARKS = Object.freeze(['custom', 'noIcon']);
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** Whether `got` holds exactly the keys of `want`, each with the same value. @param {any} got @param {any} want */
const sameRecord = (got, want) =>
  record(got) &&
  Object.keys(got).length === Object.keys(want).length &&
  Object.keys(want).every((k) => got[k] === want[k]);

/**
 * Whether `entry` is the mod's spell `spell` as a book holds it: the record's own fields and no other, each the same,
 * and each effect the record's. A name (1 to SPELL_RENAME_MAX characters) and an icon (one the pickers show) may
 * differ, and an edited copy's marks are true or false. @param {any} entry @param {any} spell
 */
function sameSpell(entry, spell) {
  if (!record(entry) || !spellNameOk(entry.name, SPELL_RENAME_MAX) || !iconOk(entry.icon)) return false;
  for (const k of Object.keys(entry)) {
    if (COPY_MARKS.includes(k) ? typeof entry[k] !== 'boolean' : !Object.hasOwn(spell, k)) return false;
  }
  for (const k of Object.keys(spell)) {
    if (k !== 'name' && k !== 'icon' && k !== 'effects' && entry[k] !== spell[k]) return false;
  }
  const effects = entry.effects;
  if (!Array.isArray(effects) || effects.length !== spell.effects.length) return false;
  return spell.effects.every((/** @type {any} */ e, /** @type {number} */ i) => sameRecord(effects[i], e));
}

/**
 * Why a newborn's book is none creation gives, or null: 'book' when an entry is no spell creation hands this career,
 * or one more than it hands. The book may hold fewer, in any order. A save with no book holds none.
 * @param {any} save
 */
export function birthBookRefusal(save) {
  const book = save?.spells;
  if (book == null) return null;
  if (!Array.isArray(book)) return 'book';
  const career = { primarySkills: listOf(save.career?.primarySkills), majorSkills: listOf(save.career?.majorSkills) };
  const left = assignSkillSpellbook(career, CLASSIC_BY_INDEX);
  for (const entry of book) {
    const at = left.findIndex((spell) =>
      spell.rri === true ? sameSpell(entry, spell) : typeof entry === 'number' && entry === spell.index,
    );
    if (at < 0) return 'book';
    left.splice(at, 1);
  }
  return null;
}
