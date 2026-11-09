// @ts-check
// A newborn realm character's spellbook at its first save. Online, creation hands every character the book Roleplay &
// Realism: Items gives its career's skills (rriSpells.js assignSkillSpellbook), a stock class and a custom one alike:
// the mod is the room's whole online, and its starting spellbook ships on. The server keeps the book from the first
// save on (saveOwners.js), so a spell slipped in here would stay. The save holds a classic spell as its SPELLS.STD
// index and the mod's own spells whole, so the book is judged with no game files.
import { assignSkillSpellbook } from '../../systems/roleplayRealismItems/rriSpells.js';

/** SPELLS.STD as the judge needs it: each classic spell the mod picks, by its index alone. */
const CLASSIC_BY_INDEX = Object.freeze({ get: (/** @type {number} */ index) => ({ index }) });

const listOf = (/** @type {unknown} */ v) => (Array.isArray(v) ? v : []);

/** Whether `entry` does what the mod's spell `spell` does: its index, range, element and each effect's numbers. A
 *  name or an icon may differ. @param {any} entry @param {any} spell */
function sameSpell(entry, spell) {
  if (!entry || typeof entry !== 'object' || entry.index !== spell.index) return false;
  if (entry.rangeType !== spell.rangeType || entry.element !== spell.element) return false;
  const effects = entry.effects;
  if (!Array.isArray(effects) || effects.length !== spell.effects.length) return false;
  return spell.effects.every((/** @type {any} */ e, /** @type {number} */ i) =>
    Object.keys(e).every((k) => effects[i]?.[k] === e[k]),
  );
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
