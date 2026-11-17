// @ts-check
// The page's side of the gain door (net/realm/claimBook.js). Gold a player earns is written to the purse at once, so
// it shows at once, and is claimed of the character's home. The home's answer carries the coin it paid as a numbered
// change, and the page then takes its own count off: the purse ends at what the home paid. A save leaves out the
// gold whose answer has not come (gainPending). Gold paid out is told to the home too, as it goes (goldRead). With
// no home, or its door off, the gold stands as it was written.
import { CLAIMS_MAX, CLAIM_KEY_MAX, CLAIM_KIND_RE, CLAIM_KINDS, CLAIM_COIN_MOST } from '../net/realm/claimBook.js';
import { countGold, placeChange } from '../net/realm/homeChange.js';
import { questWholeKey } from '../net/realm/questBook.js';
import { stockCoinOf } from './stockOrigin.js';
import { prizeCoinOf } from './prizeOrigin.js';
import { coinOriginOf } from './coinOrigin.js';

/** How long before claims that did not go are sent again, doubling to the most. */
export const GAIN_RETRY_MS = 2_000;
export const GAIN_RETRY_MAX_MS = 30_000;
/**
 * How long between asks for gold the home answers `wait`, and how many asks at most: a pile another character has not
 * let go yet, a sale whose pieces it has not heard, a stock that did not answer. A quest's gold is never one: the home
 * keeps it and pays it by a change (net/realm/questKept.js).
 */
export const PILE_WAIT_MS = 5_000;
export const PILE_WAIT_TRIES = 72;
/** A source the server already paid or moved: written to the purse, never claimed. */
export const TOLD = Object.freeze({ kind: 'told' });

/**
 * A quest's gold as its source: the kind `quest` with the key of the item that pays it (net/realm/questBook.js),
 * which its home pays out of the quest's take. `from` is that key, or the quest, whose gold as a whole is named.
 * Gold with no key is claimed bare, and the home pays it nothing. @param {number} _amount @param {any} [from]
 */
export const questGold = (_amount, from) => {
  const key = typeof from === 'string' ? from : questWholeKey(from);
  return key ? { kind: 'quest', key } : 'quest';
};
/** The source of coin taken off a pile: a quest's reward by its key, coin off one of the server's lists by that list
 *  (`from`, the piece the coin was split off), a sea fight's prize (prizeOrigin.js), a site's or a caravan counter's
 *  coin by its mark (coinOrigin.js), any other coin a take.
 *  @param {any} coin @param {any} [from] */
export const coinTaken = (coin, from = coin) =>
  typeof coin?.questKey === 'string' ? { kind: 'quest', key: coin.questKey } : (stockCoinOf(from) ?? stockCoinOf(coin) ?? prizeCoinOf(from) ?? prizeCoinOf(coin) ?? coinOriginOf(from) ?? coinOriginOf(coin) ?? 'take');

/** The home's refusals of a whole frame that no later try clears: the gold stands as the page wrote it. */
const FINAL = ['off', 'shape', 'hello'];

/**
 * @typedef {{ i: string, k: string, key?: string, c: number, pf?: unknown, tries?: number }} Claim
 * @type {{ session: any, entity: any, pending: Map<string, Claim>, queue: Claim[], busy: boolean, wait: number,
 *   spent: number, flow: { last: number | null, added: number, placed: number },
 *   later: (fn: () => void, ms: number) => unknown, rand: () => number } | null}
 */
let gate = null;
/** How many `toldWhile` runs are open. */
let told = 0;
/** The claims a frame has carried: their amounts are the home's to answer by id, so nothing more is added to them. */
const sent = new WeakSet();

/** A wait that never keeps a process open by itself. @param {() => void} fn @param {number} ms */
const waitFor = (fn, ms) => {
  const t = /** @type {any} */ (setTimeout(fn, ms));
  t?.unref?.();
  return t;
};

/**
 * `fn` run with every gain inside it taken as the server's own, so none is claimed: the page's half of a home's act,
 * and what an account-service act answers. Answers what `fn` answers.
 * @template T @param {() => T} fn @returns {T}
 */
export function toldWhile(fn) {
  told += 1;
  try {
    return fn();
  } finally {
    told -= 1;
  }
}

const idOf = (/** @type {() => number} */ rand) =>
  Array.from({ length: 16 }, () => Math.floor(rand() * 16).toString(16)).join('');

/**
 * The home's session claims go through, for `entity`'s purse, or null for none. Claims that wait for an answer are
 * let go with the session they were asked of: their gold stands, and the next checkpoint settles it.
 * @param {any} session @param {any} [entity]
 * @param {{ later?: (fn: () => void, ms: number) => unknown, rand?: () => number }} [o]
 */
export function setGainHome(session, entity = null, { later = waitFor, rand = Math.random } = {}) {
  gate =
    session && entity
      ? {
          session,
          entity,
          pending: new Map(),
          queue: [],
          busy: false,
          wait: GAIN_RETRY_MS,
          spent: 0,
          flow: { last: null, added: 0, placed: 0 },
          later,
          rand,
        }
      : null;
}

/** `session` has left: nothing more is asked through it. @param {any} session */
export function gainLeft(session) {
  if (gate?.session === session) setGainHome(null);
}

/** The gold in `entity`'s purse that waits for the home's answer: a save leaves it out. @param {any} entity */
export function gainPending(entity) {
  if (!gate || gate.entity !== entity) return 0;
  let n = 0;
  for (const c of gate.pending.values()) n += c.c;
  return n;
}

/**
 * Gold `amount` just written to `entity`'s purse, from `from`, a kind's name or `{ kind, key?, pf? }`: claimed of the
 * home, with the server's proof of it where the page holds one (`pf`, net/realm/proofBook.js). A source nobody named
 * is the small kind `misc`. Gold the server told (`told`), gold out, and gold of any other entity are left.
 * @param {any} entity @param {number} amount @param {string | { kind?: string, key?: unknown, pf?: unknown } | null} [from]
 */
export function gainTold(entity, amount, from = null) {
  const source = typeof from === 'string' ? { kind: from, key: null, pf: undefined } : from;
  const g = gate;
  if (!g || told > 0 || g.entity !== entity || !Number.isSafeInteger(amount) || amount <= 0) return;
  // what the page itself put in the purse since the last read, so gold paid out beside it is still seen (goldRead)
  g.flow.added += amount;
  if (source?.kind === TOLD.kind) return;
  const kind = typeof source?.kind === 'string' && CLAIM_KIND_RE.test(source.kind) ? source.kind : 'misc';
  const key = source?.key == null ? '' : String(source.key).slice(0, CLAIM_KEY_MAX);
  // a kind paid once a character (`lone`) is one claim however many of its sources pay in a tick: creation's gold,
  // its biography's and its kit's are one start
  const lone = Object.hasOwn(CLAIM_KINDS, kind) && CLAIM_KINDS[kind].lone === true;
  const same = lone ? g.queue.find((c) => c.k === kind && !sent.has(c)) : null;
  if (same && source?.pf === undefined && same.c + amount <= CLAIM_COIN_MOST) {
    same.c += amount;
    return;
  }
  /** @type {Claim} */
  const claim = { i: idOf(g.rand), k: kind, ...(key ? { key } : {}), c: amount, ...(source?.pf !== undefined ? { pf: source.pf } : {}) };
  g.pending.set(claim.i, claim);
  g.queue.push(claim);
  if (!g.busy) void flush(g);
}

/** Gold a change the home told put in the purse, or took out of it: it is no payment of the page's. @param {number} delta */
export function goldPlaced(delta) {
  if (gate && Number.isSafeInteger(delta)) gate.flow.placed += delta;
}

/**
 * The purse read against what it held at the last read: gold that went out with no word from the home is gold the
 * page paid out, and is told to the home at once, so the home's count is the purse. A host calls it about once a
 * second (packWatch.js). Answers the gold found paid out.
 */
export function goldRead() {
  const g = gate;
  if (!g) return 0;
  const now = countGold(g.entity);
  const total = now.c + now.p;
  const f = g.flow;
  const out = f.last == null ? 0 : f.last + f.added + f.placed - total;
  g.flow = { last: total, added: 0, placed: 0 };
  if (!(out > 0)) return 0;
  g.spent += out;
  if (!g.busy) void flush(g);
  return out;
}

/** The queue sent, a frame at a time, each answered before the next goes. @param {NonNullable<typeof gate>} g */
async function flush(g) {
  g.busy = true;
  // the claims of one tick go in one frame
  await null;
  while (gate === g && (g.queue.length || g.spent > 0)) {
    const cs = g.queue.slice(0, CLAIMS_MAX);
    for (const c of cs) sent.add(c);
    const sp = g.spent;
    g.spent = 0;
    /** @type {any} */
    let r;
    try {
      r = await g.session.gain(
        cs.map(({ tries: _tries, ...c }) => c),
        sp,
      );
    } catch {
      r = { ok: false, why: 'offline' };
    }
    if (gate !== g) return;
    if (!r?.ok && !FINAL.includes(r?.why)) {
      // the frame did not go, or its answer did not come: the same claims, by their ids, are asked again later
      g.spent += sp;
      g.later(() => {
        if (gate === g) void flush(g);
      }, g.wait);
      g.wait = Math.min(GAIN_RETRY_MAX_MS, g.wait * 2);
      return;
    }
    g.wait = GAIN_RETRY_MS;
    g.queue.splice(0, cs.length);
    if (!r.ok) {
      for (const c of cs) g.pending.delete(c.i);
      continue;
    }
    // the home's change has put its coin in the purse (realmHome.js takeChange): the page's own count comes off. A
    // soft kind's gold stands as written: the home told no change for it, and the next checkpoint settles it. Gold
    // its proof paid (`pv`) is always told
    let off = 0;
    /** @type {Claim[]} */
    const again = [];
    for (const a of Array.isArray(r.rs) ? r.rs : []) {
      const c = g.pending.get(a?.i);
      if (!c) continue;
      // gold another character put down and has not let go yet: asked again, the page's count standing meanwhile
      if (a.why === 'wait' && !(a.c > 0) && (c.tries ?? 0) < PILE_WAIT_TRIES) {
        again.push({ ...c, tries: (c.tries ?? 0) + 1 });
        continue;
      }
      g.pending.delete(c.i);
      if (a.pv === 1 || !(Object.hasOwn(CLAIM_KINDS, c.k) && CLAIM_KINDS[c.k].soft === true)) off += c.c;
    }
    for (const c of cs) if (!again.some((x) => x.i === c.i)) g.pending.delete(c.i);
    if (off) {
      // coin first, then paper: a purse too heavy to carry took the page's count as a letter (inventory.js goldEarned)
      const paper = placeChange(g.entity, { c: -off }).c;
      if (paper < 0) placeChange(g.entity, { p: paper });
      g.flow.added -= off;
    }
    if (again.length)
      g.later(() => {
        if (gate !== g) return;
        g.queue.push(...again);
        if (!g.busy) void flush(g);
      }, PILE_WAIT_MS);
  }
  g.busy = false;
}
