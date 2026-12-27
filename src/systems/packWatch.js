// @ts-check
// The page's watch on what a character carries (net/realm/pieceBook.js). About once a second it reads the pack, the
// wagon, the bag and the other lists the character holds in hand. A single piece the home has not accepted, a stack
// that grew and a held piece whose power changed are asked of the home at once. The home's answer gives a piece its
// id, or takes it back out of the pack; a stack is held to the home's count; a change it refuses is put back. Losing,
// using and moving a piece need no word. A held piece's wear is told as it changes, so the home's copy wears as the
// piece does: a torch burning, a camp slept in, a blade used. With no home, or its door off, nothing is asked.
import {
  ARRIVALS_MAX,
  WEARS_MAX,
  PIECE_UID_RE,
  printOf,
  stacks,
  isJoinableStack,
  stackKeyOf,
  countOf,
  isPurse,
  placePieces,
} from '../net/realm/pieceBook.js';
import { pileFromOf, pileStacks } from './pileFrom.js';
import { goldRead, goldPlaced } from './gainGate.js';
import { isGoldPieces } from './inventory.js';
import { stockOriginOf } from './stockLists.js';
import { yardCounterNow } from './stockOrigin.js';
import { setShotLoosed } from './shotTally.js';
import { standingPieces } from './standingPieces.js';
import { tellRefused, tellUnsold } from './packRefusals.js';
import { proofOf, proofDone, proofTold } from './proofTold.js';
import { BROKER_PROOF_KIND, PANOPLY_PROOF_KIND, setBrokerTeller } from './sigil/sigilBroker.js';
import { SIGIL_PROOF_KIND, setSigilDrankTeller } from './sigil/sigil.js';
import { madeSeen, MADE_KIND } from './madeWords.js';
import { setMendTeller } from './mendTold.js';
import { MEND_ON_MAX } from '../net/realm/mendLaw.js';
import { unequipItem } from './equip.js';

/** How often the lists are read, and how many reads apart the held pieces' power is read. */
export const PACK_WATCH_MS = 1_000;
export const PACK_POWER_EVERY = 5;
/** A piece another character put down and has not let go yet is asked again this many reads later, and given up
 *  after this many asks: about six minutes, past the giver's next save. */
export const PACK_WAIT_READS = 5;
export const PACK_WAIT_TRIES = 72;

/**
 * @type {{ session: any, entity: any, known: Set<string>, prints: Map<string, string>, counts: Map<string, number>, wears: Map<string, number>,
 *   asked: WeakSet<object>, waits: WeakMap<object, { tries: number, next: number }>, released: Set<string>,
 *   paying: WeakSet<object>, stackPaying: Map<string, number>,
 *   stackWaits: Map<string, { tries: number, next: number }>, busy: boolean, off: boolean, reads: number,
 *   later: (fn: () => void, ms: number) => unknown, rand: () => number, onTaken: ((n: number) => void) | null } | null}
 */
let watch = null;
/** A wait that never keeps a process open by itself. @param {() => void} fn @param {number} ms */
const waitFor = (fn, ms) => {
  const t = /** @type {any} */ (setTimeout(fn, ms));
  t?.unref?.();
  return t;
};

/** A piece's wear as the home is told it, or null for a piece that carries none. */
const wearOf = (/** @type {any} */ it) =>
  typeof it?.currentCondition === 'number' && Number.isFinite(it.currentCondition) && it.currentCondition >= 0 ? it.currentCondition : null;

/** What the player put down for others since the last read (packPut): told to the home with the next frame.
 *  A piece sold to a counter says so (`sold`), with its kind for a stack (`it`).
 *  @type {{ uid?: string, key?: string, n?: number, g?: number, sold?: 1, it?: any }[]} */
let offers = [];
/** The piece each sold offer stands for, kept on the page: the home may answer that no counter took it (`un`).
 *  @type {WeakMap<object, any>} */
let soldOf = new WeakMap();

/**
 * `n` of `item` just put down for others, in a container another player may take from: told to the home at once, so
 * the one who takes it has it at once and this character has it no more. Coin put down is no payment (goldRead).
 * @param {any} item @param {number} [n]
 */
export function packPut(item, n) {
  if (!watch || watch.off || !item || typeof item !== 'object') return;
  const count = Number.isSafeInteger(n) && /** @type {number} */ (n) > 0 ? /** @type {number} */ (n) : countOf(item);
  if (isGoldPieces(item)) {
    offers.push({ g: count });
    goldPlaced(-count);
  } else if (isPurse(item)) return;
  // a stack goes with its record, so the home gives up a count of its power (pieceBook.js offerVerdict)
  else if (stacks(item)) offers.push({ key: stackKeyOf(item), n: count, it: { ...item, stackCount: 1 } });
  else if (typeof item.uid === 'string' && PIECE_UID_RE.test(item.uid)) {
    // the piece goes with its word, so the home offers it as it was put down: a poison spent since the last save
    offers.push({ uid: item.uid, it: item });
    watch.released.add(item.uid);
  }
  void packRead();
}

/**
 * A real round left the pack with a shot: `round` its stack. It is out in the world, as a thing put down is, so the
 * home is told with the next read, and the shaft picked back up from a wall or a body is the character's own again.
 * Shots of one kind told together are one word. A list the watch does not read tells nothing.
 * @param {any[]} list @param {any} round
 */
export function packLoosed(list, round) {
  if (!watch || watch.off || !round || typeof round !== 'object' || !stacks(round) || !listsOf(watch.entity).includes(list)) return;
  const key = stackKeyOf(round);
  const last = offers.at(-1);
  if (last && last.key === key && last.sold === undefined && Number.isSafeInteger(last.n)) last.n = /** @type {number} */ (last.n) + 1;
  else offers.push({ key, n: 1 });
  // the count the watch reads against falls with the shot, so a shaft picked back up before the next read is seen
  // as an arrival and told beside the shots: else the home counts the shots alone and cuts the quiver at the save
  const had = watch.counts.get(key);
  if (had !== undefined) watch.counts.set(key, Math.max(0, had - 1));
}
setShotLoosed(packLoosed);

/**
 * One of `item` used up where the server counts the skill its use trains (a realism kit's bandage): told to the home
 * at once, which lets it go for nowhere and gives the use (server/src/homeSkills.js bandageUsed). `single`: the piece
 * was the last of its kind, which the home holds by its id; else one of a stack it holds by kind.
 * @param {any} item @param {boolean} single
 */
export function packUsed(item, single) {
  if (!watch || watch.off || !item || typeof item !== 'object') return;
  if (single && typeof item.uid === 'string' && PIECE_UID_RE.test(item.uid)) {
    offers.push(/** @type {any} */ ({ uid: item.uid, it: item, used: 1 }));
    watch.released.add(item.uid);
  } else if (!single || stacks(item)) offers.push(/** @type {any} */ ({ key: stackKeyOf(item), n: 1, used: 1 }));
  else return;
  void packRead();
}

/**
 * One of `item` used up mending the pieces `on` (mendTold.js): told to the home at once, which lets it go for nowhere
 * and lets each piece it mended rise (net/realm/mendLaw.js). A stacking kind is told by its key, with its piece for
 * the home to know the cause by; any other piece by its id.
 * @param {any} item @param {any[]} on
 */
export function packMended(item, on) {
  if (!watch || watch.off || !item || typeof item !== 'object') return;
  const ids = [...new Set((Array.isArray(on) ? on : []).map(uidOf).filter((u) => u !== null))].slice(0, MEND_ON_MAX);
  if (!ids.length) return;
  if (stacks(item)) offers.push(/** @type {any} */ ({ key: stackKeyOf(item), n: 1, used: 1, on: ids, it: { ...item, stackCount: 1 } }));
  else if (uidOf(item)) {
    offers.push(/** @type {any} */ ({ uid: item.uid, it: item, used: 1, on: ids }));
    watch.released.add(item.uid);
  } else return;
  void packRead();
}
setMendTeller(packMended);

/**
 * A Broker's sale made (sigilBroker.js makeBrokerSale): the ware is asked for under its day's proof, and the embers it
 * cost go in the same read as her payment (`br`), so the home lets them go for nowhere and proves the ware
 * (server/src/homeBroker.js). Answers the read, or null with no home.
 * @param {{ item: any, day: number, slot: number, take: { item: any, count: number }[] }} sale
 */
export function packBrokerSold({ item, day, slot, take }) {
  if (!watch || watch.off || !item || typeof item !== 'object') return null;
  proofTold(item, BROKER_PROOF_KIND, { d: day, s: slot });
  /** @type {Map<string, { n: number, it: any }>} the embers paid, by their kind */
  const paid = new Map();
  for (const { item: stone, count } of take) {
    const k = stackKeyOf(stone);
    paid.set(k, { n: (paid.get(k)?.n ?? 0) + count, it: paid.get(k)?.it ?? { ...stone, stackCount: 1 } });
  }
  for (const [key, { n, it }] of paid) offers.push(/** @type {any} */ ({ key, n, used: 1, br: 1, it }));
  return packRead();
}

/**
 * Her weekly Panoply piece handed over (sigilBroker.js panoplySale): asked for under its id, which the home claims of
 * the account service (server/src/homeBroker.js). Answers the read, or null with no home.
 * @param {{ item: any, piece: string }} got
 */
export function packPanoplyGot({ item, piece }) {
  if (!watch || watch.off || !item || typeof item !== 'object') return null;
  proofTold(item, PANOPLY_PROOF_KIND, { p: piece });
  return packRead();
}

/**
 * A ware dismantled (sigilBroker.js dismantleWare): it goes for nowhere (`dm`), in the read that asks for its embers,
 * so the home gives them room by its own copy of the ware. Answers the read, or null with no home.
 * @param {{ item: any }} d
 */
export function packDismantled({ item }) {
  const uid = uidOf(item);
  if (!watch || watch.off || !uid) return null;
  offers.push(/** @type {any} */ ({ uid, it: item, used: 1, dm: 1 }));
  watch.released.add(uid);
  return packRead();
}
setBrokerTeller({ sold: packBrokerSold, panoply: packPanoplyGot, dismantled: packDismantled });

/**
 * A held piece whose sigil drank (sigil.js drinkSigil): its rise goes to the home with the next read, under the kind
 * the home proves it by (server/src/homeSigil.js). A proof of another kind it waits for is left as it is.
 * @param {any} item
 */
export function packDrank(item) {
  if (!watch || watch.off || !uidOf(item)) return;
  const had = proofOf(item);
  if (!had || had.k === SIGIL_PROOF_KIND) proofTold(item, SIGIL_PROOF_KIND, 'xp');
}
setSigilDrankTeller(packDrank);

/**
 * `n` of `item` just sold to a counter: told to the home at once, which lets the piece go and gives the sale's
 * gold its room (claimBook.js saleRoomed). A sold piece goes nowhere, so no shelf is named.
 * @param {any} item @param {number} [n]
 */
export function packSold(item, n) {
  if (!watch || watch.off || !item || typeof item !== 'object' || isPurse(item)) return;
  const count = Number.isSafeInteger(n) && /** @type {number} */ (n) > 0 ? /** @type {number} */ (n) : countOf(item);
  if (stacks(item)) offers.push({ key: stackKeyOf(item), n: count, sold: 1, it: { ...item, stackCount: 1 } });
  else if (typeof item.uid === 'string' && PIECE_UID_RE.test(item.uid)) {
    offers.push({ uid: item.uid, sold: 1 });
    watch.released.add(item.uid);
  } else return;
  soldOf.set(/** @type {object} */ (offers.at(-1)), item);
  void packRead();
}

/**
 * The sold offers of one frame that the home answered no counter took (`un`, by id or by kind and count): each piece
 * is the character's still, so it goes back in the pack as it was, and the player is told. Answers how many.
 * @param {NonNullable<typeof watch>} w @param {any[]} of @param {unknown} un
 */
function unsoldBack(w, of, un) {
  const left = Array.isArray(un) ? un.filter((u) => u && typeof u === 'object') : [];
  /** @type {{ it: any, n: number }[]} */
  const back = [];
  for (const o of of) {
    if (o.sold !== 1 || !left.length) continue;
    const at = left.findIndex((u) => (o.uid !== undefined ? u.uid === o.uid : u.key === o.key && u.n === o.n));
    if (at < 0) continue;
    left.splice(at, 1);
    const items = Array.isArray(w.entity.items) ? w.entity.items : (w.entity.items = []);
    if (o.uid !== undefined) {
      const it = soldOf.get(o);
      if (!it || listsOf(w.entity).some((list) => list.includes(it))) continue;
      items.push(it);
      w.released.delete(o.uid);
      w.known.add(o.uid);
      w.prints.set(o.uid, printOf(it));
      back.push({ it, n: 1 });
      continue;
    }
    const n = /** @type {number} */ (o.n);
    const stack = items.find((/** @type {any} */ it) => it && typeof it === 'object' && !isPurse(it) && isJoinableStack(it) && stackKeyOf(it) === o.key);
    if (stack) stack.stackCount = countOf(stack) + n;
    else items.push({ ...o.it, stackCount: n });
    w.counts.set(/** @type {string} */ (o.key), (w.counts.get(/** @type {string} */ (o.key)) ?? 0) + n);
    back.push({ it: o.it, n });
  }
  tellUnsold(back);
  return back.length;
}

/** What a counter was paid for one of `it`, as the counter marked it (tradeModes.js markCounterBought), or 0. @param {any} it */
const paidFor = (it) =>
  it?.counterBought === true && Number.isSafeInteger(it.counterPaid) && it.counterPaid > 0 ? it.counterPaid : 0;

/**
 * An arrival's answer settled against what the page paid a counter for it (`pay`). Refused, the gold comes back to
 * the purse: the home never took it. Accepted at a cost past it, the purse falls by the rest: the home took that.
 * @param {NonNullable<typeof watch>} w @param {number} pay @param {any} a
 */
function settled(w, pay, a) {
  const d = a?.no ? pay : Number.isSafeInteger(a?.cost) && a.cost > pay ? pay - a.cost : 0;
  if (!d) return;
  w.entity.goldPieces = Math.max(0, (w.entity.goldPieces ?? 0) + d);
  goldPlaced(d);
}

/**
 * `records` of a purchase the home charged past what the counter's mark says was paid (`paid`, what the home took for
 * one piece): each reads it as paid, so a resale and the next arrival of its stack do.
 * @param {any[]} records @param {unknown} paid
 */
function chargeMarked(records, paid) {
  if (!Number.isSafeInteger(paid)) return;
  for (const it of records)
    if (it?.counterBought === true && Number.isSafeInteger(it.counterPaid) && it.counterPaid < /** @type {number} */ (paid)) it.counterPaid = paid;
}

const idOf = (/** @type {() => number} */ rand) =>
  Array.from({ length: 16 }, () => Math.floor(rand() * 16).toString(16)).join('');
const uidOf = (/** @type {any} */ it) => (typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid) ? it.uid : null);
/** The lists a character holds in hand, as they stand now. @param {any} e */
const listsOf = (e) =>
  [e?.items, e?.wagonItems, e?.bagItems, e?.furnishings, e?.otherItems, e?.dragonKeep?.bags].filter(Array.isArray);

/** What the lists hold now: taken as what the home holds. @param {NonNullable<typeof watch>} w */
function rebase(w) {
  w.known = new Set();
  w.prints = new Map();
  w.counts = new Map();
  w.wears = new Map();
  for (const list of listsOf(w.entity))
    for (const it of list) {
      if (!it || typeof it !== 'object' || isPurse(it)) continue;
      if (stacks(it)) {
        const k = stackKeyOf(it);
        w.counts.set(k, (w.counts.get(k) ?? 0) + countOf(it));
        continue;
      }
      const uid = uidOf(it);
      if (!uid) continue;
      w.known.add(uid);
      w.prints.set(uid, printOf(it));
      const c = wearOf(it);
      if (c != null) w.wears.set(uid, c);
    }
  // a standing piece is the home's as it stands too, and is told only as it wears from here
  for (const it of standingPieces()) {
    const uid = uidOf(it);
    const c = wearOf(it);
    if (uid && c != null) w.wears.set(uid, c);
  }
}

/**
 * The home's session the watch asks through, for `entity`'s lists, or null for none. The lists as they stand are
 * taken as what the home holds: the save a page plays is the home's own. `onTaken` hears how many pieces an answer
 * took out or put back, for a host to draw the pack again.
 * @param {any} session @param {any} [entity]
 * @param {{ later?: (fn: () => void, ms: number) => unknown, rand?: () => number, onTaken?: ((n: number) => void) | null }} [o]
 */
export function setPackHome(session, entity = null, { later = waitFor, rand = Math.random, onTaken = null } = {}) {
  watch =
    session && entity
      ? {
          session,
          entity,
          known: new Set(),
          prints: new Map(),
          counts: new Map(),
          wears: new Map(),
          asked: new WeakSet(),
          released: new Set(),
          paying: new WeakSet(),
          stackPaying: new Map(),
          waits: new WeakMap(),
          stackWaits: new Map(),
          busy: false,
          off: false,
          reads: 0,
          later,
          rand,
          onTaken,
        }
      : null;
  offers = [];
  soldOf = new WeakMap();
  if (!watch) return;
  rebase(watch);
  const w = watch;
  const again = () => {
    if (watch !== w || w.off) return;
    void packRead().finally(() => w.later(again, PACK_WATCH_MS));
  };
  w.later(again, PACK_WATCH_MS);
}

/** `session` has left: its watch reads no more. @param {any} session */
export function packLeft(session) {
  if (watch?.session === session) setPackHome(null);
}

/** A change the home told took pieces out or put them back (pieceBook.js placePieces): the watch reads the lists anew. */
export function packTold() {
  if (watch) rebase(watch);
}

/**
 * A piece leaving the lists on the home's word comes off the doll first, as DFU's RemoveItem unequips it. A save
 * writes the lists alone, so a worn piece left on the doll is drawn and counted until the next load, then gone.
 * @param {any} entity @param {any} it
 */
function offDoll(entity, it) {
  if (it && typeof it === 'object' && it.equipSlot != null) unequipItem(entity, it);
}

/**
 * A change the home told (`x` the ids it dropped, `b` the pieces it put back), placed on the live character. A piece
 * dropped comes off the doll. The ones a save's settle dropped (`xs`) are named in one line, so none goes with no word.
 * Answers how many pieces it found. @param {any} entity @param {any} ch
 */
export function packChanged(entity, ch) {
  /** @type {{ it: any, n: number, no: string }[]} */
  const gone = [];
  const n = placePieces(entity, ch, (it) => {
    offDoll(entity, it);
    gone.push({ it, n: countOf(it), no: 'save' });
  });
  if (ch?.xs === 1) tellRefused(gone);
  if (n) packTold();
  return n;
}

/** The records of the stack kind `key` across the lists. @param {any} e @param {string} key */
const stackRecords = (e, key) => listsOf(e).flat().filter((it) => it && typeof it === 'object' && !isPurse(it) && stacks(it) && stackKeyOf(it) === key);

/** A stack kind held to `most` across the lists, from the last record back. @param {any} e @param {string} key @param {number} most */
function heldTo(e, key, most) {
  const lists = listsOf(e);
  const mine = (/** @type {any} */ it) =>
    it && typeof it === 'object' && !isPurse(it) && stacks(it) && stackKeyOf(it) === key;
  let over = -most;
  for (const list of lists) for (const it of list) if (mine(it)) over += countOf(it);
  let n = 0;
  for (let l = lists.length - 1; l >= 0 && over > 0; l--)
    for (let i = lists[l].length - 1; i >= 0 && over > 0; i--) {
      const it = lists[l][i];
      if (!mine(it)) continue;
      const have = countOf(it);
      const take = Math.min(have, over);
      over -= take;
      n++;
      if (take >= have) lists[l].splice(i, 1);
      else it.stackCount = have - take;
    }
  return n;
}

/** Who put down the stack kind `key` this player took last, or null (pileFrom.js). @param {string} key */
function stackGiver(key) {
  const all = pileStacks();
  for (let i = all.length - 1; i >= 0; i--)
    if (stacks(all[i].item) && stackKeyOf(all[i].item) === key) return all[i].from;
  return null;
}

/**
 * One read of the purse and the lists, and what it found asked of the home. Answers how many pieces were asked.
 */
export async function packRead() {
  const w = watch;
  if (!w || w.busy || w.off) return 0;
  w.reads += 1;
  const power = w.reads % PACK_POWER_EVERY === 0;
  /** @type {{ i: string, k: string, it: any, n?: number, from?: string, pf?: unknown }[]} */
  const as = [];
  /** @type {{ i: string, it: any, k?: string, pf?: unknown }[]} */
  const us = [];
  /** @type {Map<string, { obj?: any, key?: string, n?: number, pay?: number, print?: string }>} */
  const asks = new Map();
  /** @type {Map<string, { n: number, it: any }>} */
  const now = new Map();
  /** @type {Set<string>} the ids the lists hold this read */
  const here = new Set();
  for (const list of listsOf(w.entity))
    for (const it of list) {
      if (!it || typeof it !== 'object' || isPurse(it)) continue;
      if (stacks(it)) {
        const k = stackKeyOf(it);
        const have = now.get(k);
        now.set(k, { n: (have?.n ?? 0) + countOf(it), it: have?.it ?? it });
        continue;
      }
      const uid = uidOf(it);
      if (uid) here.add(uid);
      if (!uid || !w.known.has(uid)) {
        // what a counter was paid for it is the home's to take, so it is no payment of the page's (goldRead below)
        const pay = paidFor(it);
        if (pay > 0 && !w.paying.has(it)) {
          w.paying.add(it);
          goldPlaced(-pay);
        }
        if (w.asked.has(it) || as.length >= ARRIVALS_MAX || (w.waits.get(it)?.next ?? 0) > w.reads) continue;
        const i = idOf(w.rand);
        const from = pileFromOf(it);
        w.asked.add(it);
        asks.set(i, { obj: it, pay });
        // a piece off a shelf the server stocked names the shelf (stockLists.js); one the server proved, its proof
        const at = stockOriginOf(it);
        // a counter's piece off no list of the server's own is a yard's, named with its town (stockOrigin.js)
        const yard = !at && pay > 0 ? yardCounterNow() : null;
        madeSeen(it);
        const proof = proofOf(it);
        as.push({
          i,
          k: proof?.k ?? (from ? 'pile' : typeof it.questKey === 'string' ? 'quest' : 'find'),
          ...(proof ? { pf: proof.pf } : {}),
          it,
          ...(from ? { from } : {}),
          ...(at ? { at } : {}),
          ...(yard ?? {}),
          ...(pay > 0 ? { pay } : {}),
        });
      } else if ((power || proofOf(it) !== null) && us.length < ARRIVALS_MAX && w.prints.get(uid) !== printOf(it)) {
        // a change the server proved goes at once, in the frame that tells the wear it left
        const i = idOf(w.rand);
        asks.set(i, { obj: it, print: printOf(it) });
        const proof = proofOf(it);
        us.push({ i, it, ...(proof ? { k: proof.k, pf: proof.pf } : {}) });
      }
    }
  for (const [k, { n, it }] of now) {
    const had = w.counts.get(k) ?? 0;
    if (n <= had) w.counts.set(k, n);
    else if (as.length < ARRIVALS_MAX && (w.stackWaits.get(k)?.next ?? 0) <= w.reads) {
      const i = idOf(w.rand);
      const from = stackGiver(k);
      // what a counter was paid for the pieces that came, taken once for each count the stack reached
      const pay = paidFor(it) * (n - had);
      if (pay > 0 && w.stackPaying.get(k) !== n) {
        w.stackPaying.set(k, n);
        goldPlaced(-pay);
      }
      asks.set(i, { key: k, n, pay });
      const proof = proofOf(it);
      // a made rise is the piece its word was told for: a Potent brew among plain potions of its kind (homeMade.js)
      const shown = proof?.k === MADE_KIND && proof.it ? proof.it : it;
      as.push({
        i,
        k: proof?.k ?? (from ? 'pile' : typeof it.questKey === 'string' ? 'quest' : 'find'),
        ...(proof ? { pf: proof.pf } : {}),
        it: { ...shown, stackCount: 1 },
        n,
        ...(from ? { from } : {}),
        ...(pay > 0 ? (yardCounterNow() ?? {}) : {}),
        ...(pay > 0 ? { pay } : {}),
      });
    }
  }
  for (const k of w.counts.keys()) if (!now.has(k)) w.counts.delete(k);
  // the wear of each piece the home holds, where it moved since it was last told: in the lists or standing
  /** @type {[string, number][]} */
  const ws = [];
  /** @type {Map<string, any>} */
  const worn = new Map();
  // a piece standing in the world (a camp's gear, a light set down) is the character's still: its wear is told too
  const out = power ? new Set(standingPieces()) : new Set();
  if (power)
    for (const it of [...listsOf(w.entity).flat(), ...out]) {
      const uid = uidOf(it);
      const c = wearOf(it);
      if (!uid || c == null || worn.has(uid) || isPurse(it) || stacks(it)) continue;
      // a piece the home has not accepted yet is asked first; one seen first here stands as the home has it
      if (!w.wears.has(uid)) {
        if (w.known.has(uid) || out.has(it)) w.wears.set(uid, c);
        continue;
      }
      if (w.wears.get(uid) === c || ws.length >= WEARS_MAX) continue;
      worn.set(uid, it);
      ws.push([uid, c]);
    }
  // a piece put down or sold that has left the lists is held no more: if it comes back, it is asked for
  for (const uid of w.released) {
    if (here.has(uid)) continue;
    w.released.delete(uid);
    w.known.delete(uid);
    w.prints.delete(uid);
  }
  // the purse is read after the lists, so what the home takes for a bought piece is left out of what was paid
  goldRead();
  const of = offers.splice(0, ARRIVALS_MAX);
  if (!as.length && !us.length && !of.length && !ws.length) return 0;
  w.busy = true;
  /** @type {any} */
  let r;
  try {
    r = await w.session.pack({
      ...(as.length ? { as } : {}),
      ...(us.length ? { us } : {}),
      ...(of.length ? { of } : {}),
      ...(ws.length ? { ws } : {}),
    });
  } catch {
    r = { ok: false, why: 'offline' };
  }
  w.busy = false;
  if (watch !== w) return 0;
  if (!r?.ok) {
    // the frame did not go, or the home could not take it: the same pieces are asked again at the next read
    for (const a of asks.values()) if (a.obj) w.asked.delete(a.obj);
    offers.unshift(...of);
    if (r?.why === 'off') w.off = true;
    return 0;
  }
  let taken = 0;
  // the pieces the home took back out of the lists, told to the player in one line (packRefusals.js)
  /** @type {{ it: any, n: number, no: string }[]} */
  const refused = [];
  for (const a of Array.isArray(r.rs) ? r.rs : []) {
    const ask = asks.get(a?.i);
    if (!ask) continue;
    // the home answered the proof the ask carried: it is spent, or it proves nothing
    if (a.no !== 'wait') proofDone(ask.key ?? ask.obj);
    if (ask.key) {
      // a stack: the home's count is the most it may be; one its giver has not let go yet waits as it stands
      const waited = w.stackWaits.get(ask.key)?.tries ?? 0;
      if (a.no === 'wait' && waited < PACK_WAIT_TRIES) {
        w.stackWaits.set(ask.key, { tries: waited + 1, next: w.reads + PACK_WAIT_READS });
        continue;
      }
      w.stackWaits.delete(ask.key);
      w.stackPaying.delete(ask.key);
      settled(w, ask.pay ?? 0, a);
      if (!a.no) chargeMarked(stackRecords(w.entity, ask.key), a.paid);
      if (a.no && Number.isSafeInteger(a.most) && /** @type {number} */ (ask.n) > a.most)
        refused.push({ it: as.find((s) => s.i === a.i)?.it, n: /** @type {number} */ (ask.n) - a.most, no: a.no });
      if (a.no && Number.isSafeInteger(a.most)) taken += heldTo(w.entity, ask.key, a.most);
      w.counts.set(ask.key, a.no ? Math.max(0, a.most ?? 0) : /** @type {number} */ (ask.n));
      continue;
    }
    const obj = ask.obj;
    // the piece as the server made it: what is known of it and its wear at its arrival are the home's word
    const made = (/** @type {string} */ uid) => (a.it && uidOf(a.it) === uid ? placePieces(w.entity, { b: [a.it] }) : 0);
    if (typeof a.uid === 'string' && PIECE_UID_RE.test(a.uid)) {
      if (Object.isExtensible(obj) || obj.uid !== undefined) obj.uid = a.uid;
      w.known.add(a.uid);
      w.prints.set(a.uid, printOf(obj));
      taken += made(a.uid);
      settled(w, ask.pay ?? 0, a);
      chargeMarked([obj], a.paid);
    } else if (a.has) {
      const uid = uidOf(obj);
      if (uid) {
        w.known.add(uid);
        w.prints.set(uid, printOf(obj));
        taken += made(uid);
      }
    } else if (a.no === 'wait' && (w.waits.get(obj)?.tries ?? 0) < PACK_WAIT_TRIES) {
      // its giver's home has not let it go yet: it stands in the pack, and is asked again a few reads on
      w.waits.set(obj, { tries: (w.waits.get(obj)?.tries ?? 0) + 1, next: w.reads + PACK_WAIT_READS });
      w.asked.delete(obj);
    } else if (a.no) {
      // refused: the piece comes back out of the list it stands in
      let gone = 0;
      for (const list of listsOf(w.entity)) {
        const at = list.indexOf(obj);
        if (at >= 0) {
          offDoll(w.entity, obj);
          list.splice(at, 1);
          gone++;
        }
      }
      taken += gone;
      if (gone > 0) settled(w, ask.pay ?? 0, a);
      if (gone > 0) refused.push({ it: obj, n: 1, no: a.no });
    }
  }
  tellRefused(refused);
  taken += unsoldBack(w, of, r.un);
  // the wear told is the home's now; a rise it refused comes back as the wear it holds, and the piece is set to it
  for (const [uid, c] of ws) w.wears.set(uid, c);
  for (const back of Array.isArray(r.ws) ? r.ws : []) {
    const it = Array.isArray(back) ? worn.get(back[0]) : null;
    if (!it || typeof back[1] !== 'number' || !Number.isFinite(back[1]) || back[1] < 0) continue;
    it.currentCondition = back[1];
    w.wears.set(back[0], back[1]);
    taken++;
  }
  for (const u of Array.isArray(r.us) ? r.us : []) {
    const ask = asks.get(u?.i);
    const uid = uidOf(ask?.obj);
    if (!ask || !uid) continue;
    // the home holds the piece as it was asked: one changed since, a sigil drinking again, is asked again with its proof
    const asked = ask.print ?? printOf(ask.obj);
    if (!u.ok || asked === printOf(ask.obj)) proofDone(ask.obj);
    if (u.ok) w.prints.set(uid, asked);
    else if (u.it && uidOf(u.it) === uid) {
      taken += placePieces(w.entity, { b: [u.it] });
      w.prints.set(uid, printOf(ask.obj));
    }
  }
  if (taken) {
    try {
      w.onTaken?.(taken);
    } catch (e) {
      console.warn("[realm] the pack watch's host failed", e);
    }
  }
  return as.length + us.length;
}
