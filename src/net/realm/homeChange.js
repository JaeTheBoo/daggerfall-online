// @ts-check
// What a realm character's home did to its save and tells the page: a change, numbered so that the page applies each
// one once and in order. Uses the game server saw (`u`) go in by the tally's own rule; an act's or a checkpoint's shift
// (`d`) goes in as it is. Gold goes in as coin (`c`) and paper (`p`), counted apart (countGold). Pure: the home
// (server/src/characterHome.js), the page (systems/realmHome.js) and the tests run it, so both place a change alike.
import { possessedItemLists } from '../../systems/item/possessedItems.js';
import { realmLetterOfCredit, REALM_LETTER_TEMPLATE } from './realmGoldLaw.js';

/** DFU's clamp on a skill's uses (skills.js tallySkill, pinned by test). */
export const USES_CLAMP = 20_000;
/** Where a skill that may pass 100 starts to, and where it stops (skillSoftcap.js, pinned by test). */
export const SKILL_PASS = 100;
export const SKILL_TOP = 200;
/** A save's skill slots (ownedFields.js OWN_SKILL_SLOTS). */
const SLOTS = 35;
/** The most one change moves a slot by. */
export const CHANGE_MOST = 1_000_000;
/** The most one change moves coin or paper by: past any purse, loan or ship. */
export const GOLD_CHANGE_MOST = 1_000_000_000;
/** The gold-piece template (inventory.js GOLD_TEMPLATE): a pile's coin is its count. */
const COINS_TEMPLATE = 276;
/**
 * The most changes a home keeps told and unheard. Past it the oldest go: a page that missed one is told so, and its
 * next checkpoint puts its values right.
 */
export const TOLD_MAX = 64;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const slotOk = (/** @type {string} */ s) => /^\d{1,2}$/.test(s) && Number(s) < SLOTS;
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const num = (/** @type {unknown} */ v) => (typeof v === 'number' && Number.isFinite(v) ? v : 0);

/** Uses by slot, each a count past 0. @param {unknown} u */
export const usesValid = (u) =>
  record(u) &&
  Object.entries(/** @type {Record<string, unknown>} */ (u)).every(
    ([s, n]) => slotOk(s) && whole(n) && /** @type {number} */ (n) > 0 && /** @type {number} */ (n) <= CHANGE_MOST,
  );
/** Shifts by slot, each a whole number but 0. @param {unknown} d */
export const shiftsValid = (d) =>
  record(d) &&
  Object.entries(/** @type {Record<string, unknown>} */ (d)).every(
    ([s, n]) => slotOk(s) && Number.isSafeInteger(n) && n !== 0 && Math.abs(/** @type {number} */ (n)) <= CHANGE_MOST,
  );

/** A gold move: a whole number but 0, within GOLD_CHANGE_MOST. @param {unknown} v */
const goldMove = (v) => Number.isSafeInteger(v) && v !== 0 && Math.abs(/** @type {number} */ (v)) <= GOLD_CHANGE_MOST;
/** Whether `ch` moves gold. @param {any} ch */
export const goldIn = (ch) => record(ch) && (goldMove(ch.c) || goldMove(ch.p));

/** The most pieces one change names: ids dropped, pieces put back (pieceBook.js placePieces). */
export const CHANGE_PIECES_MOST = 32;
/** Pieces a change drops by id, or puts back as the home holds them. @param {unknown} v @param {(e: any) => boolean} each */
const piecesPart = (v, each) => Array.isArray(v) && v.length > 0 && v.length <= CHANGE_PIECES_MOST && v.every(each);
const idOk = (/** @type {unknown} */ u) => typeof u === 'string' && /^[0-9a-f]{16}$/.test(u);

/** Whether `ch` is a told change: its number, and uses, shifts, gold, or pieces dropped, put back or added (`m`). @param {any} ch */
export function changeValid(ch) {
  if (!record(ch) || !whole(ch.n) || ch.n < 1) return false;
  if (
    ch.a === undefined &&
    ch.u === undefined &&
    ch.d === undefined &&
    ch.c === undefined &&
    ch.p === undefined &&
    ch.x === undefined &&
    ch.b === undefined &&
    ch.m === undefined
  )
    return false;
  return (
    // pieces the home laid on its own word (questKeptPieces.js piecesLaidIn): a piece by its id, a stack by its count
    (ch.a === undefined ||
      piecesPart(
        ch.a,
        (it) => record(it) && (idOk(it.uid) || (it.uid === undefined && whole(it.stackCount) && it.stackCount > 0)),
      )) &&
    (ch.x === undefined || piecesPart(ch.x, idOk)) &&
    (ch.b === undefined || piecesPart(ch.b, (it) => record(it) && idOk(it.uid))) &&
    (ch.m === undefined || piecesPart(ch.m, (it) => record(it) && idOk(it.uid))) &&
    (ch.u === undefined || usesValid(ch.u)) &&
    (ch.d === undefined || shiftsValid(ch.d)) &&
    (ch.c === undefined || goldMove(ch.c)) &&
    (ch.p === undefined || goldMove(ch.p))
  );
}

const isCoins = (/** @type {any} */ it) => it?.group === 'Currency' && it?.templateIndex === COINS_TEMPLATE;
const isLetter = (/** @type {any} */ it) => it?.templateIndex === REALM_LETTER_TEMPLATE;
/** The lists gold is counted over: every list the character holds, a crossed deed's room too. @param {any} save */
const goldLists = (save) => possessedItemLists(save, { crossed: true });
/** A count past 0, or 0. @param {unknown} v */
const plus = (v) => (Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 ? /** @type {number} */ (v) : 0);

/**
 * The gold a save or a live character holds, coin and paper apart: the purse and every coin pile, and every letter of
 * credit's value, over the lists it holds. Ground piles, other scenes' chests, dungeon chests and bodies are not its.
 * @param {any} save @returns {{ c: number, p: number }}
 */
export function countGold(save) {
  let c = plus(save?.goldPieces);
  let p = 0;
  if (!record(save)) return { c, p };
  for (const list of goldLists(save))
    for (const it of list) {
      if (isCoins(it)) c += plus(it.stackCount);
      else if (isLetter(it)) p += plus(it.value);
    }
  return { c, p };
}

/**
 * Gold `c` and `p` placed in `target` in place. Coin in goes to the purse; coin out comes from the purse, then from
 * coin piles in the counted lists' order. Paper in is one letter at the front of the pack, the lit light's index moved
 * with it; paper out draws the pack's letters down in order, as a payment does (court.js deductGold). Answers what
 * could not be placed. @param {any} target @param {number} c @param {number} p
 */
function placeGold(target, c, p) {
  let restC = 0;
  let restP = 0;
  const purse = plus(target.goldPieces);
  const light = () => Number.isSafeInteger(target.lightSourceIndex) && target.lightSourceIndex >= 0;
  /** A piece out of `list` at `i`: the lit light's index follows the pack. @param {any[]} list @param {number} i */
  const drop = (list, i) => {
    list.splice(i, 1);
    if (list === target.items && light() && target.lightSourceIndex > i) target.lightSourceIndex -= 1;
  };
  if (goldMove(c) && c > 0) target.goldPieces = purse + c;
  else if (goldMove(c)) {
    let owed = -c;
    const take = Math.min(purse, owed);
    target.goldPieces = purse - take;
    owed -= take;
    for (const list of owed > 0 ? goldLists(target) : [])
      for (let i = 0; i < list.length && owed > 0; i++) {
        if (!isCoins(list[i])) continue;
        const have = plus(list[i].stackCount);
        const t = Math.min(have, owed);
        owed -= t;
        if (t >= have) drop(list, i--);
        else list[i].stackCount = have - t;
      }
    restC = owed ? -owed : 0;
  }
  if (goldMove(p) && p > 0) {
    (Array.isArray(target.items) ? target.items : (target.items = [])).unshift(realmLetterOfCredit(p));
    if (light()) target.lightSourceIndex += 1;
  } else if (goldMove(p)) {
    let owed = -p;
    const items = Array.isArray(target.items) ? target.items : [];
    for (let i = 0; i < items.length && owed > 0; i++) {
      if (!isLetter(items[i])) continue;
      const v = plus(items[i].value);
      if (owed < v) {
        items[i].value = v - owed;
        owed = 0;
        break;
      }
      owed -= v;
      drop(items, i--);
    }
    restP = owed ? -owed : 0;
  }
  return { c: restC, p: restP };
}

/**
 * A skill's uses after `n` more, by the tally's own branch (skills.js tallySkill): past 100, for a skill that may pass
 * it, no clamp and nothing at 200; otherwise DFU's clamp, at 100 too.
 * @param {number} have @param {number} n @param {number} value @param {boolean} mayPass
 */
export function usesAfter(have, n, value, mayPass) {
  if (value >= SKILL_PASS && mayPass) return value >= SKILL_TOP ? have : have + n;
  return Math.min(have + n, USES_CLAMP);
}

/**
 * Change `ch` placed in `target` in place: a save or a live character, which name their skills and gold alike. Online
 * a mastered skill may pass 100 (masterSkills.js). `only` keeps the skills to those slots. Answers what could not be
 * placed: uses at 200 or the clamp, a shift that would go below 0, gold the lists do not hold.
 * @param {any} target @param {{ u?: Record<string, number>, d?: Record<string, number>, c?: number, p?: number }} ch @param {readonly number[] | null} [only]
 */
export function placeChange(target, ch, only = null) {
  /** @type {{ u: Record<string, number>, d: Record<string, number>, c: number, p: number }} */
  const rest = { u: {}, d: {}, c: 0, p: 0 };
  if (!record(target) || !record(ch)) return rest;
  if (goldIn(ch)) Object.assign(rest, placeGold(target, num(ch.c), num(ch.p)));
  const uses = Array.isArray(target.skillUses) ? target.skillUses : (target.skillUses = []);
  const skills = Array.isArray(target.skills) ? target.skills : [];
  const mastered = Array.isArray(target.masteredSkills) ? target.masteredSkills : [];
  const slot = (/** @type {string} */ s) => {
    const i = Number(s);
    if (only && !only.includes(i)) return -1;
    while (uses.length <= i) uses.push(0);
    return i;
  };
  if (usesValid(ch.u))
    for (const [s, n] of Object.entries(/** @type {Record<string, number>} */ (ch.u))) {
      const i = slot(s);
      if (i < 0) continue;
      const have = num(uses[i]);
      uses[i] = usesAfter(have, n, num(skills[i]), mastered.includes(i));
      if (uses[i] - have < n) rest.u[s] = n - (uses[i] - have);
    }
  if (shiftsValid(ch.d))
    for (const [s, n] of Object.entries(/** @type {Record<string, number>} */ (ch.d))) {
      const i = slot(s);
      if (i < 0) continue;
      const have = num(uses[i]);
      uses[i] = Math.max(0, have + n);
      if (uses[i] - have !== n) rest.d[s] = n - (uses[i] - have);
    }
  return rest;
}

/** `save` with change `ch` placed, a fresh copy, and what could not be placed. @param {any} save @param {any} ch @param {readonly number[] | null} [only] */
export function applyChange(save, ch, only = null) {
  // gold reaches into the lists, so a change that moves it is placed on a whole copy
  const base = record(save) ? (goldIn(ch) ? structuredClone(save) : save) : {};
  const out = { ...base, skillUses: Array.isArray(save?.skillUses) ? [...save.skillUses] : [] };
  return { save: out, rest: placeChange(out, ch, only) };
}

/**
 * Whether uses weighed at `w` (`[value, mastered 0|1]`, ownSeats.js useMarksValid) go into a skill the save holds at
 * `value`, mastered or not. Below 100 a use counts whole at any value, so two values below it weigh alike. From 100 the
 * weight reads the value and the mastery, so both must be the save's. A use with no mark goes in only below 100.
 * @param {number} value @param {boolean} mastered @param {unknown} w
 */
export function weighedAlike(value, mastered, w) {
  if (!Array.isArray(w)) return value < SKILL_PASS;
  const [v, m] = w;
  if (value < SKILL_PASS && v < SKILL_PASS) return true;
  return v === value && (m === 1) === mastered;
}

/** The told changes after `ca`, the number the page last applied. @param {unknown} tl @param {number} ca */
export const changesAfter = (tl, ca) => (Array.isArray(tl) ? tl.filter((c) => changeValid(c) && c.n > ca) : []);

/** What `changes` move each slot by, uses and shifts together. @param {any[]} changes @returns {Record<string, number>} */
export function movedBy(changes) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const c of changes)
    for (const part of [c.u, c.d])
      if (record(part)) for (const [s, n] of Object.entries(part)) out[s] = (out[s] ?? 0) + n;
  return out;
}

/** What `changes` move the gold by, coin and paper apart. @param {any[]} changes */
export function goldMoved(changes) {
  let c = 0;
  let p = 0;
  for (const ch of changes) {
    if (goldMove(ch?.c)) c += ch.c;
    if (goldMove(ch?.p)) p += ch.p;
  }
  return { c, p };
}

/** The told list as a save keeps it: valid changes, numbered up to `tn`, the last TOLD_MAX. @param {unknown} tl @param {number} tn */
export const toldOf = (tl, tn) =>
  Array.isArray(tl)
    ? tl
        .filter((c) => changeValid(c) && c.n <= tn)
        .slice(-TOLD_MAX)
        .map((c) => ({ ...c }))
    : [];
