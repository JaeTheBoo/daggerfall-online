// @ts-check
// The server's fields (net/realm/saveOwners.js SERVER_FIELDS) written into the live character. Each is read as the
// save's restore reads it (save/save.js restorePlayer), so a value the home or the judge answers lands as a load would
// land it. A change to the class, a path, a mastery or the stats folds the character's mods at once, as the rules' doors
// do, and a change to the level, the stats or the maximum health reads the online health layer again. A change to the
// level, a sum or the reads works the level owed out again (levelUpAct.js settleTold). A skill's three lists are
// written slot by slot (SLOT_FIELDS): a checkpoint's answer writes the server's slots, an act's every slot it moved.
import {
  SERVER_FIELDS,
  SERVER_SKILL_SLOTS,
  SLOT_VALUES,
  bareCareer,
  canonical,
  sameValue,
  slotField,
} from '../net/realm/saveOwners.js';
import { isPathId } from './arcanePaths.js';
import { isMartialPathId } from './martialPaths.js';
import { computeEntityMods } from './entityMods.js';
import { refreshOnlineLayer } from './renownLayer.js';
import { spellRecordOfIndex } from './loot/loot.js';
import { seedCustomSpellIndex, lastMadeIndexOf } from './spell/spellMaker.js';
import { settleTold } from './levelUpAct.js';
import { sharedClockOn, ownMinutes, setOwnMinutes, floorWorldMinutesToSave } from './worldTick.js';
import { setSyntheticTimeIncrease } from './effectBroker.js';
import { nightDue } from './rest/restAct.js';
import { heldOf, heldWaits } from '../net/realm/heldClock.js';
import { tellHeldWaits } from './heldWaits.js';
import { keptListsOf } from './skillSwapKept.js';
import { padRegionTable, blankAccount, blankHouse, copyHouseSlot } from './banking.js';
import { storedRewardBook } from '../net/realm/rewardBook.js';
import { heldPageField } from '../net/realm/saveOwners.js';
import { seaFightsCopy } from '../net/realm/saveOwners.js';
import { HELD_SETTERS } from './heldFieldSetters.js';
import { imprintChargesRead } from './loot/lootImprint.js';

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
/** A sum or a bar: a finite number (a swap can leave a fraction); anything else leaves the value standing.
 * @type {FieldSetter} */
const finite = (entity, v, key) => {
  if (Number.isFinite(v)) entity[key] = v;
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
    level: (entity, v) => {
      if (Number.isSafeInteger(v) && v >= 1) entity.level = v;
    },
    // a fresh copy, as the restore takes it
    stats: (entity, v) => {
      if (v && typeof v === 'object' && !Array.isArray(v)) entity.stats = { .../** @type {any} */ (v) };
    },
    // the live property's setter writes the raw maximum (chargen.js defineLiveMaxHealth), and health stays under it
    maxHealth: (entity, v) => {
      if (!Number.isFinite(v)) return;
      entity.maxHealth = v;
      if (Number.isFinite(entity.health) && entity.health > entity.maxHealth) entity.health = entity.maxHealth;
    },
    startingLevelUpSkillSum: finite,
    currentLevelUpSkillSum: finite,
    levelingSystem: copy,
    levelProgress: finite,
    levelRollUp: finite,
    lastMadeIndex: (entity, v) => {
      entity.lastMadeIndex = lastMadeIndexOf(v);
    },
    oghmaRead: count,
    lastSkillCheckTime: finite,
    timeOfLastSkillTraining: finite,
    // the home tells a clock only where it kept its own, and the page's clock moves only forward on it, so a clock told
    // never pulls an honest page back. This page did not live the minutes it moves: the broker's next window runs them
    // shielded, as a fast travel's, so the sun and holy ground do not burn every round of the step at once.
    classicMinutes: (_entity, v) => {
      if (!sharedClockOn() || typeof v !== 'number' || !(v >= 0 && v < 2 ** 31) || !(v > ownMinutes())) return;
      setSyntheticTimeIncrease(true);
      setOwnMinutes(v);
    },
    // the world's clock is the realm's: a minute told is the lowest the page's saves stamp, and the sky stays
    worldMinutes: (_entity, v) => floorWorldMinutesToSave(v),
    // a night the page slept stays slept: a stamp told that is older, or would open a night again, is left
    restNightAt: (entity, v) => {
      if (!Number.isSafeInteger(v) || v < 0) return;
      if (Number.isFinite(entity.restNightAt) && v < entity.restNightAt) return;
      if (!nightDue(entity, ownMinutes()) && nightDue({ restNightAt: v }, ownMinutes())) return;
      entity.restNightAt = v;
    },
    // the page keeps no held clock, only its waits
    held: (_entity, v) => {
      const held = heldOf(v);
      if (held) tellHeldWaits(heldWaits(held));
    },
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
    swappedFrom: (entity, value) => {
      entity.swappedFrom = keptListsOf(value);
    },
    // the bank's and the ship's fields, each padded or left out as a load reads them
    bankAccounts: (entity, v) => {
      const rows = Array.isArray(v) ? v.filter((a) => a && typeof a === 'object') : [];
      entity.bankAccounts = padRegionTable(rows.map((a) => ({ ...a })), blankAccount);
    },
    houses: (entity, v) => {
      const rows = Array.isArray(v) ? v.filter((h) => h && typeof h === 'object') : [];
      entity.houses = padRegionTable(rows.map(copyHouseSlot), blankHouse);
    },
    ownedShip: (entity, v) => {
      entity.ownedShip = v === 0 || v === 1 ? v : -1;
    },
    shipCrossed: (entity, v) => {
      if (v === true) entity.shipCrossed = true;
      else delete entity.shipCrossed;
    },
    loanHeldDue: (entity, v) => {
      if (Number.isSafeInteger(v) && v > 0) entity.loanHeldDue = v;
      else delete entity.loanHeldDue;
    },
    sceneDecorPaid: (entity, v) => {
      if (v && typeof v === 'object' && !Array.isArray(v) && Object.keys(v).length) entity.sceneDecorPaid = { ...v };
      else delete entity.sceneDecorPaid;
    },
    // the paid services': the coven's prince of the day as the restore copies it, the rooms each a fresh record, and
    // the book with its parts, or none
    daedraSummonDay: (entity, v) => {
      entity.daedraSummonDay = Number.isSafeInteger(v) ? v : undefined;
    },
    daedraSummonIndex: (entity, v) => {
      entity.daedraSummonIndex = Number.isSafeInteger(v) ? v : undefined;
    },
    rentedRooms: (entity, v) => {
      entity.rentedRooms = Array.isArray(v) ? v.filter((r) => r && typeof r === 'object' && !Array.isArray(r)).map((r) => ({ ...r })) : [];
    },
    rewardBook: (entity, v) => {
      const book = storedRewardBook(v);
      if (book) entity.rewardBook = book;
      else delete entity.rewardBook;
    },
    // the yard's record (systems/yardActs.js): each ship and the goods' counts a fresh copy, an empty one for none
    yardShips: (entity, v) => {
      entity.yardShips = Array.isArray(v) ? v.filter((s) => s && typeof s === 'object').map((s) => ({ ...s, ...(s.r ? { r: { ...s.r } } : {}) })) : [];
    },
    yardCargo: (entity, v) => {
      entity.yardCargo = v && typeof v === 'object' && !Array.isArray(v) ? { ...v } : {};
    },
    yardCharts: (entity, v) => {
      entity.yardCharts = Array.isArray(v) ? v.filter((c) => Array.isArray(c)).map((c) => [c[0], c[1]]) : [];
    },
    yardJobs: (entity, v) => {
      entity.yardJobs = Array.isArray(v) ? v.filter((c) => Array.isArray(c)).map((c) => [c[0], c[1], c[2], c[3]]) : [];
    },
    seaFights: (entity, v) => {
      entity.seaFights = seaFightsCopy(v);
    },
    // the imprints held (loot/lootImprint.js), a fresh record. Null is a home whose record has no count yet: the page
    // keeps the one its load counted from the codex, since an empty record sent back would be taken as the count
    imprintCharges: (entity, v) => {
      if (v != null) entity.imprintCharges = imprintChargesRead(v);
    },
  })
);

/** The fields the mods' folds read: a change to one folds them again. */
const FOLDED = Object.freeze(['career', 'masteredSkills', 'arcanePath', 'martialPath', 'stats']);
/** The fields the online health layer reads (renownLayer.js): a change to one reads it again, health kept. */
const LAYERED = Object.freeze(['level', 'stats', 'maxHealth']);
/** The fields the level owed is read from, with the reads: a change to one settles the latches again. The online sum
 *  is read from the skills (advancement.js heldSum). */
const LEVELED = Object.freeze(['level', 'startingLevelUpSkillSum', 'currentLevelUpSkillSum', 'oghmaRead', 'skills']);

/**
 * Slot field `key` of `v` written into the character: the server's slots, or with `all` each slot `v` holds. A slot
 * that holds no value its field takes stays as it stands. @param {any} entity @param {string} key @param {unknown} v
 * @param {boolean} all
 */
export function writeSlots(entity, key, v, all) {
  if (!Array.isArray(v)) return;
  const list = Array.isArray(entity[key]) ? entity[key] : (entity[key] = []);
  for (const i of all ? v.keys() : SERVER_SKILL_SLOTS) {
    if (!SLOT_VALUES[key](v[i])) continue;
    while (list.length <= i) list.push(0);
    list[i] = v[i];
  }
}

/**
 * Writes each server field of `set` into `entity`, as the restore reads it. A key the table does not name is skipped.
 * A slot field writes the server's slots, or with `all` (an act's answer) each slot. Answers the fields whose value
 * changed.
 * @param {any} entity @param {unknown} set @param {{ all?: boolean }} [o] @returns {string[]}
 */
export function applyServerFields(entity, set, { all = false } = {}) {
  /** @type {string[]} */
  const moved = [];
  if (!entity || !set || typeof set !== 'object' || Array.isArray(set)) return moved;
  const readBefore = Number.isSafeInteger(entity.oghmaRead) ? entity.oghmaRead : 0;
  for (const [key, v] of Object.entries(/** @type {Record<string, unknown>} */ (set))) {
    if (slotField(key)) {
      const was = canonical(entity[key]);
      writeSlots(entity, key, v, all);
      if (canonical(entity[key]) !== was) moved.push(key);
      continue;
    }
    // a held group's page field, the server's while it holds it (saveOwners.js holdPageFields)
    if (heldPageField(key) && Object.hasOwn(HELD_SETTERS, key)) HELD_SETTERS[key](entity, v);
    if (heldPageField(key) && Object.hasOwn(HELD_SETTERS, key)) moved.push(key);
    if (!Object.hasOwn(SERVER_FIELDS, key) || !Object.hasOwn(FIELD_SETTERS, key)) continue;
    const was = entity[key];
    FIELD_SETTERS[key](entity, v, key);
    if (!sameValue(was, entity[key])) moved.push(key);
  }
  if (moved.some((key) => FOLDED.includes(key))) computeEntityMods(entity);
  if (moved.some((key) => LAYERED.includes(key))) refreshOnlineLayer(entity, { keepHealth: true });
  if (moved.some((key) => LEVELED.includes(key))) settleTold(entity, readBefore);
  return moved;
}
