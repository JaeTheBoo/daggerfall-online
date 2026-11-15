// @ts-check
// Proofs: the door by which a gain or an arrival is the server's word and not the page's. A page that holds the
// server's proof of a thing (a signed receipt, a mint's id) sends it with the claim, the arrival or the change of
// power, as `pf`, beside the kind that names its prover (server/src/homeProofs.js). The prover answers what the
// proof is worth; the home spends each proof once by its id, and keeps the prover's own small book beside it. Both
// ride the held clock as `pv`, so they go where the save goes. Pure: the home, the page and the tests run it.
import { keyOf } from './claimBook.js';

/** The longest proof a page sends, as text or as JSON. */
export const PROOF_CHARS_MAX = 2048;
/** The longest id a prover spends a proof by. */
export const PROOF_ID_MAX = 128;
/** The proofs a kind keeps spent, the newest: a prover whose proofs live longer refuses the old ones itself. */
export const PROOF_SPENT_MAX = 512;
/** The most a prover's own book holds, as JSON, and the most kinds the book keeps. */
export const PROOF_BOOK_CHARS_MAX = 4096;
export const PROOF_KINDS_MAX = 16;
/** A kind's name, as a claim and an arrival name it. */
const KIND_RE = /^[a-z]{1,16}$/;
const HASH_RE = /^[0-9a-z]{1,11}$/;
/** A reason a prover gives for a refusal: it is the flag's name, after `item-` or `log-`. */
export const PROOF_NO_RE = /^[a-z][a-z-]{0,15}$/;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** The length of `v` as JSON, or Infinity where it is none. @param {unknown} v */
const jsonChars = (v) => {
  try {
    const s = JSON.stringify(v);
    return typeof s === 'string' ? s.length : Infinity;
  } catch {
    return Infinity;
  }
};

/** A fresh copy of a book's JSON value. @param {unknown} v */
const copied = (v) => JSON.parse(JSON.stringify(v));

/** Whether `pf` is a proof as a page sends it: absent, a short text, or a small record. @param {unknown} pf */
export const proofValid = (pf) =>
  pf === undefined ||
  (typeof pf === 'string' && pf.length > 0 && pf.length <= PROOF_CHARS_MAX) ||
  (record(pf) && jsonChars(pf) <= PROOF_CHARS_MAX);

/**
 * The proof book: by kind, `s` the proofs spent (hashed, the newest last) and `b` the prover's own book.
 * @typedef {Record<string, { s?: string[], b?: unknown }>} ProofBook
 */

/** `v` as a proof book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {ProofBook | null} */
export function proofBookOf(v) {
  if (!record(v)) return null;
  /** @type {ProofBook} */
  const out = {};
  for (const [kind, e] of Object.entries(/** @type {Record<string, any>} */ (v)).slice(0, PROOF_KINDS_MAX)) {
    if (!KIND_RE.test(kind) || !record(e)) continue;
    const s = Array.isArray(e.s)
      ? e.s.filter((h) => typeof h === 'string' && HASH_RE.test(h)).slice(-PROOF_SPENT_MAX)
      : [];
    const b = e.b !== undefined && e.b !== null && jsonChars(e.b) <= PROOF_BOOK_CHARS_MAX ? copied(e.b) : undefined;
    if (s.length || b !== undefined) out[kind] = { ...(s.length ? { s } : {}), ...(b !== undefined ? { b } : {}) };
  }
  return Object.keys(out).length ? out : null;
}

/** Whether proof `id` of `kind` was spent. @param {ProofBook | null} pv @param {string} kind @param {string} id */
export const proofSpentIn = (pv, kind, id) => (pv?.[kind]?.s ?? []).includes(keyOf(kind, id));

/** `pv` with proof `id` of `kind` spent. @param {ProofBook | null} pv @param {string} kind @param {string} id */
export function proofSpend(pv, kind, id) {
  const b = proofBookOf(pv) ?? {};
  const e = b[kind] ?? {};
  return proofBookOf({ ...b, [kind]: { ...e, s: [...(e.s ?? []), keyOf(kind, id)].slice(-PROOF_SPENT_MAX) } });
}

/** The prover's own book of `kind`, or null. @param {ProofBook | null} pv @param {string} kind */
export const proverBookOf = (pv, kind) => (pv?.[kind]?.b === undefined ? null : copied(pv[kind].b));

/** `pv` with the prover's own book of `kind` set; null or one too large drops it. @param {ProofBook | null} pv @param {string} kind @param {unknown} book */
export function proverBookSet(pv, kind, book) {
  const b = proofBookOf(pv) ?? {};
  const { b: _was, ...e } = b[kind] ?? {};
  const keep = book !== undefined && book !== null && jsonChars(book) <= PROOF_BOOK_CHARS_MAX;
  return proofBookOf({ ...b, [kind]: { ...e, ...(keep ? { b: book } : {}) } });
}

/**
 * A prover's word, kept to its shape, or null for none: `{ id, c?, n? }` the proof holds and spends once by `id`
 * (`c` the coin it pays, `n` how many of a stacking kind it gives), or `{ no }` a refusal by its reason. `wait`:
 * the proof may yet come, and the thing is asked again. `b` is the prover's own book after, in either.
 * @param {unknown} w @returns {{ id: string, c?: number, n?: number, b?: unknown } | { no: string, b?: unknown } | null}
 */
export function proofWordOf(w) {
  if (!record(w)) return null;
  const o = /** @type {any} */ (w);
  const b = 'b' in o ? { b: o.b } : {};
  if (typeof o.no === 'string' && PROOF_NO_RE.test(o.no)) return { no: o.no, ...b };
  if (typeof o.id !== 'string' || o.id.length === 0 || o.id.length > PROOF_ID_MAX) return null;
  const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
  if ((o.c !== undefined && !whole(o.c)) || (o.n !== undefined && !whole(o.n))) return null;
  return { id: o.id, ...(o.c !== undefined ? { c: o.c } : {}), ...(o.n !== undefined ? { n: o.n } : {}), ...b };
}

/**
 * A prover's word on one claim, an arrival or a change, answered on `pv` with the ids spent earlier in the same
 * frame (`spent`, which this adds to). `proved`: the proof holds and is spent now. `no`: the reason it is refused, a
 * proof spent before (`spent`) among them. `judge`: the thing is judged as it was before proofs, by its own rules:
 * the prover had no word on it, or where the home only watches, a refusal. `wait` is no rule's word.
 * @param {ProofBook | null} pv @param {string} kind @param {unknown} word @param {{ log: boolean, spent: Set<string> }} at
 * @returns {{ pv: ProofBook | null, proved?: { id: string, c?: number, n?: number }, no?: string, judge?: true }}
 */
export function proofVerdict(pv, kind, word, { log, spent }) {
  const w = proofWordOf(word);
  // a wait changes nothing, the prover's own book included: the same ask comes again and is judged afresh
  if (w && 'no' in w && w.no === 'wait') return { pv: proofBookOf(pv), no: 'wait' };
  let book = 'b' in (w ?? {}) ? proverBookSet(pv, kind, /** @type {any} */ (w).b) : proofBookOf(pv);
  if (!w) return { pv: book, judge: true };
  if ('no' in w) return { pv: book, no: w.no, ...(log ? { judge: /** @type {true} */ (true) } : {}) };
  const h = keyOf(kind, w.id);
  if (spent.has(h) || proofSpentIn(book, kind, w.id))
    return { pv: book, no: 'spent', ...(log ? { judge: /** @type {true} */ (true) } : {}) };
  spent.add(h);
  book = proofSpend(book, kind, w.id);
  const { b: _b, ...proved } = w;
  return { pv: book, proved };
}
