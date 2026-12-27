// @ts-check
// The pieces a character owns, as its home keeps them (server/src/characterHome.js). A single piece is known by its
// id and by a print of its power; a stacking kind by a key and a count. A piece arrives only when the home accepts it
// (arrivalVerdict), and every save the page sends is kept to what the home holds (packSettled): a piece it does not
// know is dropped, an id is kept once, a piece's power is the home's, a stack is at most the home's count. Losing,
// using and moving are free. What leaves with no word is gone for good: only what the page said it put down for
// others may come back. Pure: the home, the page and the tests run it.
import { possessedItemLists, standingHolders } from '../../systems/item/possessedItems.js';
import { isStackable, isGoldPieces, stackOpen, isEnchanted } from '../../systems/inventory.js';
import { leafRowStacks } from '../../systems/item/lawLeafRows.js';
import { setItemFields, isAmmunition } from '../../systems/item/itemTemplates.js';
import { REALM_LETTER_TEMPLATE } from './realmGoldLaw.js';
import { keyOf } from './claimBook.js';
import { proofValid } from './proofBook.js';
import {
  PIECE_UID_RE,
  ARRIVALS_MAX,
  ACCEPTED_MAX,
  AWAY_MAX,
  STACK_ROOMS_MAX,
  OFFERED_MAX,
  WORN_MAX,
  wearOk,
  pieceBookOf,
} from './pieceBookShape.js';
import { MENDS_PAID_MAX, UNPROVED_MAX } from './pieceBookShape.js';
import { skillsAllHeld } from './saveOwners.js';
import { splitStack } from '../../systems/inventory.js';
import {
  isFood,
  foodName,
  waterskinName,
  TEMPLATE as NEEDS_ITEM,
  SURVIVAL_GROUP,
  FOOD_STAGE,
  WATERSKIN_CAPACITY_KG,
} from '../../systems/survival/food.js';

export { PIECE_UID_RE, ARRIVALS_MAX, ACCEPTED_MAX, AWAY_MAX, STACK_ROOMS_MAX, pieceBookOf };
/** The most pieces one frame tells the wear of. */
export const WEARS_MAX = 32;
/** The most pieces a save's settle names for the log, and the most it hands back whole. */
const SETTLE_NAMED_MAX = 12;
const SETTLE_DETAILS_MAX = 24;
/** @typedef {import('./pieceBookShape.js').PieceBook} PieceBook */

/**
 * The kinds of source an arrival names. A `checked` kind is one the home can prove by itself: the game server's
 * grant, the piece's own return. Every other kind is the page's word: where the home only watches it is accepted and
 * counted, and where the home holds the rules it is refused until the server decides that source itself.
 * @type {Readonly<Record<string, { checked: boolean }>>}
 */
export const PIECE_KINDS = Object.freeze({
  gs: { checked: true },
  // a piece another character put down for this one: proved by that character's home giving it up (giveVerdict)
  pile: { checked: true },
  back: { checked: true },
  find: { checked: false },
  shop: { checked: false },
  quest: { checked: false },
  craft: { checked: false },
  spoil: { checked: false },
  start: { checked: false },
  misc: { checked: false },
  // what the account service made: its made prover's word (server/src/homeMade.js), else the page's
  made: { checked: false },
  // a load gift: its prover's word (server/src/homeGifts.js), else the page's
  gift: { checked: false },
  // a caravan counter's piece, bought or taken: a watched word (claimBook.js CLAIM_WATCHED, server/src/homeWatched.js)
  counter: { checked: false },
});

/** The fields a page may change on a piece with no word to the home: wear, where it is worn, the player's marks,
 *  what the player knows of it (identified), how it is worn (a hood up or down: its variant) and whether it came
 *  off a quest foe's body (its clone's mark). None is power. */
const FREE_FIELDS = new Set([
  'uid',
  'currentCondition',
  'stackCount',
  'equipSlot',
  'acquired',
  'locked',
  'junk',
  'appearance',
  'glowSet',
  'wagonLook',
  'wagonEntry',
  'decks',
  'stolen',
  'counterBought',
  'counterPaid',
  'counterValue',
  'socketBought',
  'foundCondition',
  'selfMended',
  'untaken',
  'horseFed',
  'soulBoundReleased',
  'questItem',
  'questUID',
  'questSymbol',
  'questKey',
  'isIdentified',
  'variant',
  'questClone',
]);
/** The fields that fall to nothing in use, and are free to fall: a trapped soul spent, a poison used up. */
/** The free fields, read where a piece is held to a mint's own (roadLaw.js). */
export const PIECE_FREE_FIELDS = /** @type {ReadonlySet<string>} */ (FREE_FIELDS);
const SPENT_FIELDS = Object.freeze(['trappedSoulType', 'poisonType']);
const spent = (/** @type {unknown} */ v) => v == null || v === -1;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** Book `b`, in place, with piece `uid` marked taken in on the page's word alone (handOverLaw.js). @param {any} b @param {string} uid */
const unproved = (b, uid) => {
  b.un = [...(b.un ?? []).filter((/** @type {string} */ u) => u !== uid), uid].slice(-UNPROVED_MAX);
};
/** Book `b`, in place, with `n` more of stacking kind `k` marked so. @param {any} b @param {string} k @param {number} n */
const unprovedCount = (b, k, n) => {
  if (n > 0) b.uc = { ...(b.uc ?? {}), [k]: (b.uc?.[k] ?? 0) + n };
};
const uidOf = (/** @type {any} */ it) => (typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid) ? it.uid : null);

/** Coin and letters of credit: the purse's, never a piece. @param {any} it */
export const isPurse = (it) => isGoldPieces(it) || it?.templateIndex === REALM_LETTER_TEMPLATE;
/** Whether `it` is of a stacking kind, worn or not: it is counted by its key. @param {any} it */
export const stacks = (it) =>
  (Number.isSafeInteger(it?.stackCount) && it.stackCount > 1) ||
  isStackable(it?.equipSlot != null ? { ...it, equipSlot: null } : it) ||
  // a kind whose row only the law's leaves hold: the home's registry has none, and one of it is a stack of one
  (leafRowStacks(it?.templateIndex) && stackOpen({ ...it, equipSlot: null }));
/**
 * Whether a gain of its kind may join `piece`: a record of a stacking kind that no slot wears. The pack never stacks
 * onto a worn piece (inventory.js isStackable), and the item law refuses a worn record counted past one, so a gain
 * beside a worn gem stands as a row of its own. `stacks` still counts the worn piece in its kind.
 * @param {any} piece @returns {boolean}
 */
export const isJoinableStack = (piece) => stacks(piece) && piece.equipSlot == null;
/** How many a record is. @param {any} it */
export const countOf = (it) => (Number.isSafeInteger(it?.stackCount) && it.stackCount > 0 ? it.stackCount : 1);
/** What a stacking kind is, as the home counts it: coarser than the pack's own rule, so two stacks the pack keeps
 *  apart are one count here. @param {any} it */
export const stackKeyOf = (it) =>
  keyOf(
    's',
    [it?.group, it?.templateIndex, it?.material ?? 0, it?.message ?? 0, it?.potionRecipeKey ?? 0, it?.card ?? ''].join(
      '|',
    ),
  );
/** What a stack is beyond its kind's key: a Potent brew's share and a conjured stack's end, the two the pack's own rule
 *  keeps apart (inventory.js stacksWith) that change what it does. A merge or a split keeps both. @param {any} it */
export const stackPowerOf = (it) =>
  keyOf('s', [stackKeyOf(it), it?.potent ?? 0, it?.timeForItemToDisappear ?? 0].join('|'));

/** An arrival as a log line names it: what the page calls the piece, its template and its count, in plain letters.
 *  @param {{ it: any, n?: number }} a */
export const arrivalNamed = (a) =>
  `${String(a.it?.name ?? a.it?.group ?? '?')
    .replace(/[^\w '-]/g, '')
    .slice(0, 40)} #${Number.isSafeInteger(a.it?.templateIndex) ? a.it.templateIndex : '?'}${a.n ? ` x${a.n}` : ''}`;
/** The origin a refused arrival named, for the log: its kind and the list it says it came off, or that it named
 *  none. @param {{ k?: unknown, at?: unknown }} a */
export const arrivalOrigin = (a) =>
  `${String(a?.k ?? '?')
    .replace(/[^\w-]/g, '')
    .slice(0, 16)} off ${typeof a?.at === 'string' ? a.at.replace(/[^\w:.,~-]/g, '').slice(0, 40) : 'no list'}`;
/**
 * Whether `it` is gear: a weapon that is no ammunition, armour, any piece enchanted or rolled with a rarity,
 * affixes, sockets or a sigil, or a gem that holds a soul, which enchants one. Where a home keeps what nothing
 * proves (handOverLaw.js unprovedKeptOf), gear is held to the rules all the same. @param {any} it
 */
export const gearPiece = (it) =>
  record(it) &&
  ((it.group === 'Weapons' && !isAmmunition(it)) ||
    it.group === 'Armor' ||
    isEnchanted(it) ||
    it.rarity != null ||
    it.sigil != null ||
    !spent(it.trappedSoulType) ||
    (Array.isArray(it.affixes) && it.affixes.length > 0) ||
    (Array.isArray(it.sockets) && it.sockets.length > 0));

const KEPT_WHY = Object.freeze({
  kind: 'the page named a source the server does not know',
  gone: 'the server held it as gone (sold, given, put down or used up) and the page has it again',
  changed: 'it came back changed from the piece the server held',
  power: 'its fields changed and no act the server judged changed them',
  stack: 'the pack holds more of the kind than the server counted in',
  piece: 'the pack holds a piece the server has no record of',
  copy: 'the pack holds one piece twice',
  wear: 'its wear rose and the server knows no mend of it',
  mend: 'it stands at a counter for repair and rose with no repair the server judged',
  'stack-power': 'a stack holds units of a make the server has no record of',
  'stack-row': 'a stack is named or mended as no record of the server names or mends it',
  law: 'it is past the bounds the game allows',
});
/** Why the rules would refuse what a home kept unproved, by the word its rule said (`said`: an arrival's kind where
 *  no source was found), in words for the log's reader. @param {string} said */
export const keptWhy = (said) =>
  Object.hasOwn(KEPT_WHY, said)
    ? KEPT_WHY[/** @type {keyof typeof KEPT_WHY} */ (said)]
    : 'no grant, list, stock or quest of the server gave it';

/**
 * A piece's change of power as a log line names it: the piece, and each field that differs, as the home holds it
 * and as the page has it, a few at most. @param {any} was @param {any} now
 */
export function powerNamed(was, now) {
  const short = (/** @type {unknown} */ v) =>
    v === undefined
      ? 'none'
      : JSON.stringify(v)
          .replace(/[^\w .:,\[\]{}"'-]/g, '')
          .slice(0, 28);
  const keys = [...new Set([...Object.keys(was ?? {}), ...Object.keys(now ?? {})])].filter(
    (k) => k !== 'uid' && JSON.stringify(was?.[k]) !== JSON.stringify(now?.[k]),
  );
  const said = keys.slice(0, 5).map((k) => `${k} ${short(was?.[k])} to ${short(now?.[k])}`);
  return `${arrivalNamed({ it: now ?? was })} changed ${said.join('; ') || 'nothing read'}${keys.length > 5 ? ` and ${keys.length - 5} more` : ''}`;
}

/** What names an arrival from one ask of it to the next: a stacking kind's key, else a piece's id or its print.
 *  @param {{ it: any }} a */
export const arrivalKeyOf = (a) => (stacks(a.it) ? `s:${stackKeyOf(a.it)}` : `p:${uidOf(a.it) ?? printOf(a.it)}`);

/** A print of a piece's power: everything but the free fields, a spent field read as nothing. @param {any} it */
export function printOf(it) {
  if (!record(it)) return '';
  /** @type {Record<string, unknown>} */
  const core = {};
  for (const k of Object.keys(it).sort()) {
    if (FREE_FIELDS.has(k) || (k.startsWith('time') && k !== 'timeForItemToDisappear')) continue;
    const v = it[k];
    if (v === undefined || (SPENT_FIELDS.includes(k) && spent(v))) continue;
    core[k] = v;
  }
  return keyOf('p', JSON.stringify(core));
}
/**
 * The fields the needs move on a piece of their own with no word to the home (systems/survival): a food's stage as
 * it spoils, with the name, the picture and the worth that go with the stage and the day its rot is counted from;
 * a waterskin's water as it is drunk from and filled, and its name.
 */
const NEEDS_FIELDS = Object.freeze([
  'foodStage',
  'rotDay',
  'value',
  'name',
  'worldTextureArchive',
  'worldTextureRecord',
  'water',
]);
const whole = (/** @type {unknown} */ v) => (Number.isFinite(v) ? /** @type {number} */ (v) : 0);
/**
 * Whether `now` is `was` as the needs alone move it: a food no fresher and worth no more, named as its stage names
 * it, its rot's day kept once set; a waterskin holding what a waterskin holds. Nothing else of the piece differs.
 * @param {any} was @param {any} now
 */
export function needsMoved(was, now) {
  const skin = was?.templateIndex === NEEDS_ITEM.Waterskin && (was.group == null || was.group === SURVIVAL_GROUP);
  if (!record(was) || !record(now) || !(skin || isFood(was))) return false;
  const bare = (/** @type {any} */ it) => {
    const c = { ...it };
    for (const k of NEEDS_FIELDS) delete c[k];
    return c;
  };
  if (printOf(bare(was)) !== printOf(bare(now)) || whole(now.value) > whole(was.value)) return false;
  if (skin)
    return (
      now.foodStage === was.foodStage &&
      now.rotDay === was.rotDay &&
      whole(now.water) >= 0 &&
      whole(now.water) <= WATERSKIN_CAPACITY_KG &&
      now.name === waterskinName(now)
    );
  if (
    now.water !== was.water ||
    whole(now.foodStage) < whole(was.foodStage) ||
    whole(now.foodStage) > FOOD_STAGE.Putrid
  )
    return false;
  if (Number.isFinite(was.rotDay) && now.rotDay !== was.rotDay) return false;
  return now.name === was.name || now.name === foodName(now);
}
/** Whether `now` is `was` with nothing gained: the same power, a spent field fallen to nothing, or a piece of the
 *  needs' own moved as the needs move it. @param {any} was @param {any} now */
export function onlyFell(was, now) {
  if (printOf(was) === printOf(now)) return true;
  const cleared = { ...was };
  for (const k of SPENT_FIELDS) if (spent(now?.[k])) delete cleared[k];
  return printOf(cleared) === printOf(now) || needsMoved(was, now);
}

/**
 * What a save holds: its single pieces by id (`by`, the first of each id), the single pieces with no id or an id
 * seen before (`loose`), and the count of each stacking kind (`counts`).
 * @param {any} save
 */
export function piecesOf(save) {
  /** @type {Map<string, any>} */
  const by = new Map();
  /** @type {any[]} */
  const loose = [];
  /** @type {Map<string, number>} */
  const counts = new Map();
  for (const list of possessedItemLists(save, { crossed: true }))
    for (const it of list) {
      if (!record(it) || isPurse(it)) continue;
      if (stacks(it)) {
        const k = stackKeyOf(it);
        counts.set(k, (counts.get(k) ?? 0) + countOf(it));
        continue;
      }
      const uid = uidOf(it);
      if (uid && !by.has(uid)) by.set(uid, it);
      else loose.push(it);
    }
  return { by, loose, counts };
}

/** Whether `a` is an arrival as a page asks it: an id of its own, a kind's name, the piece, and a proof when it
 *  carries one (proofBook.js). @param {any} a */
export const arrivalValid = (a) =>
  record(a) &&
  typeof a.i === 'string' &&
  /^[0-9a-f]{16}$/.test(a.i) &&
  typeof a.k === 'string' &&
  /^[a-z]{1,16}$/.test(a.k) &&
  record(a.it) &&
  !isPurse(a.it) &&
  (a.from === undefined || (typeof a.from === 'string' && /^[0-9a-zA-Z_-]{1,64}$/.test(a.from))) &&
  (a.n === undefined || (Number.isSafeInteger(a.n) && a.n > 0 && a.n <= 65_535)) &&
  (a.pay === undefined || (Number.isSafeInteger(a.pay) && a.pay > 0 && a.pay <= 1_000_000_000)) &&
  (a.tn === undefined || (Number.isSafeInteger(a.tn) && a.tn >= 0 && a.tn <= 0xffffffff)) &&
  proofValid(a.pf);
/** Whether `o` is an offer as a page says it: a piece by its id, a stack by its key and count, or gold. @param {any} o */
export const offerValid = (o) =>
  record(o) &&
  ((typeof o.uid === 'string' && PIECE_UID_RE.test(o.uid)) ||
    (typeof o.key === 'string' &&
      /^[0-9a-z]{1,11}$/.test(o.key) &&
      Number.isSafeInteger(o.n) &&
      o.n > 0 &&
      o.n <= 65_535) ||
    (Number.isSafeInteger(o.g) && o.g > 0 && o.g <= 1_000_000_000));
/** Whether `w` is a piece's wear as a page tells it: the piece's id and its wear now. @param {any} w */
export const wearValid = (w) =>
  Array.isArray(w) && w.length === 2 && typeof w[0] === 'string' && PIECE_UID_RE.test(w[0]) && wearOk(w[1]);
/** Whether `m` is a pack frame: its number, and arrivals (`as`), changes of power (`us`), offers (`of`) or wear
 *  (`ws`), each within its most, no id twice. @param {any} m */
export const packFrameOk = (m) => {
  if (!record(m) || !Number.isSafeInteger(m.q) || m.q < 0) return false;
  const as = m.as === undefined ? [] : m.as;
  const us = m.us === undefined ? [] : m.us;
  const of = m.of === undefined ? [] : m.of;
  const ws = m.ws === undefined ? [] : m.ws;
  if (!Array.isArray(as) || !Array.isArray(us) || !Array.isArray(of) || !Array.isArray(ws)) return false;
  if (as.length + us.length + of.length + ws.length === 0) return false;
  if (as.length > ARRIVALS_MAX || us.length > ARRIVALS_MAX || of.length > ARRIVALS_MAX || !of.every(offerValid))
    return false;
  // `ws`: the wear of held pieces as it stands now, one word a piece; `n` the page's count of saves taken
  if (ws.length > WEARS_MAX || !ws.every(wearValid) || new Set(ws.map((w) => w[0])).size !== ws.length) return false;
  if (m.n !== undefined && !(Number.isSafeInteger(m.n) && m.n >= 0)) return false;
  if (!as.every(arrivalValid) || !us.every((u) => arrivalValid({ k: 'power', ...u }) && !!uidOf(u.it))) return false;
  return new Set([...as, ...us].map((/** @type {any} */ a) => a.i)).size === as.length + us.length;
};

/**
 * The id of the piece the home took as `item` when the page never heard the id: the answer to its arrival was lost,
 * so the page holds the piece with no id and asks for it again. Only a crafted piece answers, since its provenance
 * makes its print its own: one with no id, the print of a piece taken since the last save (the book's `ar`) that the
 * home still holds (`holds`). Null for any other piece. A copy answered so is no second piece, since an id is kept once.
 * @param {PieceBook | null} book @param {any} item @param {(uid: string) => boolean} holds
 * @returns {string | null}
 */
export function unheardPieceOf(book, item, holds) {
  if (!record(item) || uidOf(item) !== null || typeof item.provenance !== 'string' || stacks(item)) return null;
  const print = printOf(item);
  const taken = (pieceBookOf(book)?.ar ?? []).find(([uid, takenPrint]) => takenPrint === print && holds(uid));
  return taken ? taken[0] : null;
}

/**
 * Whether `item` is a single piece the home already holds under its id with nothing gained: in the save it keeps
 * (`held`), or taken in since that save (the book's `ar`). A page sends such a piece again at a join. The item law
 * judges new pieces only: a held piece is judged at each checkpoint, where staff may excuse it, so refusing it here
 * would drop a piece the character owns.
 * @param {PieceBook} book @param {ReturnType<typeof piecesOf>} held @param {any} item
 */
function heldUnchanged(book, held, item) {
  const uid = uidOf(item);
  if (!uid || stacks(item) || (book.gv ?? []).includes(uid)) return false;
  const kept = held.by.get(uid);
  if (kept) return onlyFell(kept, item);
  const print = printOf(item);
  return (book.ar ?? []).some(([acceptedUid, acceptedPrint]) => acceptedUid === uid && acceptedPrint === print);
}

/**
 * One arrival answered on what the home's save holds (`held`) and the ids the game server granted. A single piece
 * answers `uid`, accepted under that id, or `has`. A stacking kind says how many the page holds (`n`) and answers
 * `most`, how many the home allows. `no` is a refusal's reason; `why` an unchecked kind let in under `log`.
 * @param {PieceBook | null} book @param {{ i: string, k: string, it: any, n?: number }} a
 * @param {{ held: ReturnType<typeof piecesOf>, granted?: ReadonlySet<string>, stocked?: ReadonlySet<string>, fresh?: ReadonlySet<string>, lawful: (it: any) => boolean, mint: () => string, log?: boolean, late?: boolean }} at `late`: a grant's word may yet come, so an arrival nothing proves answers `wait`; `fresh`: the arrivals a shelf proved, new pieces whose ids the home mints
 * @returns {{ book: PieceBook | null, uid?: string, most?: number, has?: true, no?: string, why?: string }}
 */
export function arrivalVerdict(
  book,
  a,
  { held, granted = new Set(), stocked = new Set(), fresh = new Set(), lawful, mint, log = false, late = false },
) {
  const b = pieceBookOf(book) ?? {};
  const done = () => pieceBookOf(b);
  const kind = Object.hasOwn(PIECE_KINDS, a.k) ? PIECE_KINDS[a.k] : null;
  if (!lawful(a.it) && !heldUnchanged(b, held, a.it)) return { book: done(), no: 'law' };
  const open = (/** @type {boolean} */ proved) => proved || log;
  if (stacks(a.it)) {
    const n = a.n ?? countOf(a.it);
    const k = stackKeyOf(a.it);
    // the home's count, less what was put down for others since its last save, and the room it gave
    let most = (held.counts.get(k) ?? 0) - (b.on?.[k] ?? 0) + (b.sk?.[k] ?? 0);
    // what the character itself put down and nobody took comes back first
    const mine = Math.min(Math.max(0, n - most), b.os?.[k] ?? 0);
    if (mine > 0) {
      b.os = { ...(b.os ?? {}), [k]: (b.os?.[k] ?? 0) - mine };
      b.sk = { ...(b.sk ?? {}), [k]: (b.sk?.[k] ?? 0) + mine };
      most += mine;
    }
    if (n <= most) return { book: done(), most };
    // what left with no word is gone, and says so; a pile's giver has not let go yet, and the page asks again
    const back = Math.min(n - most, b.uk?.[k] ?? 0);
    const no = !kind ? 'kind' : a.k === 'pile' ? 'wait' : back > 0 ? 'gone' : 'source';
    // nothing proves the rise yet and its proof may still come: the stack stands as it is and is asked again
    if (late && no === 'source') return { book: done(), most, no: 'wait' };
    if (!open(false)) return { book: done(), most, no };
    if (back > 0) b.uk = { ...(b.uk ?? {}), [k]: (b.uk?.[k] ?? 0) - back };
    b.sk = { ...(b.sk ?? {}), [k]: (b.sk?.[k] ?? 0) + (n - most) };
    unprovedCount(b, k, n - most);
    return { book: done(), most: n, why: back > 0 ? 'gone' : kind ? a.k : 'kind' };
  }
  const uid = uidOf(a.it);
  const print = printOf(a.it);
  const given = !!uid && (b.gv ?? []).includes(uid);
  // a piece the character put down and nobody took is its own again, as it was put down
  const put = uid && !given ? (b.of ?? []).find(([u]) => u === uid) : null;
  if (put) {
    const mine = held.by.get(uid);
    const same = put[1] === print || (!!mine && onlyFell(mine, a.it));
    if (!same && !log) return { book: done(), no: 'changed' };
    if (!same) unproved(b, uid);
    b.of = (b.of ?? []).filter(([u]) => u !== uid);
    if (!mine) b.ar = [...(b.ar ?? []), /** @type {[string, string]} */ ([uid, print])].slice(-ACCEPTED_MAX);
    return { book: done(), has: true, ...(same ? {} : { why: 'changed' }) };
  }
  if (uid && !given && (held.by.has(uid) || (b.ar ?? []).some(([u]) => u === uid))) return { book: done(), has: true };
  // its giver's home gave it up, or a place's stock did (stockBook.js): the arrival is named by its ask
  const proved = (!!uid && granted.has(uid)) || stocked.has(a.i);
  const away = uid && !proved ? (b.aw ?? []).find(([u]) => u === uid) : null;
  if (away) {
    // it left with no word, so it is gone: where the home only watches, it is taken back in and counted
    if (!log) return { book: done(), no: 'gone' };
    unproved(b, /** @type {string} */ (uid));
    b.aw = (b.aw ?? []).filter(([u]) => u !== uid);
    b.ar = [...(b.ar ?? []), /** @type {[string, string]} */ ([/** @type {string} */ (uid), print])].slice(
      -ACCEPTED_MAX,
    );
    return { book: done(), uid: /** @type {string} */ (uid), why: away[1] !== print ? 'changed' : 'gone' };
  }
  // nothing proves it yet and its proof may still come: it stands in the pack and is asked again
  if (!proved && late && kind && a.k !== 'pile') return { book: done(), no: 'wait' };
  if (!open(proved)) return { book: done(), no: !kind ? 'kind' : a.k === 'pile' ? 'wait' : 'source' };
  // a piece the character gave away and now has back is its own again
  if (proved && given) b.gv = (b.gv ?? []).filter((u) => u !== uid);
  if (proved && uid) b.aw = (b.aw ?? []).filter(([u]) => u !== uid);
  // a shelf's piece is new: an id the page names for it may be another character's piece's, so the home mints it
  const id = (fresh.has(a.i) ? null : uid) ?? mint();
  b.ar = [...(b.ar ?? []), /** @type {[string, string]} */ ([id, print])].slice(-ACCEPTED_MAX);
  if (!proved) unproved(b, id);
  return { book: done(), uid: id, ...(proved ? {} : { why: kind ? a.k : 'kind' }) };
}

/**
 * `book` with a piece bought at a counter noted at what the home took for it: a single piece by its id, `n` of a
 * stacking kind by its key. @param {PieceBook | null} book @param {{ uid?: string, key?: string, n?: number }} what @param {number} cost
 */
export function boughtNoted(book, what, cost) {
  const b = pieceBookOf(book) ?? {};
  if (typeof what.uid === 'string')
    b.bt = [...(b.bt ?? []).filter(([u]) => u !== what.uid), /** @type {[string, number]} */ ([what.uid, cost])];
  else if (typeof what.key === 'string' && Number.isSafeInteger(what.n) && /** @type {number} */ (what.n) > 0) {
    const [n, paid] = b.bk?.[what.key] ?? [0, 0];
    b.bk = { ...(b.bk ?? {}), [what.key]: [n + /** @type {number} */ (what.n), paid + cost] };
  }
  return pieceBookOf(b);
}
/**
 * The room a sale's gold has for what was sold, worth `worth` by the item law: a piece bought at a counter never
 * fetches more than it cost, as the counter's own rule has it. The note of what it cost goes with the piece.
 * @param {PieceBook | null} book @param {{ uid?: string, key?: string, n?: number }} what @param {number} worth
 */
export function soldRoomOf(book, what, worth) {
  const b = pieceBookOf(book) ?? {};
  if (typeof what.uid === 'string') {
    const note = (b.bt ?? []).find(([u]) => u === what.uid);
    if (!note) return { book: pieceBookOf(b), room: worth };
    b.bt = (b.bt ?? []).filter(([u]) => u !== what.uid);
    return { book: pieceBookOf(b), room: Math.min(worth, note[1]) };
  }
  const sold = /** @type {number} */ (what.n);
  const note = typeof what.key === 'string' ? b.bk?.[what.key] : null;
  if (!note || !(sold > 0)) return { book: pieceBookOf(b), room: worth };
  const [n, paid] = note;
  const m = Math.min(sold, n);
  const cost = Math.floor((paid * m) / n);
  const each = worth / sold;
  const rest = { ...b.bk };
  if (n - m > 0) rest[/** @type {string} */ (what.key)] = [n - m, paid - cost];
  else delete rest[/** @type {string} */ (what.key)];
  b.bk = rest;
  return { book: pieceBookOf(b), room: Math.floor(Math.min(each * m, cost) + each * (sold - m)) };
}

/**
 * The part of a sale's room that was the worth of what the home took in on the page's word: a marked piece's whole
 * room, a marked kind's share, the marked count sold first. Answers the book after and that gold.
 * @param {PieceBook | null} book @param {{ uid?: string, key?: string, n?: number }} what @param {number} room
 */
export function soldUnproved(book, what, room) {
  const b = pieceBookOf(book) ?? {};
  if (typeof what.uid === 'string') return { book: pieceBookOf(b), over: (b.un ?? []).includes(what.uid) ? room : 0 };
  const n = Number.isSafeInteger(what.n) ? /** @type {number} */ (what.n) : 0;
  const marked = typeof what.key === 'string' ? Math.min(n, b.uc?.[what.key] ?? 0) : 0;
  if (!(marked > 0)) return { book: pieceBookOf(b), over: 0 };
  b.uc = {
    ...b.uc,
    [/** @type {string} */ (what.key)]: /** @type {number} */ (b.uc?.[/** @type {string} */ (what.key)]) - marked,
  };
  return { book: pieceBookOf(b), over: Math.floor((room * marked) / n) };
}

/**
 * What a character puts down for others, told as it does it: a piece it holds (`uid`), or so many of a stacking
 * kind (`key`, `n`). Only what the home holds can be offered, and a piece once. A piece is offered as the page put
 * it down (`it`) where that only fell from the home's. A save may have left the thing out before its word came:
 * then it is offered out of what is gone. Answers the book after and whether the offer stands.
 * @param {PieceBook | null} book @param {{ by: Map<string, any>, counts: Map<string, number> }} held
 * @param {{ uid?: unknown, it?: unknown, key?: unknown, n?: unknown }} o
 */
export function offerVerdict(book, held, o) {
  const b = pieceBookOf(book) ?? {};
  const no = () => ({ book: pieceBookOf(b), ok: false });
  if (typeof o?.uid === 'string') {
    if ((b.of ?? []).some(([u]) => u === o.uid) || (b.gv ?? []).includes(o.uid)) return no();
    const it = held.by.get(o.uid);
    const left = it ? null : (b.aw ?? []).find(([u]) => u === o.uid);
    if (!it && !left) return no();
    if (left) b.aw = (b.aw ?? []).filter(([u]) => u !== o.uid);
    const print = left ? left[1] : printOf(record(o.it) && onlyFell(it, o.it) ? o.it : it);
    b.of = [...(b.of ?? []), /** @type {[string, string]} */ ([o.uid, print])].slice(-OFFERED_MAX);
    return { book: pieceBookOf(b), ok: true };
  }
  const n = /** @type {number} */ (o?.n);
  if (typeof o?.key !== 'string' || !Number.isSafeInteger(n) || n <= 0) return no();
  const have = Math.max(0, (held.counts.get(o.key) ?? 0) - (b.on?.[o.key] ?? 0));
  const saved = Math.min(n, have);
  const late = Math.min(n - saved, b.uk?.[o.key] ?? 0);
  const told = saved + late;
  // a bare count gone (a round loosed) is taken for as many as the home can account for: a shaft loosed, picked up
  // and loosed again inside one read is told twice and left once. Anything sold, used or put down whole is all or none
  const bare = Object.keys(o).every((f) => f === 'key' || f === 'n');
  if (told <= 0 || (told < n && !bare)) return no();
  b.os = { ...(b.os ?? {}), [o.key]: (b.os?.[o.key] ?? 0) + told };
  b.on = { ...(b.on ?? {}), [o.key]: (b.on?.[o.key] ?? 0) + saved };
  // put down with its record, the count is noted by its power too, so the save gives up that power first (handedOut)
  const power = record(o.it) && stacks(o.it) && stackKeyOf(o.it) === o.key ? stackPowerOf(o.it) : null;
  const put = /** @type {any} */ (b);
  if (power && saved > 0) put.ot = { ...(put.ot ?? {}), [power]: (put.ot?.[power] ?? 0) + saved };
  if (late > 0) b.uk = { ...(b.uk ?? {}), [o.key]: (b.uk?.[o.key] ?? 0) - late };
  return { book: pieceBookOf(b), ok: true };
}

/**
 * What a home gives up to another character's home, which asked for it by name: a piece its character put down for
 * others (`uid`, with the print it was put down with), or so many of a stacking kind (`key`, `n`). Only what was
 * offered is given, and once: a piece sold or stored is no offer. Answers the book after and whether it was given.
 * @param {PieceBook | null} book @param {{ uid?: unknown, print?: unknown, key?: unknown, n?: unknown }} ask
 */
export function giveVerdict(book, ask) {
  const b = pieceBookOf(book) ?? {};
  if (typeof ask?.uid === 'string') {
    const at = (b.of ?? []).findIndex(([u, p]) => u === ask.uid && p === ask.print);
    if (at < 0) return { book: pieceBookOf(b), ok: false };
    b.of = (b.of ?? []).filter((_, i) => i !== at);
    // his no more, though his save still holds it until the next one
    b.gv = [...(b.gv ?? []), ask.uid].slice(-OFFERED_MAX);
    return { book: pieceBookOf(b), ok: true };
  }
  const n = /** @type {number} */ (ask?.n);
  if (typeof ask?.key !== 'string' || !Number.isSafeInteger(n) || n <= 0) return { book: pieceBookOf(b), ok: false };
  const have = b.os?.[ask.key] ?? 0;
  if (have < n) return { book: pieceBookOf(b), ok: false };
  b.os = { ...(b.os ?? {}), [ask.key]: have - n };
  return { book: pieceBookOf(b), ok: true };
}

/** The name the game's field setter gives a piece that has none, or nothing where it gives none. @param {any} it */
function templateNameOf(it) {
  try {
    return setItemFields(it)?.name;
  } catch {
    return undefined;
  }
}
/**
 * Whether `now` is `was` with only a name or a worth it lacked filled in, each as the game's own field setter fills
 * it from the piece's template (item/itemTemplates.js setItemFields). A piece minted with neither, a quest's letter
 * or a looted recipe, is named and priced by its page at the next load: the home works the same fill out and takes
 * that alone, so any other name or worth is still a change. @param {any} was @param {any} now
 */
export function fieldsFilled(was, now) {
  if (!record(was) || !record(now) || (was.name !== undefined && was.value !== undefined)) return false;
  let set = null;
  try {
    set = setItemFields(was);
  } catch {
    return false;
  }
  const whole = {
    ...was,
    ...(was.name === undefined && set?.name !== undefined ? { name: set.name } : {}),
    ...(was.value === undefined && set?.value !== undefined ? { value: set.value } : {}),
  };
  return printOf(whole) === printOf(now);
}

/**
 * A change of a held piece's power answered: `was` the piece as the home holds it, `it` as the page has it. A piece
 * that only fell is accepted. Any other change is the page's word: accepted and counted where the home only watches,
 * refused where it holds the rules, until the server decides that craft itself.
 * @param {PieceBook | null} book @param {any} was @param {any} it @param {{ lawful: (it: any) => boolean, log?: boolean }} at
 * @returns {{ book: PieceBook | null, ok: boolean, why?: string }}
 */
export function powerVerdict(book, was, it, { lawful, log = false }) {
  const b = pieceBookOf(book) ?? {};
  const uid = uidOf(it);
  if (!uid || !record(was) || !lawful(it)) return { book: pieceBookOf(b), ok: false, why: 'law' };
  // a name or a worth the piece lacked, filled as its own template fills it, is the same piece told whole
  const same = onlyFell(was, it) || fieldsFilled(was, it);
  if (!same && !log) return { book: pieceBookOf(b), ok: false, why: 'source' };
  if (!same) unproved(b, uid);
  b.up = [...(b.up ?? []).filter(([u]) => u !== uid), /** @type {[string, string]} */ ([uid, printOf(it)])].slice(
    -ACCEPTED_MAX,
  );
  return { book: pieceBookOf(b), ok: true, ...(same ? {} : { why: 'power' }) };
}

/**
 * A piece's wear told by its page: `was` the piece as the home holds it, `c` its wear now, `n` the page's count of
 * saves taken. Wear falls freely. A rise the home was not told the cause of is the page's word: taken and counted
 * where the home only watches, refused where it holds the rules, with the wear the home holds (`have`).
 * @param {PieceBook | null} book @param {any} was @param {[string, number]} told @param {number} n @param {{ log?: boolean }} at
 * @returns {{ book: PieceBook | null, ok: boolean, have?: number, why?: string }}
 */
export function wearVerdict(book, was, [uid, c], n, { log = false } = {}) {
  const b = pieceBookOf(book) ?? {};
  if (!record(was)) return { book: pieceBookOf(b), ok: false };
  const told = (b.wr ?? []).find(([u]) => u === uid);
  const have = told ? told[1] : wearOk(was.currentCondition) ? was.currentCondition : null;
  const rose = have != null && c > have;
  // a mend a repair act paid for explains one rise; a piece left at a counter rises by no other, where skills are held
  if (rose && mendSpent(b, uid, c)) {
    b.wr = [...(b.wr ?? []).filter(([u]) => u !== uid), /** @type {[string, number, number]} */ ([uid, c, n])].slice(
      -WORN_MAX,
    );
    return { book: pieceBookOf(b), ok: true };
  }
  if (rose && counterMend(was))
    return { book: pieceBookOf(b), ok: false, have: /** @type {number} */ (have), why: 'mend' };
  if (rose && !log) return { book: pieceBookOf(b), ok: false, have: /** @type {number} */ (have) };
  b.wr = [...(b.wr ?? []).filter(([u]) => u !== uid), /** @type {[string, number, number]} */ ([uid, c, n])].slice(
    -WORN_MAX,
  );
  return { book: pieceBookOf(b), ok: true, ...(rose ? { why: 'wear' } : {}) };
}

/**
 * A piece's wear a big boss's cast spent (`spent`, ownedFields.js): `was` the piece as the home holds it, `c` the wear
 * the server counted from, `w` the wear left. It is told wear laid on the home's copy alone (wearLaid), so an honest
 * page saves the same wear and one that kept the piece whole is set back; told twice, it is the same word. A piece held
 * more worn already, or mended past `c` since the server read it, keeps the home's wear. Answers the book after.
 * @param {PieceBook | null} book @param {any} was @param {{ u: string, c: number, w: number }} ev
 */
export function wearSpent(book, was, { u, c, w }) {
  const b = pieceBookOf(book) ?? {};
  if (!record(was)) return pieceBookOf(b);
  const told = (b.wr ?? []).find(([id]) => id === u);
  const have = told ? told[1] : wearOk(was.currentCondition) ? was.currentCondition : null;
  if (have == null || have > c || w >= have) return pieceBookOf(b);
  // as told before the page's first save: the server cannot know which save the cast came after, so it is never laid
  // over a page's save, only held against one
  b.wr = [...(b.wr ?? []).filter(([id]) => id !== u), /** @type {[string, number, number]} */ ([u, w, 0])].slice(
    -WORN_MAX,
  );
  return pieceBookOf(b);
}

/**
 * The wear a book holds told laid on the pieces of `save`, in place: every word, or with `since` only those told
 * after the page took its save numbered `since`. Answers how many pieces moved.
 * @param {any} save @param {PieceBook | null} book @param {number} [since]
 */
export function wearLaid(save, book, since = -1) {
  const told = new Map((pieceBookOf(book)?.wr ?? []).filter((e) => e[2] >= since).map((e) => [e[0], e[1]]));
  if (!told.size) return 0;
  let n = 0;
  for (const list of possessedItemLists(save, { crossed: true }))
    for (const it of list) {
      const c = record(it) ? told.get(/** @type {string} */ (uidOf(it))) : undefined;
      if (c === undefined || it.currentCondition === c) continue;
      it.currentCondition = c;
      n++;
    }
  return n;
}
/** The told wear laid on `save` and let go of the book, as a fold does. Answers the book after. @param {any} save @param {PieceBook | null} book */
export function wearFolded(save, book) {
  const b = pieceBookOf(book);
  if (!b?.wr) return b;
  wearLaid(save, b);
  delete b.wr;
  return pieceBookOf(b);
}
/** The mends book `b` holds paid for. @param {any} b @returns {[string, number][]} */
const mendsOf = (b) => (Array.isArray(b?.rp) ? b.rp : []);
/**
 * A repair the judge priced (systems/tradeActs.js), kept in the book: each piece it named that the save holds may rise
 * once, to its whole, as the counter mends it. A mend asked again for a piece replaces its first.
 * @param {PieceBook | null} book @param {any} save @param {unknown} uids @returns {PieceBook | null}
 */
export function mendsPaid(book, save, uids) {
  const b = /** @type {any} */ (pieceBookOf(book) ?? {});
  const named = new Set(Array.isArray(uids) ? uids.filter((u) => typeof u === 'string' && PIECE_UID_RE.test(u)) : []);
  const held = piecesOf(save).by;
  const kept = mendsOf(b).filter(([u]) => !named.has(u));
  for (const u of named) {
    const whole = held.get(u)?.maxCondition;
    if (wearOk(whole)) kept.push([u, whole]);
  }
  b.rp = kept.slice(-MENDS_PAID_MAX);
  return pieceBookOf(b);
}
/** Whether a mend paid for explains piece `uid` risen to wear `c`, in place: the mend is spent. @param {any} b @param {string} uid @param {number} c */
function mendSpent(b, uid, c) {
  const i = mendsOf(b).findIndex(([u, whole]) => u === uid && c <= whole);
  if (i < 0) return false;
  b.rp = mendsOf(b).filter((_, j) => j !== i);
  return true;
}
/** Whether a piece stands left at a counter (repairService.js isBeingRepaired) while the home holds every skill: then
 *  the repair act is how it mends, and a rise no act paid for is the page's word. @param {any} piece */
const counterMend = (piece) => skillsAllHeld() && record(piece) && piece.repairData != null;
/** Whether `now` has more wear left than `was`: a rise, which only the home's own word explains. @param {any} was @param {any} now */
const wearRose = (was, now) =>
  wearOk(was?.currentCondition) && wearOk(now?.currentCondition) && now.currentCondition > was.currentCondition;

/**
 * A page's save kept to what the home holds, in place (`held` its save, `book` its piece book, `arrived` the pieces
 * accepted since). Where the home holds the rules (`on`): a piece it does not know, or one that left with no word,
 * is dropped; an id is kept once; a changed piece is put back as the home holds it, or dropped where it holds no
 * copy; a stack is cut to the home's count, and a fall gives no room to rise; wear risen past the wear told is set
 * back (wearLaid). Where it only watches, each is counted. Answers the book, `said` by rule, `named`, `dropped`, `back`.
 * @param {any} paged @param {any} held @param {PieceBook | null} book @param {{ on: boolean, mint: () => string, arrived?: ReadonlyMap<string, any>, since?: number, served?: ReadonlyMap<string, { it: any, n: number }[]>, loose?: ((it: any) => boolean) | null }} at `loose`: where it watches, only a piece this takes is watched; any other is held to the rules
 */
export function packSettled(
  paged,
  held,
  book,
  { on, mint, arrived = new Map(), since = Infinity, served = new Map(), loose = null },
) {
  const b = pieceBookOf(book) ?? {};
  const holds = (/** @type {any} */ it) => on || (!!loose && !loose(it));
  wearLaid(held, b);
  const laid = wearLaid(paged, b, since);
  const was = piecesOf(held);
  const accepted = new Map([...(b.ar ?? []), ...(b.up ?? [])]);
  const away = new Map(b.aw ?? []);
  // what the character put down for others: a piece given is its own no more, and one still offered is not away
  const given = new Set(b.gv ?? []);
  const offered = new Map(b.of ?? []);
  const put = b.on ?? {};
  /** @type {Record<string, number>} */
  const said = {};
  /** @type {string[]} */
  const named = [];
  /** @type {{ k: string, it: any, mine: any, held: boolean }[]} each piece a rule spoke of, as the page had it and as the home holds it */
  const details = [];
  /** @type {Record<string, number>} by rule, the pieces held to the rules where only some are watched */
  const strict = {};
  const say = (/** @type {string} */ k, /** @type {any} */ it, /** @type {any} */ mine = null) => {
    said[k] = (said[k] ?? 0) + 1;
    // where only some pieces are watched, the reader is told which the rules held all the same
    const held = !on && (holds(it) || (!!mine && holds(mine))) ? ' (held to the rules)' : '';
    if (held) strict[k] = (strict[k] ?? 0) + 1;
    if (named.length < SETTLE_NAMED_MAX)
      named.push(`${k} ${arrivalNamed({ it, ...(stacks(it) ? { n: countOf(it) } : {}) })}${held}`);
    if (details.length < SETTLE_DETAILS_MAX)
      details.push({ k, it: { ...it }, mine: record(mine) ? { ...mine } : null, held: on || held !== '' });
  };
  /** @type {string[]} */
  const dropped = [];
  /** @type {any[]} */
  const back = [];
  const seen = new Set();
  /** @type {Map<string, number>} */
  const counts = new Map();
  const room = { ...(b.sk ?? {}) };
  // the records taken out and the ones put back, for a piece set out in a room (decorKept)
  /** @type {Set<any>} */
  const out = new Set();
  /** @type {Map<any, any>} */
  const swap = new Map();
  // a crafted piece the home took under an id the page never heard stands here with no id, and the piece taken not at
  // all: it is that piece, under that id, and stays unheard until a save holds the id (unheardPieceOf)
  const pageIds = new Set(
    [...possessedItemLists(paged, { crossed: true })]
      .flat()
      .map(uidOf)
      .filter((uid) => uid !== null),
  );
  /** @type {Set<string>} the ids this save's pieces took as unheard pieces */
  const unheard = new Set();
  const takenNotHeard = (/** @type {string} */ uid) =>
    !pageIds.has(uid) && !unheard.has(uid) && (arrived.has(uid) || was.by.has(uid));
  for (const list of possessedItemLists(paged, { crossed: true })) {
    for (let i = 0; i < list.length; i++) {
      const it = list[i];
      if (!record(it) || isPurse(it)) continue;
      if (stacks(it)) {
        const k = stackKeyOf(it);
        const have = counts.get(k) ?? 0;
        const most = (was.counts.get(k) ?? 0) - (put[k] ?? 0) + (room[k] ?? 0);
        const n = countOf(it);
        if (have + n > most) {
          say('stack', it);
          if (!holds(it)) unprovedCount(b, k, have + n - Math.max(most, have));
          else {
            const keep = Math.max(0, most - have);
            if (keep <= 0) out.add(list.splice(i--, 1)[0]);
            else it.stackCount = keep;
            counts.set(k, have + keep);
            continue;
          }
        }
        counts.set(k, have + n);
        continue;
      }
      const unheardId = unheardPieceOf(b, it, takenNotHeard);
      if (unheardId) {
        it.uid = unheardId;
        unheard.add(unheardId);
      }
      const uid = uidOf(it);
      const known =
        !!uid && !given.has(uid) && (was.by.has(uid) || accepted.has(uid) || away.has(uid) || offered.has(uid));
      if (!known || seen.has(uid)) {
        say(known ? 'copy' : 'piece', it);
        if (holds(it)) {
          if (uid && !seen.has(uid)) dropped.push(uid);
          out.add(list.splice(i--, 1)[0]);
          continue;
        }
        // where the home only watches, the piece is taken in under an id, so it is counted once
        if (!uid || seen.has(uid)) it.uid = mint();
        unproved(b, it.uid);
        seen.add(it.uid);
        continue;
      }
      const id = /** @type {string} */ (uid);
      const mine = arrived.get(id) ?? was.by.get(id);
      const print = printOf(it);
      // it left with no word and is gone; or the home holds no copy, and it must be as the home recorded it
      const left = away.has(id) && !mine && !accepted.has(id) && !offered.has(id);
      const ok = [accepted.get(id), offered.get(id)].includes(print) || (!!mine && onlyFell(mine, it));
      if (left || !ok) {
        say(left ? 'gone' : 'power', it, mine);
        // a piece that was gear, or is now, is put back as the home holds it
        const hold = holds(it) || (!!mine && holds(mine));
        if (hold && mine) {
          const put = { ...mine, ...(it.equipSlot !== undefined ? { equipSlot: it.equipSlot } : {}) };
          list[i] = put;
          back.push(put);
          swap.set(it, put);
        } else if (hold) {
          dropped.push(id);
          out.add(it);
          list.splice(i--, 1);
          continue;
        } else unproved(b, id);
      } else if (mine && wearRose(mine, it) && mendSpent(b, id, it.currentCondition)) {
        // a mend a repair act paid for: the counter's own rise
      } else if (mine && wearRose(mine, it) && (counterMend(mine) || counterMend(it))) {
        // a counter's mend no act paid for is set back where it only watches too: in log, `back` holds these alone
        say('mend', it);
        it.currentCondition = mine.currentCondition;
        back.push({ ...it });
      } else if (mine && wearRose(mine, it)) {
        // wear the home was not told the cause of: the page's word
        say('wear', it, mine);
        if (holds(it) || holds(mine)) {
          it.currentCondition = mine.currentCondition;
          back.push({ ...it });
        }
      }
      // the theft's mark the home holds stays: a page may mark a piece stolen, never clear it (stolenSeized.js)
      if (mine?.stolen === true && record(list[i]) && list[i].stolen !== true) list[i].stolen = true;
      seen.add(id);
      // a piece offered that stands in the save again was taken back
      offered.delete(id);
    }
  }
  const relaid = stackPowersKept(paged, held, b, { on, room, say, out, served });
  decorKept(paged, out, swap);
  // what left with no word is gone: a single piece by its id, a stack by its count
  const gone = [...was.by]
    .filter(([uid]) => !seen.has(uid) && !given.has(uid) && !offered.has(uid))
    .map(([uid, it]) => /** @type {[string, string]} */ ([uid, printOf(it)]));
  b.aw = [...[...away].filter(([uid]) => !seen.has(uid)), ...gone].slice(-AWAY_MAX);
  /** @type {Record<string, number>} */
  const sk = {};
  /** @type {Record<string, number>} */
  const uk = {};
  for (const k of new Set([...was.counts.keys(), ...Object.keys(room), ...Object.keys(b.uk ?? {})])) {
    const base = (was.counts.get(k) ?? 0) - (put[k] ?? 0);
    const n = counts.get(k) ?? 0;
    // room the home gave that this save has not used stands; a fall gives none, and is counted as gone
    const left = Math.min(room[k] ?? 0, base + (room[k] ?? 0) - n);
    if (left > 0) sk[k] = left;
    const lost = (b.uk?.[k] ?? 0) + Math.max(0, base - n) - Math.max(0, n - base - (room[k] ?? 0));
    if (lost > 0) uk[k] = lost;
  }
  b.sk = Object.fromEntries(Object.entries(sk).slice(-STACK_ROOMS_MAX));
  b.uk = Object.fromEntries(Object.entries(uk).slice(-STACK_ROOMS_MAX));
  b.of = [...offered];
  // a mark goes with what the save no longer holds and nobody holds offered
  b.un = (b.un ?? []).filter((u) => seen.has(u) || offered.has(u));
  b.uc = Object.fromEntries(
    Object.entries(b.uc ?? {}).map(([k, n]) => [k, Math.min(n, (counts.get(k) ?? 0) + (b.os?.[k] ?? 0))]),
  );
  delete b.wr;
  // a piece taken under an id the page has not heard stays taken so: its next ask is answered with that id
  const stillUnheard = (b.ar ?? []).filter(([uid]) => unheard.has(uid));
  if (stillUnheard.length) b.ar = stillUnheard;
  else delete b.ar;
  // a grant's marks go with the arrivals accepted: the save holds the piece now, or it is gone
  if (b.pm) b.pm = b.pm.filter((e) => e[0] !== 'g');
  delete b.up;
  delete b.gv;
  delete b.on;
  delete (/** @type {any} */ (b).ot);
  return { book: pieceBookOf(b), said, strict, dropped, back, named, details, laid: laid + relaid };
}

/** Whether a page may change field `k` of a stack with no word: a free field, its name, or a time it carries. @param {string} k */
const stackFree = (k) => FREE_FIELDS.has(k) || (k.startsWith('time') && k !== 'timeForItemToDisappear');
/** A stack's record as the home judges its power: its print with no count and no name. @param {any} it */
const shapeOf = (it) => printOf({ ...it, name: undefined });
/** The record a split of `it` mints (inventory.js splitStack): the fresh mint an honest page holds beside it. @param {any} it */
function splitOf(it) {
  const two = { ...it, stackCount: 2 };
  try {
    return splitStack([two], two, 1) ?? it;
  } catch {
    return it;
  }
}
/** What a stack row holds as the page's own: where it lies and the player's marks on it. Its wear, its name, a
 *  counter's marks and all else are the record's, so a save that sets one sets nothing. @param {string} k */
const stackOwn = (k) =>
  [
    'uid',
    'stackCount',
    'equipSlot',
    'acquired',
    'locked',
    'junk',
    'appearance',
    'glowSet',
    'wagonLook',
    'wagonEntry',
  ].includes(k) ||
  (k.startsWith('time') && k !== 'timeForItemToDisappear');
/** A record as text whatever the order of its fields. @param {any} it */
const rowText = (it) =>
  JSON.stringify(
    Object.keys(it)
      .sort()
      .map((k) => [k, it[k]]),
  );
const wearIn = (/** @type {any} */ it) =>
  typeof it?.currentCondition === 'number' && Number.isFinite(it.currentCondition) ? it.currentCondition : null;
/** `it` laid over, in place, as `like` (a record the home holds) with `n` of it: the page's own fields stay; its wear
 *  only where it fell, a stolen mark where it set one; its name where `names` has it.
 *  @param {any} it @param {any} like @param {number} n @param {ReadonlySet<unknown>} [names] */
function heldLaid(it, like, n, names = new Set()) {
  const was = { ...it };
  for (const k of Object.keys(it)) if (!stackOwn(k)) delete it[k];
  for (const [k, v] of Object.entries(like)) if (!stackOwn(k)) it[k] = structuredClone(v);
  const [had, now] = [wearIn(like), wearIn(was)];
  if (had !== null && now !== null && now < had) it.currentCondition = now;
  if (was.stolen === true) it.stolen = true;
  if (names.has(was.name)) it.name = was.name;
  it.stackCount = n;
  // the row keeps the order its fields stood in, so a row laid as it was reads the same text
  const laid = { ...it };
  for (const k of Object.keys(it)) delete it[k];
  for (const k of [...Object.keys(was), ...Object.keys(laid)]) if (k in laid) it[k] = laid[k];
}

/**
 * Each stack of a page's save held to the power the home holds, in place (packSettled): each power's count (stackPowerOf)
 * at most the home's, past the room it gave the kind (`served`, records, is their power's) and a rise the count rule
 * spoke of; each record one the home holds of its power, or a split's mint. Under the rules a record of another make is
 * laid as the home's, one of its make as that record quietly, and units past their count as an unused power of the
 * kind, or cut; watched, each is counted. Answers how many rows the quiet lay moved.
 * @param {any} paged @param {any} held @param {any} b @param {{ on: boolean, room: Record<string, number>, say: (k: string, it: any, mine?: any) => void, out: Set<any>, served?: ReadonlyMap<string, { it: any, n: number }[]> }} at
 */
function stackPowersKept(paged, held, b, { on, room, say, out, served = new Map() }) {
  let relaid = 0;
  /** @typedef {{ k: string, n: number, recs: any[], shapes: Map<string, { rec: any, names: Set<unknown> }> }} Power */
  /** @type {Map<string, Power>} each power the home holds */
  const have = new Map();
  /** Record `it` and what a split of it mints, each under its shape: the least worn of a shape and every name it bears.
   *  @param {Power} e @param {any} it */
  const shaped = (e, it) => {
    if (!e.shapes.has(shapeOf(it))) e.recs.push(it);
    for (const r of [it, splitOf(it)]) {
      const s = e.shapes.get(shapeOf(r)) ?? { rec: r, names: new Set() };
      if ((wearIn(r) ?? -Infinity) > (wearIn(s.rec) ?? -Infinity)) s.rec = r;
      s.names.add(r.name);
      // a record minted with no name is named by its page's field setter: that name is the record's own too
      if (r.name === undefined) s.names.add(templateNameOf(r));
      e.shapes.set(shapeOf(r), s);
    }
  };
  /** @type {Map<string, number>} */
  const heldKey = new Map();
  for (const list of possessedItemLists(held, { crossed: true }))
    for (const it of list) {
      if (!record(it) || isPurse(it) || !stacks(it)) continue;
      const p = stackPowerOf(it);
      const e = have.get(p) ?? { k: stackKeyOf(it), n: 0, recs: [], shapes: new Map() };
      e.n += countOf(it);
      shaped(e, it);
      have.set(p, e);
      heldKey.set(e.k, (heldKey.get(e.k) ?? 0) + countOf(it));
    }
  /** @type {{ it: any, list: any[], k: string, p: string }[]} */
  const rows = [];
  /** @type {Map<string, number>} */
  const pageKey = new Map();
  for (const list of possessedItemLists(paged, { crossed: true }))
    for (const it of list) {
      if (!record(it) || isPurse(it) || !stacks(it) || out.has(it)) continue;
      const k = stackKeyOf(it);
      rows.push({ it, list, k, p: stackPowerOf(it) });
      pageKey.set(k, (pageKey.get(k) ?? 0) + countOf(it));
    }
  // what the server gave as records, within the room it gave, counts as their powers
  /** @type {Map<string, number>} */
  const given = new Map();
  for (const [k, recs] of served) {
    let most = room[k] ?? 0;
    for (const r of recs) {
      const m = Math.min(most, r.n);
      if (!record(r.it) || !stacks(r.it) || stackKeyOf(r.it) !== k || !(m > 0)) continue;
      most -= m;
      given.set(k, (given.get(k) ?? 0) + m);
      const p = stackPowerOf(r.it);
      const e = have.get(p) ?? { k, n: 0, recs: [], shapes: new Map() };
      e.n += m;
      shaped(e, r.it);
      have.set(p, e);
    }
  }
  const left = new Map([...have].map(([p, e]) => [p, e.n]));
  // where it only watches, the room it gave a kind and a rise its count rule spoke of are no power's; where it holds
  // the rules, room no record stands for is no power at all: what the server made is a record it holds
  const blind = new Map(
    [...pageKey].map(([k, n]) => [
      k,
      on ? 0 : Math.max(0, Math.max(room[k] ?? 0, n - (heldKey.get(k) ?? 0)) - (given.get(k) ?? 0)),
    ]),
  );
  /** @type {{ it: any, list: any[], k: string, x: number }[]} */
  const over = [];
  for (const r of rows) {
    const n = countOf(r.it);
    const mine = Math.min(n, left.get(r.p) ?? 0);
    left.set(r.p, (left.get(r.p) ?? 0) - mine);
    const free = Math.min(n - mine, blind.get(r.k) ?? 0);
    blind.set(r.k, (blind.get(r.k) ?? 0) - free);
    const e = have.get(r.p);
    const s = e?.shapes.get(shapeOf(r.it));
    if (e && !s) {
      say('stack-power', r.it, e.recs[0]);
      if (on) heldLaid(r.it, e.recs[0], n);
      else unprovedCount(b, r.k, n);
    } else if (s) {
      // its power the home's: the fields no key covers are the record's too; a wear risen or a name given is said
      if ((wearIn(r.it) ?? -Infinity) > (wearIn(s.rec) ?? Infinity) || !s.names.has(r.it.name))
        say('stack-row', r.it, s.rec);
      const was = rowText(r.it);
      if (on) heldLaid(r.it, s.rec, n, s.names);
      if (rowText(r.it) !== was) relaid++;
    }
    if (n - mine - free > 0) over.push({ it: r.it, list: r.list, k: r.k, x: n - mine - free });
  }
  for (const { it, list, k, x } of over) {
    say('stack-power', it);
    if (!on) {
      unprovedCount(b, k, x);
      continue;
    }
    // the units past their power's count stand as a power of their kind the home holds and this save leaves unused
    /** @type {any[]} */
    const laid = [];
    let owed = x;
    for (const [p, e] of have) {
      const spare = left.get(p) ?? 0;
      if (owed <= 0 || e.k !== k || spare <= 0) continue;
      const m = Math.min(owed, spare);
      left.set(p, spare - m);
      owed -= m;
      const row = { ...it };
      heldLaid(row, e.recs[0], m);
      delete row.equipSlot;
      laid.push(row);
    }
    const keep = countOf(it) - x;
    const first = keep > 0 ? null : laid.shift();
    if (keep > 0) it.stackCount = keep;
    else if (first) heldLaid(it, first, countOf(first));
    else {
      const i = list.indexOf(it);
      if (i >= 0) list.splice(i, 1);
      out.add(it);
    }
    if (laid.length && !Array.isArray(paged.items)) paged.items = [];
    if (laid.length) paged.items.push(...laid);
  }
  return relaid;
}

/**
 * A piece set out in a room is no list's entry (possessedItems.js hands it wrapped), so taking it out of its list
 * leaves it in the save: here the records in `out` leave the rooms, and those in `swap` are replaced.
 * @param {any} save @param {ReadonlySet<any>} out @param {ReadonlyMap<any, any>} [swap]
 */
function decorKept(save, out, swap = new Map()) {
  if (!out.size && !swap.size) return;
  // and a piece left standing in the world: a camp's gear, a light set down
  for (const [rec, k] of standingHolders(save)) {
    if (out.has(rec[k])) delete rec[k];
    else if (swap.has(rec[k])) rec[k] = swap.get(rec[k]);
  }
  for (const sc of Array.isArray(save?.sceneCache?.scenes) ? save.sceneCache.scenes : []) {
    if (!record(sc?.decorOwn)) continue;
    for (const [k, piece] of Object.entries(sc.decorOwn)) {
      if (out.has(piece)) delete sc.decorOwn[k];
      else if (swap.has(piece)) sc.decorOwn[k] = swap.get(piece);
    }
  }
}

/**
 * What a character put down for others taken out of `save`, in place: the pieces offered or given, and the count
 * of each stacking kind offered since the last save, from the last record back. So the record a trade, a market or
 * a vault reads never holds a thing another character may take. The book then counts no offered stack as in the
 * save; a piece given stays given until the page's next save. Answers the book after, how many records changed, and
 * the records taken out (`taken`).
 * @param {any} save @param {PieceBook | null} book
 */
export function handedOut(save, book) {
  const b = pieceBookOf(book) ?? {};
  const gone = new Set([...(b.gv ?? []), ...(b.of ?? []).map(([u]) => u)]);
  const over = { ...(b.on ?? {}) };
  /** @type {Set<any>} */
  const out = new Set();
  /** @type {{ it: any, n: number }[]} each record taken out, and how many of it: the giver's home gives these up */
  const taken = [];
  let n = 0;
  const lists = possessedItemLists(save, { crossed: true });
  // a count put down with its record leaves the records of its power first (offerVerdict), the rest by its kind
  const told = { .../** @type {any} */ (b).ot };
  for (let l = lists.length - 1; l >= 0; l--)
    for (let i = lists[l].length - 1; i >= 0; i--) {
      const it = lists[l][i];
      if (!record(it) || isPurse(it) || !stacks(it)) continue;
      const take = Math.min(countOf(it), told[stackPowerOf(it)] ?? 0, over[stackKeyOf(it)] ?? 0);
      if (take <= 0) continue;
      told[stackPowerOf(it)] -= take;
      over[stackKeyOf(it)] -= take;
      taken.push({ it: { ...it, stackCount: take }, n: take });
      if (take >= countOf(it)) out.add(lists[l].splice(i, 1)[0]);
      else it.stackCount = countOf(it) - take;
      n++;
    }
  for (let l = lists.length - 1; l >= 0; l--)
    for (let i = lists[l].length - 1; i >= 0; i--) {
      const it = lists[l][i];
      if (!record(it) || isPurse(it)) continue;
      if (stacks(it)) {
        const k = stackKeyOf(it);
        const take = Math.min(countOf(it), over[k] ?? 0);
        if (take <= 0) continue;
        over[k] -= take;
        taken.push({ it: { ...it, stackCount: take }, n: take });
        if (take >= countOf(it)) out.add(lists[l].splice(i, 1)[0]);
        else it.stackCount = countOf(it) - take;
        n++;
      } else if (gone.has(uidOf(it))) {
        taken.push({ it, n: 1 });
        out.add(lists[l].splice(i, 1)[0]);
        n++;
      }
    }
  decorKept(save, out);
  delete b.on;
  delete (/** @type {any} */ (b).ot);
  return { book: pieceBookOf(b), n, taken };
}

/**
 * Every single piece of `save` that carries no id, or an id another piece of it carries, given one, in place: what a
 * character held before the home kept pieces is taken as it stands, once. Answers how many were stamped.
 * @param {any} save @param {() => string} mint
 */
export function stampedPieces(save, mint) {
  const seen = new Set();
  let n = 0;
  for (const list of possessedItemLists(save, { crossed: true }))
    for (const it of list) {
      if (!record(it) || isPurse(it) || stacks(it) || !Object.isExtensible(it)) continue;
      const uid = uidOf(it);
      if (!uid || seen.has(uid)) {
        it.uid = mint();
        n++;
      }
      seen.add(it.uid);
    }
  return n;
}

/**
 * The pieces a home told a page to give up, taken out of `target` (a save or a live character) in place: `x` the ids
 * dropped, `b` the pieces put back as the home holds them. `off` hears each dropped piece before it leaves its list, so
 * a live character takes a worn one off (packWatch.js packChanged). Answers how many it found.
 * @param {any} target @param {{ x?: unknown, b?: unknown }} ch @param {((it: any) => void) | null} [off]
 */
export function placePieces(target, ch, off = null) {
  const x = new Set(Array.isArray(ch?.x) ? ch.x.filter((u) => typeof u === 'string' && PIECE_UID_RE.test(u)) : []);
  const b = new Map((Array.isArray(ch?.b) ? ch.b : []).filter((it) => uidOf(it)).map((it) => [it.uid, it]));
  if (!x.size && !b.size) return 0;
  let n = 0;
  const own = [
    target?.items,
    target?.wagonItems,
    target?.bagItems,
    target?.furnishings,
    target?.otherItems,
    target?.dragonKeep?.bags,
  ];
  for (const list of own.filter(Array.isArray))
    for (let i = 0; i < list.length; i++) {
      const uid = uidOf(list[i]);
      if (!uid) continue;
      if (x.has(uid)) {
        off?.(list[i]);
        list.splice(i--, 1);
        n++;
      } else if (b.has(uid)) {
        // the piece as the home holds it: what the page added goes, and its own free fields stay
        const put = b.get(uid);
        for (const k of Object.keys(list[i])) if (!(k in put) && !FREE_FIELDS.has(k)) delete list[i][k];
        Object.assign(list[i], put);
        n++;
      }
    }
  return n;
}
