// @ts-check
// Who owns each top-level field of a realm character's save. The page writes its client fields freely. The server
// keeps its own: a checkpoint that changes one is answered with the server's value, and only an act the judge ran
// or the field's rule moves it. A field whose system is not under the server yet keeps the page's word (PAGE_FIELDS,
// a list that only shrinks). A field in no list is the server's, so a new field is refused until it is placed. The
// skills' three lists have an owner for each slot (SLOT_FIELDS), since a skill moves once every source of it has a check.
// No game rule lives here: the home (server/src/characterHome.js) merges with it, and the judge answers acts. The
// bounds a judge's answer keeps are shapes, not rules: a value outside them is none this build writes.
import { LEVEL_CAP } from '../../systems/levelCap.js';
import { STAT_KEYS_ORDER, MAX_STAT_VALUE } from '../../systems/statMods.js';
import { sharedClassicMinutes } from '../wire.js';
import { heldOf, newHeld, nightHeldOpen, heldNight } from './heldClock.js';
import { rewardBookOk } from './rewardBook.js';
import { guildRepsOver } from './guildReps.js';
import { standingHeld, allRepsOver } from './standingReps.js';

/**
 * How a server field moves at a checkpoint: `act` by an act alone, `once` from unset to set, `rises` only up, `clock`
 * as a clock runs (whole minutes, never back), `night` up once the held clock allows a night, `book` by the page's
 * delete, swap and sort alone (bookWithin), and `falls` by the page's entries ending sooner or going (fallsWithin).
 */
export const FIELD_RULES = Object.freeze(['act', 'once', 'rises', 'clock', 'night', 'book', 'falls']);

/** The server's fields and each one's rule. @type {Readonly<Record<string, 'act' | 'once' | 'rises' | 'clock' | 'night' | 'book' | 'falls'>>} */
export const SERVER_FIELDS = Object.freeze({
  race: 'act',
  raceId: 'act',
  careerIndex: 'act',
  career: 'act',
  reflexes: 'act',
  biographyResistDiseaseMod: 'act',
  biographyResistMagicMod: 'act',
  biographyAvoidHitMod: 'act',
  biographyResistPoisonMod: 'act',
  biographyFatigueMod: 'act',
  biographyReactionMod: 'act',
  masteredSkills: 'act',
  arcanePath: 'act',
  martialPath: 'act',
  level: 'act',
  stats: 'act',
  maxHealth: 'act',
  startingLevelUpSkillSum: 'act',
  currentLevelUpSkillSum: 'act',
  levelingSystem: 'act',
  levelProgress: 'act',
  levelRollUp: 'act',
  lastMadeIndex: 'act',
  swappedFrom: 'act',
  // the raise's and training's game minutes: the acts write them, and training's gate reads the held clock (heldClock.js)
  lastSkillCheckTime: 'act',
  timeOfLastSkillTraining: 'act',
  // the bank, the deeds and the ship: their acts (actKinds.js) and the boot's loan pass write them. A loan falls due on
  // the held clock (loanHeldDue), and a deed's or cabin's decor refunds only what the server recorded (sceneDecorPaid)
  bankAccounts: 'act',
  houses: 'act',
  ownedShip: 'act',
  shipCrossed: 'act',
  loanAmnesty: 'act',
  loanHeldDue: 'act',
  sceneDecorPaid: 'act',
  // the paid services (systems/serviceActs.js): a coven's prince of the day and the book of counts, keys and answers
  // are their acts' alone; a rented room the page may sleep down or let go, never lengthen
  daedraSummonDay: 'act',
  daedraSummonIndex: 'act',
  rewardBook: 'act',
  rentedRooms: 'falls',
  characterId: 'once',
  legacyChoice: 'once',
  pathPrompted: 'once',
  martialPrompted: 'once',
  binderGift: 'rises',
  walletGift: 'rises',
  lockpickGift: 'rises',
  portalGift: 'rises',
  portalBookGift: 'rises',
  oghmaRead: 'rises',
  classicMinutes: 'clock',
  worldMinutes: 'clock',
  restNightAt: 'night',
  // only the home writes it (heldClock.js), and the page never sends it
  held: 'act',
  spells: 'book',
  // the yard's ships and the exchange's goods the server sold the character (systems/yardActs.js): their acts alone
  yardShips: 'act',
  yardCargo: 'act',
  // the treasure charts read into the server's record, and whether each one's cache is raised (systems/naval/seaActs.js)
  yardCharts: 'act',
  // the deliveries taken off a harbour's board, kept until each is paid (systems/naval/seaActs.js)
  yardJobs: 'act',
  // the sea fights the server counted, its batteries' clocks, the legends it ended and the harbour contracts they prove
  // (systems/naval/seaFight.js, seaTasks.js)
  seaFights: 'act',
  // the imprints destroyed Legendaries gave, one spent on each Rare imprinted (systems/loot/lootImprint.js): their acts
  // alone, and the boot's first count from the codex
  imprintCharges: 'act',
});

/** A finite number. @param {unknown} v @returns {v is number} */
const finite = (v) => typeof v === 'number' && Number.isFinite(v);
/** The highest a skill goes (skillSoftcap.js SKILL_HARD_CAP, pinned by test). */
const SKILL_MOST = 200;
/** A save's skill slots (ownedFields.js OWN_SKILL_SLOTS). */
const SKILL_SLOTS = 35;
/** A bank's or a deed's region table: a row for each region of Tamriel (banking.js BANK_REGION_COUNT), with room. */
const REGION_ROWS_MOST = 128;
/** An account row as banking.js writes it: gold either way, a loan and its due date whole and not below 0. @param {unknown} a */
const accountRow = (a) => {
  const r = /** @type {any} */ (a);
  return (
    r == null ||
    (record(r) &&
      (r.accountGold === undefined || Number.isSafeInteger(r.accountGold)) &&
      (r.loanTotal === undefined || (Number.isSafeInteger(r.loanTotal) && r.loanTotal >= 0)) &&
      (r.loanDueDate === undefined || (finite(r.loanDueDate) && r.loanDueDate >= 0)))
  );
};
/** The decor rooms a character's deeds and ship hold, and the refund units one room holds at most: the largest
 *  room's pieces (decorLaw.js DECOR_CAP_MAX) at 200 units each. */
export const DECOR_PAID_ROWS_MOST = 64;
export const DECOR_PAID_MOST = 600 * 200;
/** What one slot of each slot field holds: a skill's value, a count of uses, a point's progress past 100. */
export const SLOT_VALUES = /** @type {Readonly<Record<string, (v: unknown) => boolean>>} */ (
  Object.freeze({
    skills: (v) => Number.isInteger(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) <= SKILL_MOST,
    skillUses: (v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0,
    skillProgress: (v) => finite(v) && v >= 0,
  })
);
/** A year's days (gameDate.js DAYS_PER_YEAR) and the princes a coven draws from (daedraSummoning.js DAEDRA), pinned by
 *  test. */
const YEAR_DAYS = 360;
const PRINCES = 16;
/** The rooms a character holds at most: one in every tavern a long life rents. */
const ROOMS_MOST = 256;
/** A rented room as tavern.js and the room act write it: its tavern, its bed, its end on the character's clock, and,
 *  when the server rented it, its nights and its end on the held clock. @param {unknown} v */
const roomRow = (v) => {
  const r = /** @type {any} */ (v);
  const count = (/** @type {unknown} */ n) =>
    n === undefined || (Number.isSafeInteger(n) && /** @type {number} */ (n) >= 0);
  return (
    record(r) &&
    Number.isSafeInteger(r.mapId) &&
    Number.isSafeInteger(r.buildingKey) &&
    finite(r.expiryMinutes) &&
    count(r.allocatedBedIndex) &&
    count(r.nights) &&
    count(r.heldEnd)
  );
};
/** The yard's record at most: its ships, a ship's value (above the dearest hull's), a refit line's tiers, the goods it
 *  names and the count of one good. */
export const YARD_SHIPS_MOST = 256;
export const YARD_VALUE_MOST = 10_000_000;
const YARD_TIERS_MOST = 16;
export const YARD_GOODS_MOST = 64;
export const YARD_GOOD_MOST = 1_000_000;
/** The most men the record holds aboard one ship: past any hull's whole. */
const YARD_CREW_MOST = 1_000;
const YARD_KEY_RE = /^[a-z]{1,24}$/;
/** The most charts the record keeps: read and not raised, and raised (seaActs.js), well past a captain's own marks. */
export const YARD_CHARTS_MOST = 64;
/** A chart's row of the record: its seed, and 1 once its cache is raised. @param {unknown} v */
const chartRow = (v) =>
  Array.isArray(v) &&
  v.length === 2 &&
  Number.isSafeInteger(v[0]) &&
  v[0] >= 0 &&
  v[0] <= 0xffffffff &&
  (v[1] === 0 || v[1] === 1);
/** The most deliveries the record keeps: open, and paid while their board's offer could still be taken (seaActs.js). */
export const YARD_JOBS_MOST = 32;
/** A board offer's id (harbourBoard.js boardFor): its port's key, the board's day and its place on the board. */
export const JOB_ID_RE = /^-?\d{1,5},-?\d{1,5}:\d{1,7}:\d{1,2}$/;
/** A delivery's row of the record: the offer's id, its port's key, its pay, and 0 open, 1 asked early, 2 paid. @param {unknown} v */
const jobRow = (v) =>
  Array.isArray(v) &&
  v.length === 4 &&
  typeof v[0] === 'string' &&
  JOB_ID_RE.test(v[0]) &&
  typeof v[1] === 'string' &&
  /^-?\d{1,5},-?\d{1,5}$/.test(v[1]) &&
  Number.isSafeInteger(v[2]) &&
  v[2] >= 0 &&
  v[2] <= 1_000_000 &&
  (v[3] === 0 || v[3] === 1 || v[3] === 2);
/** The Legendary records a count of imprints names at most, well past the tables' records, and a record's id as the
 *  codex keeps it (systems/loot/lootImprint.js CODEX_ID_RE). */
const IMPRINT_RECORDS_MOST = 256;
const IMPRINT_ID_RE = /^[a-z0-9][a-z0-9-]{0,63}$/;
/** The most sea fights the record keeps (seaFight.js), well past a sea's ships at once. */
export const SEA_FIGHTS_MOST = 32;
/** The most harbour contracts the record keeps: open, and paid while their board's offer could still be taken (seaTasks.js). */
export const SEA_TASKS_MOST = 32;
const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;
/** A sea fight's row: her seed, class, hull, canvas, men, state, map pixel, casks hauled, waters, fires and meeting. @param {unknown} v */
const fightRow = (v) =>
  Array.isArray(v) &&
  v.length === 12 &&
  whole(v[11], 0, 0xffffffff) &&
  whole(v[0], 0, 0xffffffff) &&
  whole(v[1], 0, 63) &&
  [2, 3, 4].every((i) => whole(v[i], 0, 100_000)) &&
  whole(v[5], 0, 3) &&
  whole(v[6], -100_000, 100_000) &&
  whole(v[7], -100_000, 100_000) &&
  whole(v[8], 0, 255) &&
  whole(v[9], 0, 15) &&
  whole(v[10], 0, 1_000_000);
/** A battery's clock: its side, when it is loaded, its volley and the balls of it struck. @param {unknown} v */
const gunRow = (v) =>
  Array.isArray(v) &&
  v.length === 4 &&
  whole(v[0], 0, 3) &&
  whole(v[1], 0, Number.MAX_SAFE_INTEGER) &&
  whole(v[2], 0, 0xffffffff) &&
  whole(v[3], 0, 64);
/** A sea fights value, copied: its rows and clocks, each a fresh list. @param {any} v */
export const seaFightsCopy = (v) => ({
  f: Array.isArray(v?.f)
    ? v.f.filter((/** @type {unknown} */ r) => Array.isArray(r)).map((/** @type {any[]} */ r) => [...r])
    : [],
  g: Array.isArray(v?.g)
    ? v.g.filter((/** @type {unknown} */ r) => Array.isArray(r)).map((/** @type {any[]} */ r) => [...r])
    : [],
  ...(Array.isArray(v?.l)
    ? { l: v.l.filter((/** @type {unknown} */ r) => Array.isArray(r)).map((/** @type {any[]} */ r) => [...r]) }
    : {}),
  ...(Array.isArray(v?.c)
    ? {
        c: v.c
          .filter((/** @type {unknown} */ r) => Array.isArray(r))
          .map((/** @type {any[]} */ r) => [...r.slice(0, 12), Array.isArray(r[12]) ? [...r[12]] : r[12]]),
      }
    : {}),
  ...(v?.n === undefined ? {} : { n: v.n }),
});
/** A legend's end in the record: her place in the legends' list and the day the judge's count ended her. @param {unknown} v */
const legendRow = (v) => Array.isArray(v) && v.length === 2 && whole(v[0], 0, 15) && whole(v[1], 0, 100_000_000);
/** A harbour contract's row: the offer, its kind, pay, need, count, state, the meetings at its take, the minute it was
 *  taken, its site, its crown, a bounty's class and the ships it counted. @param {unknown} v */
const taskRow = (v) =>
  Array.isArray(v) &&
  v.length === 13 &&
  typeof v[0] === 'string' &&
  JOB_ID_RE.test(v[0]) &&
  whole(v[1], 0, 3) &&
  whole(v[2], 0, 1_000_000) &&
  whole(v[3], 1, 5) &&
  whole(v[4], 0, 5) &&
  (v[5] === 0 || v[5] === 2) &&
  whole(v[6], 0, 0xffffffff) &&
  whole(v[7], 0, Number.MAX_SAFE_INTEGER) &&
  whole(v[8], -100_000, 100_000) &&
  whole(v[9], -100_000, 100_000) &&
  whole(v[10], -1, 2) &&
  whole(v[11], -1, 63) &&
  Array.isArray(v[12]) &&
  v[12].length <= 5 &&
  v[12].every((/** @type {unknown} */ s) => whole(s, 0, 0xffffffff));
const tierCount = (/** @type {unknown} */ n) =>
  Number.isInteger(n) && /** @type {number} */ (n) >= 0 && /** @type {number} */ (n) <= YARD_TIERS_MOST;
/** A ship of the yard's record: her number, her hull, the value her sale reads, her refits by line, and `b` 1 for one
 *  from before the server held the fleet (fleetCarried.js). @param {unknown} v */
const yardShip = (v) => {
  const s = /** @type {any} */ (v);
  return (
    record(s) &&
    Number.isSafeInteger(s.u) &&
    s.u > 0 &&
    Number.isInteger(s.h) &&
    s.h >= 0 &&
    s.h <= 4 &&
    Number.isSafeInteger(s.v) &&
    s.v >= 0 &&
    s.v <= YARD_VALUE_MOST &&
    (s.b === undefined || s.b === 1) &&
    (s.c === undefined || (Number.isSafeInteger(s.c) && s.c >= 0 && s.c <= YARD_CREW_MOST)) &&
    (s.r === undefined || (record(s.r) && Object.entries(s.r).every(([k, n]) => YARD_KEY_RE.test(k) && tierCount(n))))
  );
};
/** A slot field's list: no longer than a save's slots, each slot empty or a value its field holds. @param {string} key */
const slotsLaw = (key) => (/** @type {unknown} */ v) =>
  Array.isArray(v) && v.length <= SKILL_SLOTS && v.every((x) => x == null || SLOT_VALUES[key](x));
/**
 * The bounds each bounded server field keeps in a judge's answer. The home refuses a whole answer with one value
 * outside them (actKinds.js actSetOf), so a sum that is not a number never reaches a record.
 * @type {Readonly<Record<string, (v: any) => boolean>>}
 */
export const FIELD_LAWS = Object.freeze({
  level: (v) => Number.isInteger(v) && v >= 1 && v <= LEVEL_CAP,
  stats: (v) =>
    record(v) && STAT_KEYS_ORDER.every((k) => Number.isInteger(v[k]) && v[k] >= 0 && v[k] <= MAX_STAT_VALUE),
  maxHealth: (v) => finite(v) && v >= 1,
  startingLevelUpSkillSum: (v) => finite(v) && v >= 0,
  currentLevelUpSkillSum: (v) => finite(v) && v >= 0,
  oghmaRead: (v) => Number.isSafeInteger(v) && v >= 0,
  lastSkillCheckTime: (v) => finite(v) && v >= 0,
  timeOfLastSkillTraining: (v) => finite(v) && v >= 0,
  skills: slotsLaw('skills'),
  skillUses: slotsLaw('skillUses'),
  skillProgress: slotsLaw('skillProgress'),
  bankAccounts: (v) => Array.isArray(v) && v.length <= REGION_ROWS_MOST && v.every(accountRow),
  houses: (v) => Array.isArray(v) && v.length <= REGION_ROWS_MOST && v.every((h) => h == null || record(h)),
  ownedShip: (v) => v === -1 || v === 0 || v === 1,
  shipCrossed: (v) => v === true || v === false,
  loanAmnesty: (v) => Number.isSafeInteger(v) && v >= 0,
  loanHeldDue: (v) => Number.isSafeInteger(v) && v >= 0,
  sceneDecorPaid: (v) =>
    record(v) &&
    Object.keys(v).length <= DECOR_PAID_ROWS_MOST &&
    Object.values(v).every((n) => Number.isSafeInteger(n) && n >= 0 && n <= DECOR_PAID_MOST),
  daedraSummonDay: (v) => Number.isSafeInteger(v) && v >= 0 && v <= YEAR_DAYS,
  daedraSummonIndex: (v) => Number.isSafeInteger(v) && v >= 0 && v < PRINCES,
  rewardBook: (v) => rewardBookOk(v),
  rentedRooms: (v) => Array.isArray(v) && v.length <= ROOMS_MOST && v.every(roomRow),
  yardShips: (v) =>
    Array.isArray(v) &&
    v.length <= YARD_SHIPS_MOST &&
    v.every(yardShip) &&
    new Set(v.map((s) => s.u)).size === v.length,
  yardCargo: (v) =>
    record(v) &&
    Object.keys(v).length <= YARD_GOODS_MOST &&
    Object.entries(v).every(([k, n]) => YARD_KEY_RE.test(k) && Number.isSafeInteger(n) && n > 0 && n <= YARD_GOOD_MOST),
  yardCharts: (v) =>
    Array.isArray(v) &&
    v.length <= YARD_CHARTS_MOST &&
    v.every(chartRow) &&
    new Set(v.map((c) => c[0])).size === v.length,
  yardJobs: (v) =>
    Array.isArray(v) && v.length <= YARD_JOBS_MOST && v.every(jobRow) && new Set(v.map((c) => c[0])).size === v.length,
  seaFights: (v) =>
    record(v) &&
    Object.keys(v).every((k) => k === 'f' || k === 'g' || k === 'l' || k === 'c' || k === 'n') &&
    (v.n === undefined || whole(v.n, 0, 0xffffffff)) &&
    (v.c === undefined ||
      (Array.isArray(v.c) &&
        v.c.length <= SEA_TASKS_MOST &&
        v.c.every(taskRow) &&
        new Set(v.c.map((/** @type {any[]} */ r) => r[0])).size === v.c.length)) &&
    (v.l === undefined ||
      (Array.isArray(v.l) &&
        v.l.length <= 16 &&
        v.l.every(legendRow) &&
        new Set(v.l.map((/** @type {any[]} */ r) => r[0])).size === v.l.length)) &&
    Array.isArray(v.f) &&
    v.f.length <= SEA_FIGHTS_MOST &&
    v.f.every(fightRow) &&
    new Set(v.f.map((/** @type {any[]} */ r) => r[0])).size === v.f.length &&
    Array.isArray(v.g) &&
    v.g.length <= 4 &&
    v.g.every(gunRow) &&
    new Set(v.g.map((/** @type {any[]} */ r) => r[0])).size === v.g.length,
  imprintCharges: (v) =>
    record(v) &&
    Object.keys(v).length <= IMPRINT_RECORDS_MOST &&
    Object.entries(v).every(([id, n]) => IMPRINT_ID_RE.test(id) && Number.isSafeInteger(n) && n > 0),
});
/** Whether each value of `set` keeps its field's bounds. @param {Record<string, unknown>} set */
export const lawfulSet = (set) =>
  Object.entries(set).every(([k, v]) => !Object.hasOwn(FIELD_LAWS, k) || FIELD_LAWS[k](v));

/** Fields with no value a cheat could want: where the character stands and looks, what it has seen, its settings. */
export const CLIENT_FIELDS = Object.freeze([
  'v',
  'realmCk',
  'position',
  'pose',
  'readiedSpellIndex',
  'locationKey',
  'talk',
  'interior',
  'dungeon',
  'travelMap',
  'escortingFaces',
  'quickslots',
  'smallerDungeonsState',
  'terrainScale',
  'groundFrame',
  'land',
  'weather',
  'name',
  'gender',
  'faceIndex',
  'chargenDone',
  'discovery',
  'automap',
  'backStory',
  'lightSourceIndex',
  'skillsRecentlyRaised',
  'previousVampireClan',
  'masterSkillsAsked',
  'masterSkillsInfoSeen',
  'masteryPrompted',
  'testRoom',
  'realmCopy',
  'boardShipPosition',
  'anchorPosition',
  'readyToLevelUp',
  'pendingLevel',
  'pendingBonusPool',
  // a count that never falls: the home takes only what the pace allows of its rise (practicePace.js)
  'practice',
  // a quest's lessons owed while quests are the page's: each is an act on training's held gate (trainAct.js)
  'lessons',
  // the metal a blow needs to hurt the character: the server reads its curse's own (game-server/src/character.js curseMetal)
  'minMetalToHit',
  // which two worn trade-offs work: a choice, and the server reads which are worn itself (game-server/src/seatWear.js)
  'tradeoffPicks',
  // and which of the special gems' effects are turned on or off, the same kind of choice
  'gemPicks',
]);

/** Fields that still take the page's word, until their system's acts are judged. This list only shrinks. */
export const PAGE_FIELDS = Object.freeze([
  'activeEffects',
  'appearances',
  'arena',
  'arenaLeague',
  'bagItems',
  'bagTakes',
  'boatCabinLink',
  'cardRegulars',
  'crimeCommitted',
  'currentBreath',
  'darkBrotherhoodRequirementTally',
  'dragonKeep',
  'factionRep',
  'fatigue',
  'foragingWait',
  'furnishings',
  'gambitCrown',
  'gambitPurses',
  'goldPieces',
  'guildMemberships',
  'haveShownSurrenderDialogue',
  'health',
  'iliacForfeits',
  'items',
  'lastTimePlayerAteOrDrankAtTavern',
  'lefayTribute',
  'legacyBlessings',
  'legalRep',
  'magicka',
  'masterPracticeHeld',
  'masterSkills',
  'maxMagicka',
  'modData',
  'otherItems',
  'pendingFactionRep',
  'portalBook',
  'quest',
  'racialOverridePending',
  'realmHeld',
  'regionConditions',
  'regionPrices',
  'sceneCache',
  'sGroupReputations',
  'skillProgress',
  'skillUseFrac',
  'skillUses',
  'skills',
  'spawns',
  'standing',
  'stewartTribute',
  'survival',
  'thievesGuildRequirementTally',
  'timeForDarkBrotherhoodLetter',
  'timeForThievesGuildLetter',
  'timeToBecomeVampireOrWerebeast',
  'wagonItems',
  'world',
  'worldVariation',
]);

/**
 * The skill slots the server always holds (skills.js SKILLS): Jumping, Stealth, Swimming, Climbing and Running, each
 * moved once every source of its practice had a check.
 */
export const BASE_SKILL_SLOTS = Object.freeze([3, 16, 17, 18, 21]);
/**
 * The skill slots the server holds now: the five, or every slot while the home's `skills` group is the server's
 * (ownedFields.js OWN_SERVER_GROUPS). Then no skill, use or progress of the page's stands: the game server's uses, the
 * paced practice and the judged acts move them. A live list, refilled in place (holdAllSkills), so the merge, the
 * home's folds and the page's writes all follow the mode the home said last.
 */
export const SERVER_SKILL_SLOTS = [...BASE_SKILL_SLOTS];
/** Every slot held, or only the five. @param {boolean} all */
export function holdAllSkills(all) {
  const want = all === true ? Array.from({ length: SKILL_SLOTS }, (_, i) => i) : BASE_SKILL_SLOTS;
  if (SERVER_SKILL_SLOTS.length === want.length) return;
  SERVER_SKILL_SLOTS.splice(0, SERVER_SKILL_SLOTS.length, ...want);
}
/** Whether the server holds every skill slot now. */
export const skillsAllHeld = () => SERVER_SKILL_SLOTS.length === SKILL_SLOTS;
/**
 * The fields with an owner for each slot: the server's slots are the server's, the rest the page's. Each stays in
 * PAGE_FIELDS until its last slot moves. An act may move any slot of them, since the judge reads the save the page
 * last sent.
 */
export const SLOT_FIELDS = Object.freeze(['skills', 'skillUses', 'skillProgress']);
/** Whether `key` is a field owned slot by slot. @param {string} key */
export const slotField = (key) => SLOT_FIELDS.includes(key);
/** A slot's value as the merge compares it: one its field holds, else 0. @param {string} key @param {unknown} list @param {number} i */
export const slotValue = (key, list, i) => {
  const v = Array.isArray(list) ? list[i] : undefined;
  return SLOT_VALUES[key](v) ? /** @type {number} */ (v) : 0;
};

const CLIENT = new Set(CLIENT_FIELDS);
const PAGE = new Set(PAGE_FIELDS);
/**
 * The page fields the server holds now: a group's (ownedFields.js OWN_HELD_GROUPS) while the home's `ownMode` names it
 * the server's (heldGroups.js). Each leaves the page's set while held, so it is the server's as a field in no list is,
 * moved by an act or the home's own folds alone. A live set, as the skill slots are, so the merge, the judge's answer
 * and the page's writes follow the word the home said last.
 */
const HELD_PAGE = new Set();
/** The page fields held now, the rest the page's again. @param {unknown} keys */
export function holdPageFields(keys) {
  for (const k of HELD_PAGE) PAGE.add(k);
  HELD_PAGE.clear();
  for (const k of Array.isArray(keys) ? keys : []) if (PAGE.has(k)) HELD_PAGE.add(k);
  for (const k of HELD_PAGE) PAGE.delete(k);
}
/** Whether page field `key` is the server's now. @param {string} key */
export const heldPageField = (key) => HELD_PAGE.has(key);

/** `client`, `page` or `server` for a top-level field. @param {string} key */
export const ownerOf = (key) =>
  Object.hasOwn(SERVER_FIELDS, key) ? 'server' : CLIENT.has(key) ? 'client' : PAGE.has(key) ? 'page' : 'server';

/** A server field's rule; a field the table does not name moves only by an act. @param {string} key */
export const ruleOf = (key) => (Object.hasOwn(SERVER_FIELDS, key) ? SERVER_FIELDS[key] : 'act');

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** JSON with each object's keys in order, so one value written two ways compares equal. @param {unknown} v */
export function canonical(v) {
  if (Array.isArray(v)) return `[${v.map((x) => (x === undefined ? 'null' : canonical(x))).join(',')}]`;
  if (record(v)) {
    const o = /** @type {Record<string, unknown>} */ (v);
    const keys = Object.keys(o)
      .filter((k) => o[k] !== undefined)
      .sort();
    return `{${keys.map((k) => `${JSON.stringify(k)}:${canonical(o[k])}`).join(',')}}`;
  }
  return v === undefined ? 'null' : JSON.stringify(v);
}

/** No value: a field missing, null, false or empty reads as unset. @param {unknown} v */
const unset = (v) => v == null || v === false || v === '';
/** A value that grants nothing: null, false, an empty text, list or record. @param {unknown} v */
const empty = (v) => unset(v) || (Array.isArray(v) && !v.length) || (record(v) && !Object.keys(v).length);
/** Two values the same, a missing field equal to null. @param {unknown} a @param {unknown} b */
export const sameValue = (a, b) => (a == null && b == null) || canonical(a) === canonical(b);

/**
 * Whether a page's book is the server's with entries taken out or moved: each entry the same, by canonical JSON, as a
 * different entry of the server's, in any order. A delete, a swap and a sort pass. An entry added, changed or written
 * twice does not: those are acts (spellBuy, spellMake, spellEdit, curseSpells). Linear in the book's size.
 * @param {unknown} have the server's book @param {unknown} page the page's
 */
export function bookWithin(have, page) {
  if (!Array.isArray(page)) return false;
  /** @type {Map<string, number>} */
  const left = new Map();
  for (const entry of Array.isArray(have) ? have : []) {
    const k = canonical(entry);
    left.set(k, (left.get(k) ?? 0) + 1);
  }
  for (const entry of page) {
    const k = canonical(entry);
    const n = left.get(k) ?? 0;
    if (!n) return false;
    left.set(k, n - 1);
  }
  return true;
}

/** A room's parts that only end: its end on the character's clock and the nights it has left. */
const FALLING = Object.freeze(['expiryMinutes', 'nights']);
/** A room without the parts that fall, as the merge compares who it is. @param {Record<string, unknown>} r */
const roomIdentity = (r) => canonical(Object.fromEntries(Object.entries(r).filter(([k]) => !FALLING.includes(k))));
/** Whether room `p` is room `h` ending no later, with no more nights: a count the server keeps is never dropped, and
 *  a room from before the count takes one no larger than a rental's longest. @param {any} h @param {any} p */
function roomFell(h, p) {
  if (!finite(p.expiryMinutes) || !finite(h.expiryMinutes) || p.expiryMinutes > h.expiryMinutes) return false;
  const most = Number.isSafeInteger(h.nights) ? h.nights : ROOM_NIGHTS_MOST;
  return p.nights === undefined
    ? !Number.isSafeInteger(h.nights)
    : Number.isSafeInteger(p.nights) && p.nights >= 0 && p.nights <= most;
}
/** The most nights a room from before the count may say it has: a rental's longest (tavern.js MAX_RENTAL_DAYS). */
const ROOM_NIGHTS_MOST = 350;

/**
 * Whether a page's rooms are the server's with some gone or ending sooner: each entry is a different one of the
 * server's, the same room (every part but its end and its nights), ending no later and with no more nights. A sweep, a
 * night slept and a room let go pass. A room added, moved or lengthened does not: those are the room act's.
 * @param {unknown} have the server's rooms @param {unknown} page the page's
 */
export function fallsWithin(have, page) {
  if (!Array.isArray(page)) return false;
  const left = (Array.isArray(have) ? have : []).filter(record).map((h) => ({ h, id: roomIdentity(h) }));
  for (const p of page) {
    if (!record(p)) return false;
    const id = roomIdentity(p);
    const i = left.findIndex((e) => e.id === id && roomFell(e.h, p));
    if (i < 0) return false;
    left.splice(i, 1);
  }
  return true;
}

/** The career's two path mirrors, which the save writes from its own fields (careerWithMirrors). */
export const CAREER_MIRRORS = Object.freeze(['martialMirror', 'arcaneMirror']);
/** A career without its mirrors. @param {unknown} career */
export function bareCareer(career) {
  if (!record(career)) return career;
  const out = { .../** @type {Record<string, unknown>} */ (career) };
  for (const k of CAREER_MIRRORS) delete out[k];
  return out;
}
/**
 * The career as a save carries it: each path's mirror written from the save's own fields, for an older build that
 * drops a path key it never knew. systems/save/save.js writes it, and the home writes it after a merge, so a mirror is
 * never the page's word. @param {unknown} career @param {any} save
 */
export function careerWithMirrors(career, save) {
  if (!record(career)) return career;
  const out = /** @type {Record<string, unknown>} */ (bareCareer(career));
  if (save.martialPath) out.martialMirror = { path: save.martialPath, of: save.characterId };
  out.arcaneMirror = { path: save.arcanePath, prompted: save.pathPrompted, of: save.characterId };
  return out;
}
/**
 * A guild list as the merge compares it: the page writes a store of two books once it has read the list, and a
 * home that never held one holds none, so no list, an empty book and two empty books are the same list, and a
 * plain book is the mortal book. @param {unknown} v
 */
const guildsCompared = (v) => {
  const store =
    record(v) &&
    Object.hasOwn(/** @type {object} */ (v), 'mortal') &&
    Object.hasOwn(/** @type {object} */ (v), 'vampire');
  const book = (/** @type {unknown} */ b) => (record(b) ? b : {});
  return store
    ? { mortal: book(/** @type {any} */ (v).mortal), vampire: book(/** @type {any} */ (v).vampire) }
    : { mortal: book(v), vampire: {} };
};
/** A field's value as the merge compares it: a career without its mirrors, a guild list by what it holds. @param {string} key @param {unknown} v */
const compared = (key, v) => (key === 'career' ? bareCareer(v) : key === 'guildMemberships' ? guildsCompared(v) : v);

/**
 * The server's fields of a save: each one the save carries that the page does not own, and each slot field whole,
 * whose server slots the merge reads, unless `slots` is false. @param {any} save @param {{ slots?: boolean }} [o]
 */
export function serverFieldsOf(save, { slots = true } = {}) {
  /** @type {Record<string, unknown>} */
  const out = {};
  if (!record(save)) return out;
  for (const [k, v] of Object.entries(save))
    if ((ownerOf(k) === 'server' || (slots && slotField(k))) && v !== undefined) out[k] = v;
  return out;
}

/**
 * Slot field `key` as a checkpoint keeps it: the page's list with the server's slots as the server holds them, or
 * null when each agrees already. A slot the server never wrote holds 0.
 * @param {string} key @param {unknown} have the server's list @param {unknown} page the page's
 */
export function slotsTaken(key, have, page) {
  const agrees = (/** @type {number} */ i) =>
    slotValue(key, have, i) === slotValue(key, page, i) &&
    (!Array.isArray(page) || page[i] == null || SLOT_VALUES[key](page[i]));
  if (SERVER_SKILL_SLOTS.every(agrees)) return null;
  const out = Array.isArray(page) ? [...page] : [];
  for (const i of SERVER_SKILL_SLOTS) {
    while (out.length <= i) out.push(0);
    out[i] = slotValue(key, have, i);
  }
  return out;
}

/** `save` with its career's mirrors written again, the same object when they stand. @param {Record<string, unknown>} save */
function withMirrors(save) {
  if (!record(save.career)) return save;
  const career = careerWithMirrors(save.career, save);
  return canonical(career) === canonical(save.career) ? save : { ...save, career };
}

/** The longest clock a save carries, in classic minutes (offlineCopy.js SAVE_CLOCK_MAX). */
const CLOCK_MAX = 2 ** 31;
/** A clock a save may carry: a finite count of minutes (offlineCopy.js saneSaveClock). @param {unknown} v */
const saneClock = (v) => typeof v === 'number' && Number.isFinite(v) && v >= 0 && v < CLOCK_MAX;

/**
 * A clock as a checkpoint keeps it, and whether the page's word was refused. A sane clock is floored, never refused,
 * since a host that saves a fraction is no cheat. A fall keeps the home's minute, as a clock runs one way. The world's
 * clock never passes the realm's minute at arrival: past it, the home writes the realm's.
 * @param {string} key @param {unknown} have @param {unknown} page @param {number} now @returns {[unknown, boolean]}
 */
function clockTaken(key, have, page, now) {
  if (!saneClock(page)) return [have, true];
  const floored = Math.floor(/** @type {number} */ (page));
  const v = key === 'worldMinutes' ? Math.min(floored, Math.floor(sharedClassicMinutes(now))) : floored;
  if (saneClock(have) && v < Math.floor(/** @type {number} */ (have))) return [have, true];
  return [v, v !== floored];
}

/**
 * A page's save merged with the server's fields: each server field takes the value its rule allows, and a field the
 * server has no value for takes an empty one. Answers the save to keep (the page's own object when nothing moved), the
 * fields kept against the page, what to tell the page (the named fields only: a field the table does not name has
 * nothing on the page to set), the server's fields after, and the held clock after (heldClock.js).
 * @param {Record<string, unknown>} fields the server's fields now @param {Record<string, unknown>} save the page's save
 * @param {{ now?: number, held?: unknown }} [at] the wall clock's ms, and the home's held clock run to it
 */
export function mergeServerFields(fields, save, { now = Date.now(), held = null } = {}) {
  /** @type {Record<string, unknown>} */
  let out = save;
  /** @type {string[]} */
  const kept = [];
  const put = (/** @type {string} */ key, /** @type {unknown} */ take) => {
    if (out === save) out = { ...save };
    if (take === undefined) delete out[key];
    else out[key] = take;
  };
  const keys = new Set([...Object.keys(fields), ...Object.keys(save)]);
  for (const key of keys) {
    if (ownerOf(key) !== 'server') continue;
    const rule = ruleOf(key);
    // the night reads the clock this merge keeps, and the held clock is the home's alone: both come after
    if (rule === 'night' || key === 'held') continue;
    const have = fields[key];
    const page = save[key];
    if (sameValue(compared(key, have), compared(key, page))) continue;
    let said = true;
    let take = have;
    // a clock takes a count of minutes only: an empty value never stands in for one
    if (rule === 'clock') [take, said] = clockTaken(key, have, page, now);
    else if (have == null && empty(page)) take = page;
    else if (rule === 'once' && unset(have)) take = page;
    else if (rule === 'rises' && Number.isSafeInteger(page) && !(Number(have) >= Number(page))) take = page;
    else if (rule === 'book' && bookWithin(have, page)) take = page;
    else if (rule === 'falls' && fallsWithin(have, page)) take = page;
    // where the server holds every faction's regard, the page's flags and powers alone pass (standingReps.js)
    else if (key === 'factionRep' && HELD_PAGE.has(key) && standingHeld()) take = allRepsOver(page, have);
    // a held faction store is the page's but for the guilds' regard (guildReps.js)
    else if (key === 'factionRep' && HELD_PAGE.has(key)) take = guildRepsOver(page, have);
    if (take === page) continue;
    put(key, take);
    // a clock floored is the page's own minute
    if (!said) continue;
    // a field in no list that the page leaves out is one its build never writes: it stays, and is no cheat
    if (page !== undefined || Object.hasOwn(SERVER_FIELDS, key)) kept.push(key);
  }
  // a skill the server holds keeps its value, its uses and its progress; the page's slots pass
  for (const key of SLOT_FIELDS) {
    const take = slotsTaken(key, fields[key], save[key]);
    if (take === null) continue;
    put(key, take);
    kept.push(key);
  }
  // a night rises past the home's, within the character's clock, once ten live minutes have passed since the last
  // night the home took; each night taken adds its sleep to the held clock
  let clock = heldOf(held) ?? heldOf(fields.held) ?? newHeld();
  if (!sameValue(fields.restNightAt, save.restNightAt)) {
    const was = Number.isSafeInteger(fields.restNightAt) ? Number(fields.restNightAt) : -1;
    const stamp = Number.isSafeInteger(save.restNightAt) ? Number(save.restNightAt) : -1;
    const rises = stamp > was && saneClock(out.classicMinutes) && stamp <= Number(out.classicMinutes);
    if (rises && nightHeldOpen(clock)) clock = heldNight(clock);
    else {
      put('restNightAt', fields.restNightAt);
      kept.push('restNightAt');
    }
  }
  // one the page sends is never taken
  if (!sameValue(save.held, clock)) {
    put('held', clock);
    if (save.held !== undefined) kept.push('held');
  }
  out = withMirrors(out);
  /** @type {Record<string, unknown>} */
  const told = {};
  for (const key of kept) if (Object.hasOwn(SERVER_FIELDS, key) || slotField(key)) told[key] = out[key] ?? null;
  for (const key of kept) if (HELD_PAGE.has(key)) told[key] = out[key] ?? null;
  return { save: out, kept, told, fields: serverFieldsOf(out), held: clock };
}

/**
 * The page's tile summary with the parts the server owns read from the save the home keeps: the level, the class's
 * name and the race. The face and gender stay the page's. @param {unknown} summary @param {any} save
 */
export function summaryOwned(summary, save) {
  if (!record(summary)) return summary;
  return {
    .../** @type {Record<string, unknown>} */ (summary),
    level: Number.isSafeInteger(save?.level) ? save.level : null,
    className: typeof save?.career?.name === 'string' ? save.career.name : null,
    race: typeof save?.race === 'string' ? save.race : null,
  };
}

/** A set of server fields as the judge answers it, or null when it names a field the table does not. @param {unknown} set */
export function serverSetOf(set) {
  if (!record(set)) return null;
  const s = /** @type {Record<string, unknown>} */ (set);
  if (Object.keys(s).every((k) => HELD_PAGE.has(k) || Object.hasOwn(SERVER_FIELDS, k) || slotField(k))) return s;
  return Object.keys(s).every((k) => Object.hasOwn(SERVER_FIELDS, k) || slotField(k)) ? s : null;
}

/**
 * An act's slot fields written into `save`, the save as it now stands, from `judged`, the save the judge read: each
 * slot of the value and the progress that the act moved takes the act's value, and the others stay as they stand. The
 * uses go as a shift (homeChange.js), so a use heard while the judge ran is kept. Answers the save, the lists to tell,
 * the shift, and the set's other fields.
 * @param {Record<string, unknown>} save @param {any} judged @param {Record<string, unknown>} set
 */
export function withActSlots(save, judged, set) {
  const out = { ...save };
  /** @type {Record<string, unknown>} */
  const rest = {};
  /** @type {Record<string, unknown>} */
  const told = {};
  /** @type {Record<string, number>} */
  const d = {};
  for (const [key, v] of Object.entries(set)) {
    if (!slotField(key) || !Array.isArray(v)) {
      rest[key] = v;
      continue;
    }
    const was = Array.isArray(judged?.[key]) ? judged[key] : [];
    if (key === 'skillUses') {
      for (let i = 0; i < v.length; i++) {
        const n = slotValue(key, v, i) - slotValue(key, was, i);
        if (n) d[i] = n;
      }
      continue;
    }
    const now = Array.isArray(out[key]) ? [.../** @type {unknown[]} */ (out[key])] : [];
    for (let i = 0; i < v.length; i++) {
      if (sameValue(v[i], was[i])) continue;
      while (now.length <= i) now.push(0);
      now[i] = v[i];
    }
    out[key] = now;
    told[key] = now;
  }
  return { save: out, told, d, rest };
}

/** `save` with the server's `set` written in, and the career's mirrors after it. @param {Record<string, unknown>} save @param {Record<string, unknown>} set */
export function withServerSet(save, set) {
  const out = { ...save };
  for (const [k, v] of Object.entries(set)) {
    if (v === undefined) delete out[k];
    else out[k] = v;
  }
  return withMirrors(out);
}
