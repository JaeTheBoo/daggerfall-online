// @ts-check
// The server's fields (net/realm/saveOwners.js SERVER_FIELDS) written into the live character. Each is read as the
// save's restore reads it (save/save.js restorePlayer), so a value the home or the judge answers lands as a load would
// land it. A change to the class, a path or a mastery folds the character's mods at once, as the rules' doors do.
import { SERVER_FIELDS, bareCareer, sameValue } from '../net/realm/saveOwners.js';
import { isPathId } from './arcanePaths.js';
import { isMartialPathId } from './martialPaths.js';
import { computeEntityMods } from './entityMods.js';
import { spellRecordOfIndex } from './loot/loot.js';
import { seedCustomSpellIndex } from './spell/spellMaker.js';

/** @typedef {(entity: any, v: any, key: string) => void} FieldSetter */

/** @type {FieldSetter} */
const copy = (entity, v, key) => {
  entity[key] = v;
};
/** @type {FieldSetter} */
const yes = (entity, v, key) => {
  entity[key] = v === true;
};
/** @type {FieldSetter} */
const count = (entity, v, key) => {
  entity[key] = Number.isSafeInteger(v) ? v : 0;
};

/** How each server field is written into the character. */
export const FIELD_SETTERS = /** @type {Readonly<Record<string, FieldSetter>>} */ (
  Object.freeze({
    race: copy,
    raceId: copy,
    careerIndex: copy,
    // the restore keeps the live class when the save has none, and a class never carries the save's path mirrors
    career: (entity, v) => {
      if (v && typeof v === 'object' && !Array.isArray(v)) entity.career = { .../** @type {any} */ (bareCareer(v)) };
    },
    reflexes: copy,
    biographyResistDiseaseMod: copy,
    biographyResistMagicMod: copy,
    biographyAvoidHitMod: copy,
    biographyResistPoisonMod: copy,
    biographyFatigueMod: copy,
    biographyReactionMod: copy,
    masteredSkills: (entity, v) => {
      entity.masteredSkills = Array.isArray(v) ? v.filter(Number.isInteger) : [];
    },
    arcanePath: (entity, v) => {
      entity.arcanePath = isPathId(v) ? v : null;
    },
    martialPath: (entity, v) => {
      entity.martialPath = isMartialPathId(v) ? v : null;
    },
    // the restore mints an id for a save with none; a live character keeps the one it plays under
    characterId: (entity, v) => {
      if (typeof v === 'string' && v) entity.characterId = v;
    },
    legacyChoice: copy,
    pathPrompted: yes,
    martialPrompted: yes,
    loanAmnesty: count,
    binderGift: count,
    walletGift: count,
    lockpickGift: count,
    portalGift: count,
    portalBookGift: count,
    // a stock spell is its SPELLS.STD index: the record it names, or held as a number while the table loads
    spells: (entity, v) => {
      if (!Array.isArray(v)) return;
      /** @type {unknown[]} */
      const pending = [];
      entity.spells = v
        .map((s) => {
          if (typeof s === 'object' && s !== null) return s;
          const found = spellRecordOfIndex(s);
          if (!found) pending.push(s);
          return found;
        })
        .filter(Boolean);
      entity.spellsPending = pending;
      seedCustomSpellIndex(entity.spells);
    },
  })
);

/** The fields the mods' folds read: a change to one folds them again. */
const FOLDED = Object.freeze(['career', 'masteredSkills', 'arcanePath', 'martialPath']);

/**
 * Writes each server field of `set` into `entity`, as the restore reads it. A key the table does not name is skipped.
 * Answers the fields whose value changed.
 * @param {any} entity @param {unknown} set @returns {string[]}
 */
export function applyServerFields(entity, set) {
  /** @type {string[]} */
  const moved = [];
  if (!entity || !set || typeof set !== 'object' || Array.isArray(set)) return moved;
  for (const [key, v] of Object.entries(/** @type {Record<string, unknown>} */ (set))) {
    if (!Object.hasOwn(SERVER_FIELDS, key) || !Object.hasOwn(FIELD_SETTERS, key)) continue;
    const was = entity[key];
    FIELD_SETTERS[key](entity, v, key);
    if (!sameValue(was, entity[key])) moved.push(key);
  }
  if (moved.some((key) => FOLDED.includes(key))) computeEntityMods(entity);
  return moved;
}
