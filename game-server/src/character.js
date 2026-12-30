// A realm character as the server reads it: the record the account service holds, restored into
// an entity of its own and folded as the client folds it, so the motor's stats are the record's
// and not the client's word. A client may claim a little more than its record (a skill raised since
// its last save), up to CLAIM_ALLOWANCE; a claim past that is held to it. The welcome says what the
// body runs on, so a buff past it goes as movement the server does not replay.
import { playerEntity } from '../../src/characters/playerEntity.js';
import { restorePlayer } from '../../src/systems/save/save.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { motorStats } from '../../src/scenes/shared.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { treeStats, unpackTree } from '../../src/net/firmament/firmamentLaw.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { jumpSpeedMultiplier, isEnhancedJumping, jumpSpellLift, ATHLETICISM_RUN_SCALE, fullStrideOf, walkStrideOf } from '../../src/systems/skills.js';
import { SUPPORT_MOST } from '../../src/systems/loot/supportAffixes.js';
import { readStats } from '../../src/net/gsWire.js';
import { magicFiles } from './magicFiles.js';
import { heldBook } from './spellBook.js';
import { validBonusRecord, ROOM_BONUS_SAVE_VENDOR } from '../../src/systems/roomLoot.js';
import { recordCompanions } from './allyBlows.js';
import { recordSworn } from './swornRecords.js';
import { heldBuffs, toldOff } from './seatBuffs.js';
import { castingLevel } from '../../src/systems/mentorMode.js';
import { effectiveAttribute } from '../../src/systems/attributeSoftcap.js';
import { liveStatTotal } from '../../src/systems/statMods.js';
import { FORTIFY_PER_LEVEL_MAX, SPINNER_RANGES } from '../../src/systems/spell/spellMaker.js';
import { CAST_LEVEL_MAX } from '../../src/net/wire.js';
import { GS_REC_PATH } from '../../src/net/realm/charHome.js';
import { sealGsRec, GS_REC_SIG_HEADER } from '../../src/net/gsRecLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { LYCANTHROPE_SKILLS, LYCANTHROPE_SKILL_MOD, LYCANTHROPE_STATS, LYCANTHROPE_STAT_MOD } from '../../src/systems/lycanthropy.js';
import { VAMPIRE_SKILLS, VAMPIRE_SKILL_MOD, VAMPIRE_STATS, vampireStatAmount } from '../../src/systems/vampirism.js';
import { liveLycanthropy } from '../../src/systems/lycanthropy.js';
import { liveVampirism } from '../../src/systems/racialLive.js';
import { WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { VAMPIRE_CLANS } from '../../src/systems/infection.js';
import { noteSavedPlaces } from './placeCause.js';
import { noteBoats } from './cellPace.js';

/** The folds that register themselves on import; the client loads them all before a save is read. Each is named in a
 *  literal import(), so a walk of the game server's imports (infra/realm/runningCode.mjs) finds every one. */
const FOLDS = [
  () => import('../../src/systems/arcanePowers.js'),
  () => import('../../src/systems/eliteGates/spireVestiges.js'),
  () => import('../../src/systems/firmamentPowers.js'),
  () => import('../../src/systems/legacy/heirloom.js'),
  () => import('../../src/systems/loot/lootPowers.js'),
  () => import('../../src/systems/loot/lootRarity.js'),
  () => import('../../src/systems/martialPowers.js'),
  () => import('../../src/systems/revenant/revenant.js'),
  () => import('../../src/systems/sigil/sigilSetPowers.js'),
  () => import('../../src/systems/specialGems/bodyGems.js'),
];
let folds = null;
/** Every fold loaded, once a thread. */
export const foldsLoaded = () => (folds ??= Promise.all(FOLDS.map((load) => load())));

/** How far past its record a client's claim may go before it is held there: five points of each skill. */
export const CLAIM_ALLOWANCE = Object.freeze({ speed: 5, running: 5, swimming: 5, jump: 0.025, stride: 0, walkStride: 0 });
/** The highest scales a hello may claim: of the run, Athleticism's with the most Long Stride and Wayfinder's, and of
 *  the walk, Long Stride's alone (src/systems/skills.js fullStrideOf, walkStrideOf). */
const STRIDES_MOST = Object.freeze({
  stride: ATHLETICISM_RUN_SCALE + (SUPPORT_MOST.longStride + GEM_EFFECTS.wayfinder.speed) / 100,
  walkStride: 1 + SUPPORT_MOST.longStride / 100,
});

/** A hello's motor stats as the wire reads them (gsWire.js readStats), and the scales of the body's run and walk,
 *  `stride` and `walkStride`, each read only when the hello carries it. */
export function readSeatStats(/** @type {any} */ stats) {
  const strides = Object.entries(STRIDES_MOST)
    .filter(([key]) => Number.isFinite(stats?.[key]))
    .map(([key, most]) => [key, Math.min(most, Math.max(1, stats[key]))]);
  return { ...readStats(stats), ...Object.fromEntries(strides) };
}
const RECORDS_KEPT = 256;
/** A hello waits this long for the account service, then joins on the client's stats. */
export const SEAT_WAIT_MS = 3000;
/** A read the hello stopped waiting for goes on this long, so a late answer still reaches the seat. */
export const SEAT_LATE_MS = 30_000;
/** A hello waits this long for the character's home on the relay, then reads the account service's record. */
export const SEAT_HOME_WAIT_MS = 1500;
const LATE = Symbol('late');
const UNREACHED = Symbol('unreached');

/**
 * A fresh character's sheet, as a save restores onto it. A read of the player's equipment builds its table on the
 * shared entity, and the table holds functions, so it is left out: each sheet builds its own.
 */
function blankSheet() {
  const data = { ...playerEntity };
  delete data.equip;
  return Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), globalThis.structuredClone(data));
}

const NONE = new Set();
/**
 * A curse entry's own table: the skills and attributes it may raise, and by how much at most either way (a number, or
 * a stat's own amount). A werewolf's stand in beast form alone, and an Anthotis vampire's take Intelligence too. A
 * vampire's amount is its share of the sheet's own stat (vampirism.js vampireStatAmount).
 * @param {any} a @param {any} entity
 */
function curseTable(a, entity) {
  if (a.racial === 'lycanthropy') {
    const beast = a.isTransformed === true;
    return { skills: beast ? new Set(LYCANTHROPE_SKILLS) : NONE, skill: LYCANTHROPE_SKILL_MOD, stats: beast ? new Set(LYCANTHROPE_STATS) : NONE, stat: LYCANTHROPE_STAT_MOD };
  }
  if (a.racial !== 'vampirism') return { skills: NONE, skill: 0, stats: NONE, stat: 0 };
  const stats = a.clan === VAMPIRE_CLANS.Anthotis ? [...VAMPIRE_STATS, 'intelligence'] : VAMPIRE_STATS;
  return { skills: new Set(VAMPIRE_SKILLS), skill: VAMPIRE_SKILL_MOD, stats: new Set(stats), stat: (/** @type {string} */ k) => vampireStatAmount(entity, k) };
}

/** A map of mods held to `keys`, each within `most` (a number, or a key's own) either way. */
function clipMods(/** @type {any} */ mods, /** @type {Set<any>} */ keys, /** @type {number | ((k: string) => number)} */ most) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const [k, v] of Object.entries(mods && typeof mods === 'object' ? mods : {})) {
    if (!keys.has(k) && !keys.has(Number(k))) continue;
    const m = typeof most === 'function' ? most(k) : most;
    out[k] = Math.max(-m, Math.min(m, Number(v) || 0)) || 0;
  }
  return out;
}

/**
 * A curse's entry held to its own table (lycanthropy.js, vampirism.js): the page writes the maps its rounds keep, so a
 * forged map raises no roll here past what the curse itself gives. An entry of no known curse raises nothing.
 */
export function clipCurses(/** @type {any} */ entity) {
  for (const a of entity.activeEffects ?? []) {
    if (a?.kind !== 'racialOverride') continue;
    const t = curseTable(a, entity);
    a.skillMods = clipMods(a.skillMods, t.skills, t.skill);
    a.statMods = clipMods(a.statMods, t.stats, t.stat);
  }
}

/**
 * The least metal a blow needs to hurt this character: its curse's own (lycanthropy.js, vampirism.js), silver for a
 * beast or a vampire, iron for a werewolf in its own shape, and none otherwise. The page's told floor is not read.
 */
export function curseMetal(/** @type {any} */ entity) {
  const wolf = liveLycanthropy(entity);
  if (wolf) return wolf.isTransformed === true ? WEAPON_MATERIALS.Silver : WEAPON_MATERIALS.Iron;
  return liveVampirism(entity) ? WEAPON_MATERIALS.Silver : undefined;
}

/**
 * A saved realm character restored onto a fresh sheet, or null when the save does not restore. A realm record is an
 * online character: its mastered skills pass 100 here as on its client, and its own powers count, in its folds as in
 * its blows and casts. The folds must be loaded first (foldsLoaded). A seat's record and a judged act both stand on it.
 * `repairCurses` is the restore's own (save.js restorePlayer).
 * @param {any} snap the save @param {Map<number, any>|null} [spellsByIndex] @param {{ repairCurses?: boolean }} [opts]
 */
export function restoredSheet(snap, spellsByIndex = null, opts = {}) {
  const entity = blankSheet();
  if (!restorePlayer(entity, snap, spellsByIndex, opts)) return null;
  clipCurses(entity);
  entity.minMetalToHit = curseMetal(entity);
  entity._online = true;
  entity.servedPlayer = true;
  computeEnchantmentMods(entity);
  computeEntityMods(entity);
  return entity;
}

/**
 * The sheet a seat's blows are rolled from when its record does not say: a new character with bare hands. It is
 * marked as another machine's player, so no fold meant for the local player runs on the server.
 */
export function stockSheet() {
  const sheet = blankSheet();
  sheet.peer = true;
  return sheet;
}

/** The Fortify its worn pieces cast while held laid on `entity`, for its pace: no save keeps one. @param {any} entity @param {Map<number, any>|null} spellsByIndex */
function layHeldBuffs(entity, spellsByIndex) {
  entity.activeEffects = [...(entity.activeEffects ?? []), ...heldBuffs(entity, spellsByIndex)];
}

/**
 * The most Speed a record's body moves at under a Fortify Speed its page told: the record's own, and the largest made
 * Fortify its own caster or a mate could lay on it.
 * @param {any} entity the sheet, its told Fortify taken off (seatBuffs.js toldOff)
 */
function fortifiedSpeedMost(entity) {
  const casterLevel = Math.max(CAST_LEVEL_MAX, castingLevel(entity));
  const mostFortify = SPINNER_RANGES.magnitudeBaseHigh[1] + FORTIFY_PER_LEVEL_MAX * casterLevel;
  return effectiveAttribute('speed', liveStatTotal(entity, 'speed') + mostFortify);
}

/**
 * The motor stats of a saved realm character, its level, its restored sheet (for the server to roll its blows and
 * judge its casts) and the bonus places of room loot it spent, or null when the save does not restore. A stock spell
 * in its book is the SPELLS.STD record read from the game files at `arena2`. The book is the one the server casts
 * from (spellBook.js heldBook), and `spells` counts the spells it dropped and held. The sheet's powers count as its
 * player's own (`servedPlayer`, ownPowers.js), online. `companions` holds the species of the record's companions, and
 * `sworn` its sworn revenants (swornRecords.js).
 * @param {string} saveText @param {{ arena2?: string|null }} [opts]
 */
export async function recordStats(saveText, { arena2 = null } = {}) {
  await foldsLoaded();
  const spellsByIndex = (await magicFiles({ arena2 }))?.spellsByIndex ?? null;
  let snap = null;
  try {
    snap = JSON.parse(saveText);
  } catch {
    return null;
  }
  let entity = null;
  try {
    entity = restoredSheet(snap, spellsByIndex);
  } catch {
    return null;
  }
  if (!entity) return null;
  // the body's pace is read under the Fortify the page told and its worn pieces hold, so a hasted body is not put
  // back (motorStats answers getters: they are read here, before those entries go)
  layHeldBuffs(entity, spellsByIndex);
  // its full run scale: a piece that slows the run may come off mid-room, and a slower page is never put back
  const live = { ...motorStats(entity), stride: fullStrideOf(entity), walkStride: walkStrideOf(entity) };
  // what the page told of an attribute raised is no roll's: the server's own buffs stand instead (seatBuffs.js)
  toldOff(entity);
  // A Jump spell in the save is the client's to say it moves under, as free movement.
  const jump = jumpSpeedMultiplier(entity) - (isEnhancedJumping(entity) ? jumpSpellLift(entity) : 0);
  const { book, dropped, held } = heldBook(entity.spells, spellsByIndex, entity);
  entity.spells = book;
  entity.peer = true;
  const lootSpent = validBonusRecord(snap?.modData?.[ROOM_BONUS_SAVE_VENDOR]);
  // where the save says the character stood and laid its anchor, which explains a placement there (placeCause.js)
  noteSavedPlaces(entity, snap);
  // and whether it holds a boat, which carries its body in the open country (cellPace.js)
  noteBoats(entity, snap);
  const spells = { dropped, held };
  return { speed: Math.min(live.speed, fortifiedSpeedMost(entity)), running: live.running, swimming: live.swimming, jump, stride: live.stride, walkStride: live.walkStride, level: entity.level, sheet: entity, spells, lootSpent, companions: recordCompanions(snap), sworn: recordSworn(snap) };
}

/**
 * A restored character's top speeds in metres a second (systems/sheetPace.js paceOfSheet: the run on foot, the
 * gallop on the best horse there is, the speed its jump leaves the ground at), by the game's own formulas. Its live
 * stats go in, so what it wears, the effects on it and its powers count as they do on its page. With `firm`, its sky
 * as the account service packs it, so do a star's Speed and Running (firmamentPowers.js servedSky), and with
 * `spellsByIndex`, SPELLS.STD, what its worn pieces cast while held.
 * @param {any} entity a sheet as restoredSheet answers it @param {string | null} [firm] @param {Map<number, any>|null} [spellsByIndex]
 */
export function recordPace(entity, firm = null, spellsByIndex = null) {
  layHeldBuffs(entity, spellsByIndex);
  if (firm) {
    entity.servedSky = treeStats(unpackTree(firm));
    computeEntityMods(entity);
  }
  return paceOfSheet(entity);
}

/**
 * A seat's record under the character's sky, `firm` the tree packed as the account service keeps it (null: none, or
 * the Firmament shut to the account). The sheet is folded again under it (firmamentPowers.js servedSky), so its
 * attributes, skills and armour are its page's, and the record's motor stats are read again, so a star's Speed and
 * Running hold no body back. The sheet's guards, blows, casts and layer read the same sky (`servedSky`). A record
 * already under that sky is left as it is. Answers the record.
 * @param {any} record as recordStats answers it @param {unknown} firm
 */
export function wearSky(record, firm) {
  const sheet = record?.sheet;
  const packed = typeof firm === 'string' && firm ? firm : null;
  if (!sheet || (sheet.skyFirm ?? null) === packed) return record;
  const was = { ...motorStats(sheet) };
  sheet.skyFirm = packed;
  sheet.servedSky = packed ? treeStats(unpackTree(packed)) : null;
  computeEntityMods(sheet);
  // what the sky moved of each motor stat, on the record's own
  const live = motorStats(sheet);
  for (const k of /** @type {const} */ (['speed', 'running', 'swimming'])) if (Number.isFinite(record[k])) record[k] += live[k] - was[k];
  return record;
}

/**
 * The stats a shadow runs on: the client's claim, each held to its record plus the allowance.
 * A lower claim stands, since a slowed character is slower than its record. `over` names the
 * stats the claim went past. A stat the claim does not carry is left out.
 */
export function boundStats(claim, record) {
  if (!record) return { stats: claim, over: [] };
  const stats = {};
  const over = [];
  for (const k of /** @type {const} */ (['speed', 'running', 'swimming', 'jump', 'stride', 'walkStride'])) {
    if (claim[k] == null) continue;
    if (record[k] == null) {
      stats[k] = claim[k];
      continue;
    }
    const most = record[k] + CLAIM_ALLOWANCE[k];
    stats[k] = Math.min(claim[k], most);
    if (claim[k] > most) over.push(`${k} ${claim[k]} > ${most}`);
  }
  return { stats, over };
}

/**
 * Reads a seat's record: from the character's home on the relay (`homeUrl`) while it holds the character, since its
 * save is the newest, else from the account service's `/v1/gs/seat` with the player's own token. A record is restored once
 * a save and kept, so a player who moves room is not restored again. A seat in a player's house asks the service too,
 * for the pieces taken out of it. When the service is not reached, the record kept stands. A refusal stands none and
 * says `refused`: a client can make the service refuse its read, and the record kept may be older than the realm's. A
 * read past `waitMs` answers what it has and hands the answer in later as `late`. Null when nothing has a record. The
 * home's read is sealed under `passKey` (GS_PASS_KEY) with the seat's nonce, its account and the wall clock, so the
 * home folds the uses of the seat that read it last (src/net/realm/ownSeats.js). The home answers no other read, so
 * without the key, or a seat's nonce and account, only the service is asked.
 */
export function createSeatSource({ url, homeUrl = null, arena2 = null, fetch = globalThis.fetch, log = () => {}, waitMs = SEAT_WAIT_MS, passKey = null }) {
  const sealKey = passKey ? importGsPassKey(passKey).catch(() => null) : Promise.resolve(null);
  /** @type {Map<string, { seq: number, rev?: string, stats: object }>} */
  const records = new Map();
  /** Keeps a record as the character's newest, and answers its stats. */
  const hold = (character, entry) => {
    records.delete(character);
    records.set(character, entry);
    if (records.size > RECORDS_KEPT) records.delete(records.keys().next().value);
    return entry.stats;
  };
  /** Keeps a restored record unless a newer save of the character is kept already, and answers the newest. */
  const keep = (character, seq, stats) => {
    const newest = records.get(character);
    if (newest && newest.seq > seq) return newest.stats;
    if (!stats) return null;
    return hold(character, { seq, stats });
  };
  const restored = async (ci, text) => {
    const read = await recordStats(text, { arena2 });
    if (read?.spells.dropped || read?.spells.held) log(`seat: ${ci}'s record: ${read.spells.dropped} spells dropped, ${read.spells.held} held to the spell maker's limits`);
    return read;
  };
  /**
   * The home's record, kept by the revision the home names its save by, or null: no home holds the character, none
   * answered in time, or its save does not read. Its number is the vault's the save stands on, so a later answer of
   * the service replaces it only once a newer save landed there.
   */
  const fromHome = async (ci, kept, nonce, account) => {
    const key = nonce && account ? await sealKey : null;
    if (!key) return null;
    let answer = null;
    try {
      const read = { ci, s: account, seat: nonce, at: Date.now() };
      const sig = await sealGsRec(key, read);
      const res = await fetch(`${homeUrl}${GS_REC_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [GS_REC_SIG_HEADER]: sig },
        body: JSON.stringify({ ...(kept?.rev ? { rev: kept.rev } : {}), ...read }),
        signal: globalThis.AbortSignal.timeout(SEAT_HOME_WAIT_MS),
      });
      // a relay without homes answers 404, and the service's record is then the only one
      if (!res.ok) {
        if (res.status !== 404) log(`seat: the home answered ${res.status}`);
        return null;
      }
      answer = await res.json();
    } catch (e) {
      log(`seat: the home is not reached (${e?.message ?? e})`);
      return null;
    }
    if (answer?.held !== true || !Number.isSafeInteger(answer.seq) || typeof answer.rev !== 'string') return null;
    // the sky the home holds for the character: the vault's, handed it with the save
    if (kept?.rev === answer.rev) wearSky(kept.stats, answer.firm);
    if (kept?.rev === answer.rev) return hold(ci, { seq: answer.seq, rev: answer.rev, stats: kept.stats });
    if (typeof answer.save !== 'string') return null;
    const read = wearSky(await restored(ci, answer.save), answer.firm);
    return read ? hold(ci, { seq: answer.seq, rev: answer.rev, stats: read }) : null;
  };
  const ask = async (tok, ci, home, kept) => {
    let answer = null;
    try {
      const res = await fetch(`${url}/v1/gs/seat`, {
        method: 'POST',
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify({ tok, ...(kept ? { seq: kept.seq } : {}), ...(home ? { home } : {}) }),
        signal: globalThis.AbortSignal.timeout(SEAT_LATE_MS),
      });
      if (!res.ok) {
        log(`seat: the account service answered ${res.status}`);
        return { record: null, hidden: null, refused: true };
      }
      answer = await res.json();
    } catch (e) {
      log(`seat: the account service is not reached (${e?.message ?? e})`);
      return UNREACHED;
    }
    if (!answer || typeof answer !== 'object') return { record: null, hidden: null };
    let record = null;
    if (ci && Number.isSafeInteger(answer.seq)) {
      const newest = records.get(ci);
      if (newest && newest.seq >= answer.seq) record = newest.stats;
      else if (kept?.seq === answer.seq) record = kept.stats;
      else if (typeof answer.save === 'string') record = keep(ci, answer.seq, await restored(ci, answer.save));
      // the character's sky as the service keeps it, beside its save
      wearSky(record, answer.firm);
    }
    return { record, hidden: Array.isArray(answer.hidden) ? answer.hidden.filter((k) => typeof k === 'string') : null };
  };
  /** The service's read, waited on for `waitMs` at most. */
  const fromService = async (tok, ci, home, kept) => {
    const asked = ask(tok, ci, home, kept);
    let timer = null;
    const waited = new Promise((resolve) => (timer = setTimeout(resolve, waitMs, LATE)));
    const first = await Promise.race([asked, waited]);
    clearTimeout(timer);
    const held = kept ? { record: kept.stats, hidden: null } : null;
    if (first === UNREACHED) return held;
    if (first !== LATE) return first;
    return { record: held?.record ?? null, hidden: null, late: asked.then((answer) => (answer === UNREACHED ? null : answer), () => null) };
  };
  const source = async (tok, ci, home = null, nonce = null, account = null) => {
    const kept = ci ? records.get(ci) : null;
    if (!homeUrl || !ci) return fromService(tok, ci, home, kept);
    // the pieces taken out of a player's house are the service's alone, so a seat in one asks it beside the home
    const beside = home ? fromService(tok, ci, home, kept) : null;
    const record = await fromHome(ci, kept, nonce, account);
    if (!record) return beside ?? fromService(tok, ci, home, kept);
    return { record, hidden: beside ? ((await beside)?.hidden ?? null) : null };
  };
  /**
   * The home's record again, for a seat it asked to read it (seatReread.js), sealed with the seat's nonce. Null with no
   * `passKey`, or when the home holds no save, and the record kept when its save is the same.
   */
  source.reread = (/** @type {string} */ ci, /** @type {string} */ nonce, /** @type {string} */ account) =>
    homeUrl && passKey ? fromHome(ci, records.get(ci) ?? null, nonce, account) : Promise.resolve(null);
  return source;
}
