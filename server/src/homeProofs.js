// @ts-check
// The proved kinds (src/net/realm/proofBook.js): each kind of gain the server can prove names its prover here, in
// one line. A prover holds up to three functions, each given what the home holds (`at`) and one thing the page asked
// of that kind, with its proof `pf` or none, and each answering a proof's word (proofWordOf) or null:
//   gold(at, claim)          a gold claim: `{ id, c }`, the coin the proof pays, spent once by `id`
//   piece(at, arrival)       an arrival: `{ id }` the piece is the one the server made; `{ id, n }` for a stack
//   power(at, change, was)   a held piece's change of power (`was` the home's copy): `{ id }`
// Null leaves the rules from before proofs; `{ no }` refuses where the home holds the rules, counts where it watches.
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { proofBookOf, proofVerdict, proverBookOf } from '../../src/net/realm/proofBook.js';
import { claimKept, flagsWith } from '../../src/net/realm/claimBook.js';
import { stacks, stackKeyOf, countOf, pieceBookOf, printOf, unheardPieceOf } from '../../src/net/realm/pieceBook.js';
import { madeProver } from './homeMade.js';
import { giftProver } from './homeGifts.js';
import { estateProver } from './homeEstate.js';
import { escortProver, counterProver } from './homeWatched.js';
import { brokerProver, panoplyProver } from './homeBroker.js';
import { sigilProver } from './homeSigil.js';

/**
 * What a prover is given: `rooms` the newest last, `save` read once, `book` its own (a word's `b` replaces it).
 * @typedef {{ env: any, id: string, account: string | null, level: number, seconds: number, rooms: string[],
 *   mode: 'log' | 'on', save: () => any, book: any, lease?: unknown, epoch?: unknown }} ProofAt
 * @typedef {(at: ProofAt, ...asked: any[]) => unknown} ProverFn
 * @typedef {{ gold?: ProverFn, piece?: ProverFn, power?: ProverFn }} Prover
 */

/** @type {Readonly<Record<string, Prover>>} the proved kinds, one line each: the kind's name and its prover */
export const PROVERS = Object.freeze({
  made: madeProver,
  gift: giftProver,
  estate: estateProver,
  // the watched words (claimBook.js CLAIM_WATCHED): the page's alone, each logged by its own name
  escort: escortProver,
  counter: counterProver,
  broker: brokerProver,
  panoply: panoplyProver,
  sigil: sigilProver,
});

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/**
 * The prover's word on one thing, or null where it has none or failed: a prover that throws is no word, and the
 * thing is judged as before. @param {ProverFn | undefined} fn @param {ProofAt} at @param {any[]} asked
 */
async function wordOf(fn, at, asked) {
  if (typeof fn !== 'function') return null;
  try {
    return await fn(at, ...asked);
  } catch (e) {
    console.warn(`gains: ${at.id} prover failed: ${e instanceof Error ? e.message : String(e)}`);
    return null;
  }
}

/**
 * What a prover is given, for the home's held character `h`, its held clock run to now (`clock`).
 * @param {any} h @param {any} env @param {'log' | 'on'} mode @param {number} level @param {(text: string) => any} parse
 * @param {any} [now] @returns {(kind: string, pv: unknown) => ProofAt}
 */
export function proofAtOf(h, env, mode, level, parse, now = h.heldClock) {
  let save;
  let read = false;
  const clock = heldOf(now) ?? newHeld();
  return (kind, pv) => ({
    env,
    id: h.id,
    account: typeof h.player === 'string' ? h.player : null,
    // the checkout's own, for a prover that asks the account service under it
    lease: h.lease,
    epoch: h.epoch,
    level,
    seconds: clock.seconds,
    rooms: Array.isArray(h.owned?.rooms) ? [...h.owned.rooms] : [],
    mode,
    save: () => {
      if (!read) save = typeof h.save === 'string' ? parse(h.save) : null;
      read = true;
      return save;
    },
    book: proverBookOf(/** @type {any} */ (pv), kind),
  });
}

/**
 * A gain frame's claims of the proved kinds put to their provers, on held clock `held` (with its claim book `cb` and
 * proof book `pv`). A claim the book paid before by its id is left to the claim book, which answers it again. Answers
 * the clock after, the coin proved (`c`), each proved or refused claim's answer (`rs`, a proved one marked `pv: 1`, so
 * the page knows the coin is told), the claims left to the claim book (`left`), and `flags`.
 * @param {any} held @param {unknown} flags @param {any[]} claims @param {(kind: string, pv: unknown) => ProofAt} atOf
 * @param {{ log: boolean, provers?: Readonly<Record<string, Prover>> }} o
 */
export async function claimsProved(held, flags, claims, atOf, { log, provers = PROVERS }) {
  let pv = proofBookOf(held?.pv);
  let cb = held?.cb ?? null;
  let out = flags;
  let c = 0;
  const rs = [];
  const left = [];
  const paid = new Set((cb?.ri ?? []).map((/** @type {[string, number]} */ e) => e[0]));
  const spent = new Set();
  for (const claim of claims) {
    const prover = Object.hasOwn(provers, claim.k) ? provers[claim.k] : null;
    if (!prover?.gold || paid.has(claim.i)) {
      left.push(claim);
      continue;
    }
    const v = proofVerdict(pv, claim.k, await wordOf(prover.gold, atOf(claim.k, pv), [claim]), { log, spent });
    pv = v.pv;
    // a claim kept for its cause is no rule's word against the page
    if (v.no && v.no !== 'wait' && v.no !== 'kept') out = flagsWith(out, log ? `log-${v.no}` : v.no);
    if (v.judge) left.push(claim);
    else if (v.proved) {
      const coin = v.proved.c ?? 0;
      c += coin;
      if (coin > 0) cb = claimKept(cb, claim.i, coin);
      rs.push({ i: claim.i, c: coin, pv: 1 });
    } else rs.push({ i: claim.i, c: 0, why: v.no });
  }
  const rest = { ...(held ?? {}) };
  delete rest.pv;
  delete rest.cb;
  return { held: { ...rest, ...(cb ? { cb } : {}), ...(pv ? { pv } : {}) }, flags: out, c, rs, left };
}

/**
 * A pack frame's arrivals and changes of power of the proved kinds put to their provers. A proved single piece is
 * named by its ask (`stocked`); a proved stack gives its kind room in the book. Answers the clock and the book after,
 * `stocked`, `powered`, the refusals and pieces taken already by ask (`no`, `taken`), and `flags`. `again`: by ask, the print of each arrival answered `wait`.
 * @param {any} held @param {any} book @param {unknown} flags @param {any} m the frame
 * @param {(uid: string) => any} mine the home's copy of a held piece @param {(kind: string, pv: unknown) => ProofAt} atOf
 * @param {{ log: boolean, provers?: Readonly<Record<string, Prover>>, again?: ReadonlyMap<string, string> }} o
 */
export async function packProved(held, book, flags, m, mine, atOf, { log, provers = PROVERS, again = new Map() }) {
  let pv = proofBookOf(held?.pv);
  let b = pieceBookOf(book);
  let out = flags;
  /** @type {Set<string>} */
  const stocked = new Set();
  /** @type {Set<string>} */
  const powered = new Set();
  /** @type {Map<string, string>} */
  const no = new Map();
  /** @type {Map<string, string>} each arrival its proof held, by its ask, with its piece's print */
  const spends = new Map();
  /** @type {Map<string, string>} by ask, the id of a piece the home took already, whose answer the page never heard */
  const taken = new Map();
  const spent = new Set();
  const asks = [
    ...(Array.isArray(m.as) ? m.as : []).map((/** @type {any} */ a) => ({ a, fn: 'piece', args: [a] })),
    ...(Array.isArray(m.us) ? m.us : [])
      .filter((/** @type {any} */ u) => typeof u.k === 'string')
      .map((/** @type {any} */ u) => ({ a: u, fn: 'power', args: [u, mine(u.it?.uid) ?? null] })),
  ];
  for (const { a, fn, args } of asks) {
    const prover = Object.hasOwn(provers, a.k) ? /** @type {any} */ (provers[a.k]) : null;
    if (!prover?.[fn]) continue;
    // asked again after a wait, the same piece is its proof's still: its room was given once, and stands
    if (fn === 'piece' && again.has(a.i) && record(a.it) && again.get(a.i) === printOf(a.it)) {
      if (!stacks(a.it)) stocked.add(a.i);
      spends.set(a.i, printOf(a.it));
      continue;
    }
    const v = proofVerdict(pv, a.k, await wordOf(prover[fn], atOf(a.k, pv), args), { log, spent });
    pv = v.pv;
    // its proof was spent on this very piece, and the page asks again because the answer was lost: no refusal
    const takenAs = v.no === 'spent' && fn === 'piece' ? unheardPieceOf(b, a.it, (uid) => mine(uid) != null) : null;
    if (takenAs) {
      taken.set(a.i, takenAs);
      continue;
    }
    if (v.no && v.no !== 'wait') out = flagsWith(out, log ? `log-item-${v.no}` : `item-${v.no}`);
    if (v.judge) continue;
    if (v.no) no.set(a.i, v.no);
    else if (v.proved && fn === 'power') powered.add(a.i);
    else if (v.proved && record(a.it) && stacks(a.it)) {
      const k = stackKeyOf(a.it);
      const n = v.proved.n ?? countOf(a.it);
      b = pieceBookOf({ ...(b ?? {}), sk: { ...(b?.sk ?? {}), [k]: (b?.sk?.[k] ?? 0) + n } });
    } else if (v.proved) stocked.add(a.i);
    if (v.proved && fn === 'piece' && record(a.it)) spends.set(a.i, printOf(a.it));
  }
  const rest = { ...(held ?? {}) };
  delete rest.pv;
  return { held: { ...rest, ...(pv ? { pv } : {}) }, book: b, flags: out, stocked, powered, no, spends, taken };
}

/** The most arrivals a home keeps proved across a wait. */
const PROOF_WAITS_MAX = 256;
/**
 * The arrivals kept proved across a wait after a pack frame: each the home answered `wait` after its proof held
 * (`spends`) is kept with its print, each answered otherwise is let go. @param {ReadonlyMap<string, string>} kept
 * @param {ReadonlyMap<string, string>} spends @param {{ i: string, no?: string }[]} rs the frame's answers
 */
export function proofsWaited(kept, spends, rs) {
  const out = new Map(kept);
  for (const r of rs) {
    if (!spends.has(r.i)) continue;
    out.delete(r.i);
    if (r.no === 'wait') out.set(r.i, /** @type {string} */ (spends.get(r.i)));
  }
  return new Map([...out].slice(-PROOF_WAITS_MAX));
}
