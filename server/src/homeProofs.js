// @ts-check
// The proved kinds (src/net/realm/proofBook.js): each kind of gain the server can prove names its prover here, in
// one line. A prover holds up to three functions, each given what the home holds (`at`) and one thing the page asked
// of that kind, with its proof `pf` or none, and each answering a proof's word (proofWordOf) or null:
//   gold(at, claim)          a gold claim: `{ id, c }`, the coin the proof pays, spent once by `id`
//   piece(at, arrival)       an arrival: `{ id }` the piece is the one the server made; `{ id, n }` for a stack
//   power(at, change, was)   a held piece's change of power (`was` the home's copy): `{ id }`
// Null leaves the thing to the rules it had before proofs. `{ no }` refuses it where the home holds the rules; where
// it only watches, it is counted and judged as before. A prover reads its own setting for how strict it is.
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { proofBookOf, proofVerdict, proverBookOf } from '../../src/net/realm/proofBook.js';
import { claimKept, flagsWith } from '../../src/net/realm/claimBook.js';
import { stacks, stackKeyOf, countOf, pieceBookOf } from '../../src/net/realm/pieceBook.js';
import { madeProver } from './homeMade.js';

/**
 * What a prover is given: the home's environment, the character and its account, its level, the held clock's
 * seconds, the rooms it sits in (the newest last), the claims setting, the save the home holds (read once), and the
 * prover's own book (a word's `b` replaces it).
 * @typedef {{ env: any, id: string, account: string | null, level: number, seconds: number, rooms: string[],
 *   mode: 'log' | 'on', save: () => any, book: unknown }} ProofAt
 * @typedef {(at: ProofAt, ...asked: any[]) => unknown} ProverFn
 * @typedef {{ gold?: ProverFn, piece?: ProverFn, power?: ProverFn }} Prover
 */

/** @type {Readonly<Record<string, Prover>>} the proved kinds, one line each: the kind's name and its prover */
export const PROVERS = Object.freeze({
  made: madeProver,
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
 * What a prover is given, for the home's held character `h`. @param {any} h @param {any} env @param {'log' | 'on'} mode
 * @param {number} level @param {(text: string) => any} parse @returns {(kind: string, pv: unknown) => ProofAt}
 */
export function proofAtOf(h, env, mode, level, parse) {
  let save;
  let read = false;
  const clock = heldOf(h.heldClock) ?? newHeld();
  return (kind, pv) => ({
    env,
    id: h.id,
    account: typeof h.player === 'string' ? h.player : null,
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
    if (v.no && v.no !== 'wait') out = flagsWith(out, log ? `log-${v.no}` : v.no);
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
 * A pack frame's arrivals and changes of power of the proved kinds put to their provers, on held clock `held` and
 * piece book `book`. A proved single piece is named by its ask (`stocked`), as a place's stock names one; a proved
 * stack gives its kind room to rise in the book. Answers the clock after, the book after, `stocked`, the changes
 * proved (`powered`), the refusals by ask (`no`, `wait` among them), and `flags`.
 * @param {any} held @param {any} book @param {unknown} flags @param {any} m the frame
 * @param {(uid: string) => any} mine the home's copy of a held piece @param {(kind: string, pv: unknown) => ProofAt} atOf
 * @param {{ log: boolean, provers?: Readonly<Record<string, Prover>> }} o
 */
export async function packProved(held, book, flags, m, mine, atOf, { log, provers = PROVERS }) {
  let pv = proofBookOf(held?.pv);
  let b = pieceBookOf(book);
  let out = flags;
  /** @type {Set<string>} */
  const stocked = new Set();
  /** @type {Set<string>} */
  const powered = new Set();
  /** @type {Map<string, string>} */
  const no = new Map();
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
    const v = proofVerdict(pv, a.k, await wordOf(prover[fn], atOf(a.k, pv), args), { log, spent });
    pv = v.pv;
    if (v.no && v.no !== 'wait') out = flagsWith(out, log ? `log-item-${v.no}` : `item-${v.no}`);
    if (v.judge) continue;
    if (v.no) no.set(a.i, v.no);
    else if (v.proved && fn === 'power') powered.add(a.i);
    else if (v.proved && record(a.it) && stacks(a.it)) {
      const k = stackKeyOf(a.it);
      const n = v.proved.n ?? countOf(a.it);
      b = pieceBookOf({ ...(b ?? {}), sk: { ...(b?.sk ?? {}), [k]: (b?.sk?.[k] ?? 0) + n } });
    } else if (v.proved) stocked.add(a.i);
  }
  const rest = { ...(held ?? {}) };
  delete rest.pv;
  return { held: { ...rest, ...(pv ? { pv } : {}) }, book: b, flags: out, stocked, powered, no };
}
