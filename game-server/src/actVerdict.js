// What the judge of the realm acts (actJudge.js) answers one request. The save is restored onto a fresh online sheet,
// as a seat's record is (character.js restoredSheet), the act's rule runs on it (src/systems/realmActRules.js, the
// page's own) and the sheet is saved again. An act answers only the server fields it may change (ACT_KINDS). A boot
// runs no rule and answers every server field, as this build's restore and save write them, once it has converted the
// leveling (bootLeveling). Its book is the one the server keeps: the live curse's spells, and each entry written back
// as an honest book holds it, or dropped (spellBook.js storedBook). The save's version is the page's word, so the save
// is read as this build's; and an act's rule reads the character's id from the request, the home's own, so the page
// never picks the dice a rule seeds. Every restore, rule and boot runs as an online page (asOnlinePage), so a price, a
// cap or an account reads the online numbers. A money act answers its gold as coin and paper apart (`own`); a boot
// runs the loan pass and, once each, crosses the deeds the server never recorded and carries the fleet into its record.
import { TextDecoder } from 'node:util';
import { createHash } from 'node:crypto';
import { SERVER_FIELDS } from '../../src/net/realm/saveOwners.js';
import { ACT_KINDS, BOOT_KIND, actValid, goldKind } from '../../src/net/realm/actKinds.js';
import { STANDING_KIND } from '../../src/net/realm/actKinds.js';
import { questStood, regardGiven, raidStood } from '../../src/systems/guildActs.js';
import { initiationJoined } from '../../src/systems/guildActs.js';
import { regardMovesOf } from './questRegard.js';
import { LEGAL_KIND } from '../../src/net/realm/actKinds.js';
import { legalStood } from './legalStood.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { forgiveLoans, foldEmpireAccounts, callInEmpireDebt, settleOverdueLoan, calculateMaxBankLoan, hasLoan } from '../../src/systems/banking.js';
import { accountsOf, bankPurseOf } from '../../src/systems/bankActs.js';
import { asOnlinePage, stockReady } from './lootRolls.js';
import { stockRolledBody } from './stockRolls.js';
import { STOCK_ROLL_KIND } from '../../src/net/realm/stockBook.js';
import { runActRule } from '../../src/systems/realmActRules.js';
import { snapshotPlayer, SAVE_VERSION } from '../../src/systems/save/save.js';
import { crossLeveling, crossDeeds } from '../../src/systems/realmCustoms.js';
import { usesVirtueLeveling, levelBarProgress, LEVELUP_TOTAL } from '../../src/systems/oblivionLeveling.js';
import { atLevelCap } from '../../src/systems/levelCap.js';
import { restoredSheet, foldsLoaded, recordPace } from './character.js';
import { PACE_KIND } from '../../src/net/realm/stepLaw.js';
import { PLACE_KIND } from '../../src/net/realm/leapLaw.js';
import { PIXEL_GROUND_KIND, DUNGEON_GROUND_KIND } from '../../src/net/realm/groundLaw.js';
import { groundBody, dungeonGroundBody } from './groundJudge.js';
import { REGION_LAND_KIND, LODE_SITES_KIND } from '../../src/net/realm/landLaw.js';
import { landBody, lodeSitesBody } from './landJudge.js';
import { QUEST_ROLL_KIND } from '../../src/net/realm/questBook.js';
import { questRolledBody } from './questRolls.js';
import { QUEST_GEAR_KIND } from '../../src/net/realm/questBook.js';
import { questGearBody } from './questGear.js';
import { SPOIL_ROLL_KIND } from '../../src/net/realm/spoilBook.js';
import { spoilRolledBody } from './spoilRolls.js';
import { vaultDungeonsReady } from './delveVaultRoll.js';
import { earnedGroundReady } from './earnedRolls.js';
import { MADE_ROLL_KIND } from '../../src/net/realm/madeGrant.js';
import { madeMintedBody } from './madeMints.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';
import { magicFiles } from './magicFiles.js';
import { storedBook } from './spellBook.js';
import { curseSpells } from '../../src/systems/spell/spellActs.js';
import { setShopSky } from '../../src/systems/spell/spellPrices.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { judgePlacesSetup } from './judgePlaces.js';
import { setChapterSheet } from '../../src/systems/chapterAct.js';
import { setEnemyGemShare } from '../../src/net/enemyGemShare.js';
import { TRAINING_HOURS } from '../../src/systems/guild/guildServiceActions.js';
import { RR_INTENSIVE_DAYS } from '../../src/systems/roleplayRealism/rrRealism.js';
import { piecesAnswered } from '../../src/net/realm/actKinds.js';
import { craftRead, craftMoved } from '../../src/net/realm/craftBook.js';
import { fleetCarried } from '../../src/systems/fleetCarried.js';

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
/** What an act's field the save leaves out when it is empty says to the home: it is gone (save.js restore reads each
 *  as none), so a due date paid off or a refund spent is never kept from before. */
const EMPTY_OF = Object.freeze({ loanHeldDue: 0, sceneDecorPaid: Object.freeze({}), shipCrossed: false });
/** An act's set, each of its fields the save left out said empty. @param {any} snap @param {readonly string[]} keys */
function actSet(snap, keys) {
  const set = setOf(snap, keys);
  for (const key of keys) if (set[key] === undefined && Object.hasOwn(EMPTY_OF, key)) set[key] = globalThis.structuredClone(EMPTY_OF[key]);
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

/** The gold `after` holds past `before`, coin and paper apart, each left out when it did not move. @param {{ c: number, p: number }} before @param {{ c: number, p: number }} after */
export function goldMove(before, after) {
  const c = after.c - before.c;
  const p = after.p - before.p;
  return { ...(c ? { c } : {}), ...(p ? { p } : {}) };
}

/**
 * The boot's loan pass on the save, before it is restored: the amnesty once, then every branch's gold folded into the
 * Empire's account, and the deeds the server never recorded crossed once (`held.dx`, which the home marks). Answers
 * what it did, for the log. @param {any} save
 */
export function bootBank(save) {
  const forgiven = forgiveLoans(save);
  const folded = foldEmpireAccounts(save);
  const crossed = save.held?.dx === 1 ? [] : crossDeeds(save);
  // the decor in a crossed room was paid before the server recorded any: it refunds nothing
  if (save.held?.dx !== 1) save.sceneDecorPaid = {};
  return { forgiven: forgiven?.forgiven ?? 0, folded: folded?.gold ?? 0, crossed: crossed.length };
}

/**
 * The boot's loan pass on the restored sheet: a loan from before the held clock falls due as many held minutes on as
 * it had sky minutes left; the Empire calls in what it would not lend, from the accounts, then the purse and its
 * letters; and a loan past its held due date is settled from every account, else defaulted. The row's due date shows
 * the held due date on the sky's clock. Answers what it did. @param {any} entity @param {any} save
 */
export function bootLoans(entity, save) {
  const accounts = accountsOf(entity);
  const minutes = Number.isSafeInteger(save.held?.minutes) ? save.held.minutes : 0;
  const sky = Number.isFinite(save.classicMinutes) ? Math.floor(save.classicMinutes) : 0;
  const loans = () => accounts.flatMap((a, r) => (hasLoan(accounts, r) ? [r] : []));
  if (loans().length && !(entity.loanHeldDue > 0)) {
    const left = Math.min(...loans().map((r) => accounts[r].loanDueDate || sky)) - sky;
    entity.loanHeldDue = minutes + Math.max(0, Math.floor(left));
  }
  const purse = bankPurseOf(entity);
  const call = callInEmpireDebt(accounts, purse, { cap: calculateMaxBankLoan(entity.level ?? 1, true), nowMinutes: sky, online: true });
  let defaulted = 0;
  const due = call.unpaid.length > 0 || (entity.loanHeldDue > 0 && minutes >= entity.loanHeldDue);
  for (const r of due ? loans() : []) if (settleOverdueLoan(accounts, r, purse, { online: true }).kind === 'defaulted') defaulted++;
  if (!loans().length) delete entity.loanHeldDue;
  else for (const r of loans()) accounts[r].loanDueDate = sky + Math.max(0, entity.loanHeldDue - minutes);
  return { called: call.called, paid: call.paid, owed: call.owed, defaulted };
}

/**
 * What a thread loads once for every act: the folds, and the stock spells off the game's files at `arena2`, which the
 * client's loader puts where the spell acts read them, as a page's does (a shop's stock, a curse's spells). A shop
 * reads the sky's calendar, which the server has as the sky's law at its own clock. The places a seat names and the
 * world a journey crosses are read off the same files (judgePlaces.js).
 */
export async function judgeSetup({ arena2 = null } = {}) {
  await foldsLoaded();
  const spellsByIndex = (await magicFiles({ arena2 }))?.spellsByIndex ?? null;
  setShopSky(() => skyClassicMinutes(Date.now()));
  const places = judgePlacesSetup({ arena2 });
  // the continent past the Bay, so a board there names the beasts the page's names (earnedRolls.js)
  if (places) await earnedGroundReady();
  // and a delve vault's dungeon laid there as its room is, for the vault's pile (delveVaultRoll.js)
  if (places) vaultDungeonsReady(places.files);
  // a place's stock is rolled with the page's loot hooks and the books' prices (stockRolls.js)
  if (arena2) await stockReady({ arena2 });
  return { spellsByIndex, places };
}

/** What the main thread tells every thread besides its acts (actPool.js post), by name: the chapter sheet, and the share
 *  of the enemies' gems. */
const POSTS = Object.freeze({ chapters: setChapterSheet, gemShare: setEnemyGemShare });

/** A post from the main thread, held where the rules read it; a name this build does not know is let go. @param {string} name @param {unknown} value */
export function judgePost(name, value) {
  if (Object.hasOwn(POSTS, name)) POSTS[/** @type {keyof typeof POSTS} */ (name)](value);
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
 * and id for the log line, `refused` when the rule said no and `note` when it threw. Never the save. `dayRoll` is the
 * day's roll the main thread read for a delve vault's room (vaultDayRoll.js), never the body's own.
 * @param {Uint8Array} bytes
 * @param {{ spellsByIndex?: Map<number, any>|null, dayRoll?: ?{ day: number, roll: object } }} [ctx]
 */
export function judgeBody(bytes, { spellsByIndex = null, dayRoll = null } = {}) {
  let m = null;
  try {
    m = JSON.parse(decoder.decode(bytes));
  } catch {
    m = null;
  }
  // a place's stock, which reads no save
  if (record(m) && m.k === STOCK_ROLL_KIND && m.save === undefined) return stockRolledBody(m);
  // where a place room stands on the map, which reads no save either
  if (record(m) && m.k === PLACE_KIND && m.save === undefined) return placedBody(m);
  // a map pixel's ground, as the account service asks it at a harvest: no save either
  if (record(m) && m.k === PIXEL_GROUND_KIND && m.save === undefined) return groundBody(m);
  // and a dungeon's ground by its id, at a dungeon vein's harvest
  if (record(m) && m.k === DUNGEON_GROUND_KIND && m.save === undefined) return dungeonGroundBody(m);
  // a region's land and the day's Motherlode sites, as the account service asks them for its writs and its clock
  if (record(m) && m.k === REGION_LAND_KIND && m.save === undefined) return landBody(m);
  if (record(m) && m.k === LODE_SITES_KIND && m.save === undefined) return lodeSitesBody(m);
  // a quest's items minted on a home's seed, which reads no save: the home says the level it holds
  if (record(m) && m.k === QUEST_ROLL_KIND && m.save === undefined) return questRolledBody(m);
  // a receipt's spoils rolled at the level the home holds, which reads no save either
  if (record(m) && m.k === SPOIL_ROLL_KIND && m.save === undefined) return spoilRolledBody(m, dayRoll);
  // what the account service made, minted for a home that verified its word: no save either
  if (record(m) && m.k === MADE_ROLL_KIND && m.save === undefined) return madeMintedBody(m);
  if (!record(m) || !record(m.save)) return { status: 400, body: SHAPE, k: '?', id: '-' };
  // a character's own top speeds, which run no rule and change nothing
  if (m.k === PACE_KIND) return asOnlinePage(() => paced(m.save, idOf(m.id), spellsByIndex, m.firm));
  const k = kindOf(m.k);
  const id = idOf(m.id);
  const boot = m.k === BOOT_KIND;
  // a regard the home heard, which no page asks
  if (m.k === STANDING_KIND) return asOnlinePage(() => stood(m, id, spellsByIndex));
  // a questline's ending gear, fitted to the character the save restores (questGear.js)
  if (m.k === QUEST_GEAR_KIND) return asOnlinePage(() => questGearBody(m, id, spellsByIndex));
  // and the legal standing a cause the home heard moves (legalStood.js)
  if (m.k === LEGAL_KIND) return asOnlinePage(() => legalStood(m, id));
  if (!boot && !actValid({ k: m.k, a: m.a })) return { status: 400, body: SHAPE, k, id };
  // a book read without the records would lose its stock spells' places
  if (!boot && !spellsByIndex && ACT_KINDS[m.k].keys.includes('spells')) return { status: 503, body: NO_FILES, k, id };
  return asOnlinePage(() => judged(m, k, id, boot, spellsByIndex));
}

/**
 * The map pixel of the place room `m.room` names, from the game's files (judgePlaces.js), as a character's home asks
 * it to know where a landing stands (leapLaw.js). A room the files do not place answers `{ ok: false }`. @param {any} m
 */
function placedBody(m) {
  const p = typeof m.room === 'string' && m.room.length <= 200 ? actPlaceOf({ at: m.room }) : null;
  const at = p ? p.mapPixel : null;
  const body = at ? { ok: true, at: [at.x, at.y] } : { ok: false, why: 'place' };
  return { status: 200, body, k: PLACE_KIND, id: '-' };
}

/**
 * A save's pace (character.js recordPace) as the relay's rooms ask it for their step watch: the save restored as a
 * seat's record is, so what the character wears and the effects on it count, and its sky with them where the home
 * hands one (`firm`, the tree packed as the account service keeps it).
 * @param {any} save @param {string} id @param {Map<number, any>|null} spellsByIndex @param {unknown} [firm]
 */
function paced(save, id, spellsByIndex, firm = null) {
  let entity = null;
  try {
    entity = restoredSheet({ ...save, v: SAVE_VERSION }, spellsByIndex);
  } catch {
    entity = null;
  }
  if (!entity) return { status: 400, body: UNREAD, k: PACE_KIND, id };
  try {
    return { status: 200, body: { ok: true, ...recordPace(entity, typeof firm === 'string' ? firm : null, spellsByIndex) }, k: PACE_KIND, id };
  } catch (e) {
    return { status: 500, body: FAILED, k: PACE_KIND, id, note: e?.name ?? 'Error' };
  }
}

/**
 * The minutes an act of kind `k` spends on its character's clock, whose magic rounds its seat is credited (judgedGifts.js):
 * a hall's session its three hours and an intensive one its four days more (trainAct.js), a quest's lesson TrainPc's three
 * hours (DFU TrainPc.cs, RaiseTime of SecondsPerHour * 3). Any other act spends none. @param {unknown} k @param {any} a
 */
export function sessionMinutes(k, a) {
  if (k === 'lesson') return TRAINING_HOURS * 60;
  if (k === 'train') return TRAINING_HOURS * 60 + (a?.x === 1 ? RR_INTENSIVE_DAYS * 24 * 60 : 0);
  return 0;
}

/**
 * The name of a session's gift: a hash of the home's seed for it (homeActs.js seededArgs), which a page that asks again
 * after a lost answer asks on, and the next session does not. The seed itself stays with the judge. Undefined for an
 * act with no seed. @param {any} a
 */
export function giftIdOf(a) {
  return typeof a?.r === 'string' && a.r ? createHash('sha256').update(`gift:${a.r}`).digest('hex').slice(0, 24) : undefined;
}

/** One request judged as an online page. @param {any} m @param {string} k @param {string} id @param {boolean} boot @param {Map<number, any>|null} spellsByIndex */
function judged(m, k, id, boot, spellsByIndex) {
  let entity = null;
  let bank = null;
  /** @type {number | null} the ships the boot carried into the record, where the home asked it to (`fx`) */
  let fleet = null;
  try {
    if (boot) {
      bootLeveling(m.save);
      bank = bootBank(m.save);
      if (m.a?.fx === 1) fleet = fleetCarried(m.save);
    }
    // an act reads the curse as the save holds it, so a cure's book is the cure's (a boot repairs, as a page's load)
    entity = restoredSheet({ ...m.save, v: SAVE_VERSION }, spellsByIndex, { repairCurses: boot });
  } catch {
    entity = null;
  }
  if (!entity) return { status: 400, body: UNREAD, k, id };
  try {
    const before = countGold(entity);
    if (boot) {
      const loans = bootLoans(entity, m.save);
      const own = goldMove(before, countGold(entity));
      // the home marks the fleet carried by this count's being here, so a ship it adds after is never carried
      const report = { ...bank, ...loans, ...(fleet === null ? {} : { fleet }) };
      return { status: 200, body: { ok: true, set: bootSet(entity, spellsByIndex), ...(Object.keys(own).length ? { own } : {}), report }, k, id };
    }
    if (typeof m.id === 'string' && m.id) entity.characterId = m.id;
    // a craft's pieces are read before its rule runs, so its answer carries what the rule moved (craftBook.js)
    const pieces = piecesAnswered(m.k) ? craftRead(entity) : null;
    const r = runActRule(entity, m.k, m.a);
    if (!r.ok) return { status: 200, body: { ok: false, why: r.text }, k, id, refused: true };
    const own = goldKind(m.k) ? goldMove(before, countGold(entity)) : {};
    const pc = pieces ? craftMoved(pieces, entity) : null;
    const set = actSet(snapshotPlayer(entity, {}), ACT_KINDS[m.k].keys);
    // a journey's minutes, which the home puts on the held clock
    const hm = m.k === 'journey' && Number.isSafeInteger(r.minutes) ? { hm: r.minutes } : {};
    // and the journey the rooms hear of beside the answer: its minutes, whether it rested at inns, and the pixel it
    // goes to, where its live seat's landing has a cause (actJudge.js)
    const trip = hm.hm !== undefined ? { trip: { minutes: hm.hm, cautious: m.a?.sp === 1, ...(Array.isArray(m.a?.to) ? { to: [m.a.to[0], m.a.to[1]] } : {}) } } : {};
    // and a session's hours, whose rounds its character's seat is given beside the answer (actJudge.js onGift)
    const minutes = sessionMinutes(m.k, m.a);
    const named = giftIdOf(m.a);
    const gift = minutes > 0 ? { gift: { minutes, ...(named ? { id: named } : {}) } } : {};
    // a court's record for its page and its trial for the home, and the refill its exits give the live seat (courtActs.js)
    const court = courtAnswer(r);
    if (r.fill === 1) gift.gift = { ...gift.gift, fill: 1 };
    return { status: 200, body: { ok: true, set, ...(Object.keys(own).length ? { own } : {}), ...hm, ...(pc ? { pc } : {}), ...court }, k, id, ...trip, ...gift };
  } catch (e) {
    return { status: 500, body: FAILED, k, id, note: e?.name ?? 'Error' };
  }
}

/** A court act's record (`cr`) and trial (`tr`) as its answer carries them, or nothing. @param {any} r */
const courtAnswer = (r) => ({ ...(r.court && typeof r.court === 'object' ? { cr: r.court } : {}), ...(r.trial && typeof r.trial === 'object' ? { tr: r.trial } : {}) });

/** The regard a home heard (actKinds.js STANDING_KIND), on the save it holds: its faction store after. @param {any} m @param {string} id @param {Map<number, any>|null} spellsByIndex */
function stood(m, id, spellsByIndex) {
  let entity = null;
  try {
    entity = restoredSheet({ ...m.save, v: SAVE_VERSION }, spellsByIndex);
  } catch {
    entity = null;
  }
  if (!entity) return { status: 400, body: UNREAD, k: STANDING_KIND, id };
  try {
    // a success's regard to the questor, then what the script's line or the questline's ending names (questRegard.js)
    const won = m.a?.q !== undefined && questStood(entity, m.a.q);
    const given = regardGiven(entity, (dict) => regardMovesOf(m.a, dict));
    // and a raid's cleanse the relay's cell credited, in the region it names (raidRegard.js)
    const raided = m.a?.rd !== undefined && raidStood(entity, m.a.rd);
    // and a guild's initiation the home holds the steps of, whose success is the only door into its guild
    if (m.a?.j !== undefined && initiationJoined(entity, m.a.j)) return { status: 200, body: { ok: true, set: actSet(snapshotPlayer(entity, {}), ['factionRep', 'guildMemberships']) }, k: STANDING_KIND, id };
    if (!won && !given && !raided) return { status: 200, body: { ok: false, why: 'standing' }, k: STANDING_KIND, id, refused: true };
    return { status: 200, body: { ok: true, set: actSet(snapshotPlayer(entity, {}), ['factionRep']) }, k: STANDING_KIND, id };
  } catch (e) {
    return { status: 500, body: FAILED, k: STANDING_KIND, id, note: e?.name ?? 'Error' };
  }
}
