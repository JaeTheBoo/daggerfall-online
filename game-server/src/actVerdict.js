// What the judge of the realm acts (actJudge.js) answers one request. The save is restored onto a fresh online sheet,
// as a seat's record is (character.js restoredSheet), the act's rule runs on it (src/systems/realmActRules.js, the
// page's own) and the sheet is saved again. An act answers only the server fields it may change (ACT_KINDS). A boot
// runs no rule and answers every server field, as this build's restore and save write them, once it has converted the
// leveling (bootLeveling). Its book is the one the server keeps: the live curse's spells, and each entry written back
// as an honest book holds it, or dropped (spellBook.js storedBook). The save's version is the page's word, so the save
// is read as this build's; and an act's rule reads the character's id from the request, the home's own, so the page
// never picks the dice a rule seeds.
import { TextDecoder } from 'node:util';
import { SERVER_FIELDS } from '../../src/net/realm/saveOwners.js';
import { ACT_KINDS, BOOT_KIND, actValid } from '../../src/net/realm/actKinds.js';
import { runActRule } from '../../src/systems/realmActRules.js';
import { snapshotPlayer, SAVE_VERSION } from '../../src/systems/save/save.js';
import { crossLeveling } from '../../src/systems/realmCustoms.js';
import { usesVirtueLeveling, levelBarProgress, LEVELUP_TOTAL } from '../../src/systems/oblivionLeveling.js';
import { atLevelCap } from '../../src/systems/levelCap.js';
import { restoredSheet, foldsLoaded } from './character.js';
import { magicFiles } from './magicFiles.js';
import { storedBook } from './spellBook.js';
import { curseSpells } from '../../src/systems/spell/spellActs.js';
import { setShopSky } from '../../src/systems/spell/spellPrices.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';

const SERVER_KEYS = Object.freeze(Object.keys(SERVER_FIELDS));
const SHAPE = Object.freeze({ ok: false, why: 'shape' });
const UNREAD = Object.freeze({ ok: false, why: 'save' });
const NO_FILES = Object.freeze({ ok: false, why: 'files' });
const FAILED = Object.freeze({ ok: false, why: 'error' });
const decoder = new TextDecoder();

const record = (v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** The act's kind for the log line, or `?` for none. */
const kindOf = (k) => (typeof k === 'string' && (k === BOOT_KIND || Object.hasOwn(ACT_KINDS, k)) ? k : '?');
/** The request's id for the log line, kept to a short word. */
const idOf = (id) => (typeof id === 'string' || Number.isSafeInteger(id) ? String(id).replace(/[^\w.:-]/g, '').slice(0, 40) : '') || '-';

/** The values `snap` holds of `keys`, and no other. */
function setOf(snap, keys) {
  const set = {};
  for (const key of keys) if (snap[key] !== undefined) set[key] = snap[key];
  return set;
}

/**
 * The boot's conversion, on the save before it is restored: every realm character onto the classic leveling, its level
 * read again from its sums (realmCustoms.js crossLeveling). The saved latch is the page's word, so the crossing reads
 * the level owed from the sums alone: on the Oblivion rules, a full bar below the cap. @param {any} save
 */
export function bootLeveling(save) {
  save.readyToLevelUp = usesVirtueLeveling(save) && !atLevelCap(save) && levelBarProgress(save) >= LEVELUP_TOTAL;
  save.pendingLevel = null;
  save.pendingBonusPool = null;
  return crossLeveling(save);
}

/**
 * What a thread loads once for every act: the folds, and the stock spells off the game's files at `arena2`, which the
 * client's loader puts where the spell acts read them, as a page's does (a shop's stock, a curse's spells). A shop
 * reads the sky's calendar, which the server has as the sky's law at its own clock.
 */
export async function judgeSetup({ arena2 = null } = {}) {
  await foldsLoaded();
  const spellsByIndex = (await magicFiles({ arena2 }))?.spellsByIndex ?? null;
  setShopSky(() => skyClassicMinutes(Date.now()));
  return { spellsByIndex };
}

/** A boot's answer: every server field, the book as the server keeps it. With no spell records the book is left out. @param {any} entity @param {Map<number, any>|null} spellsByIndex */
function bootSet(entity, spellsByIndex) {
  if (spellsByIndex) {
    curseSpells(entity);
    entity.spells = storedBook(entity.spells, spellsByIndex, entity);
    entity.spellsPending = [];   // with the records read, an index none of them answers is no spell
  }
  const set = setOf(snapshotPlayer(entity, {}), SERVER_KEYS);
  if (!spellsByIndex) delete set.spells;
  return set;
}

/**
 * The answer to one request's body, `{ id, k, a, save }` as JSON bytes: its `status` and `body`, with the act's kind
 * and id for the log line, `refused` when the rule said no and `note` when it threw. Never the save.
 * @param {Uint8Array} bytes @param {{ spellsByIndex?: Map<number, any>|null }} [ctx]
 */
export function judgeBody(bytes, { spellsByIndex = null } = {}) {
  let m = null;
  try {
    m = JSON.parse(decoder.decode(bytes));
  } catch {
    m = null;
  }
  if (!record(m) || !record(m.save)) return { status: 400, body: SHAPE, k: '?', id: '-' };
  const k = kindOf(m.k);
  const id = idOf(m.id);
  const boot = m.k === BOOT_KIND;
  if (!boot && !actValid({ k: m.k, a: m.a })) return { status: 400, body: SHAPE, k, id };
  // a book read without the records would lose its stock spells' places
  if (!boot && !spellsByIndex && ACT_KINDS[m.k].keys.includes('spells')) return { status: 503, body: NO_FILES, k, id };
  let entity = null;
  try {
    if (boot) bootLeveling(m.save);
    // an act reads the curse as the save holds it, so a cure's book is the cure's (a boot repairs, as a page's load)
    entity = restoredSheet({ ...m.save, v: SAVE_VERSION }, spellsByIndex, { repairCurses: boot });
  } catch {
    entity = null;
  }
  if (!entity) return { status: 400, body: UNREAD, k, id };
  try {
    if (boot) return { status: 200, body: { ok: true, set: bootSet(entity, spellsByIndex) }, k, id };
    if (typeof m.id === 'string' && m.id) entity.characterId = m.id;
    const r = runActRule(entity, m.k, m.a);
    if (!r.ok) return { status: 200, body: { ok: false, why: r.text }, k, id, refused: true };
    return { status: 200, body: { ok: true, set: setOf(snapshotPlayer(entity, {}), ACT_KINDS[m.k].keys) }, k, id };
  } catch (e) {
    return { status: 500, body: FAILED, k, id, note: e?.name ?? 'Error' };
  }
}
