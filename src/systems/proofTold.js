// @ts-check
// The page's half of the proof door for pieces (net/realm/proofBook.js, server/src/homeProofs.js). A host that
// gives the character a piece the server made, with the server's proof of it, tells it here (`proofTold`) as the
// piece goes into the lists. The pack watch asks the home for it under that proof's kind, with the proof, and lets
// the proof go once the home has answered. A single piece is known by its record and its id, a stacking kind by
// its key: one proof a kind's rise. Gold carries its proof itself (gainGate.js gainTold).
import { PIECE_UID_RE, stacks, stackKeyOf } from '../net/realm/pieceBook.js';
import { proofValid } from '../net/realm/proofBook.js';

/** The most proofs held by id and by stack key: the newest. */
export const PROOFS_HELD_MAX = 256;
const KIND_RE = /^[a-z]{1,16}$/;

/** @type {WeakMap<object, { k: string, pf: unknown }>} */
let byPiece = new WeakMap();
/** @type {Map<string, { k: string, pf: unknown }>} */
const byUid = new Map();
/** @type {Map<string, { k: string, pf: unknown, it: any }>} */
const byStack = new Map();

const kept = (/** @type {Map<string, any>} */ m, /** @type {string} */ key, /** @type {any} */ v) => {
  m.delete(key);
  m.set(key, v);
  if (m.size > PROOFS_HELD_MAX) m.delete(/** @type {string} */ (m.keys().next().value));
};
const uidOf = (/** @type {any} */ it) => (typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid) ? it.uid : null);

/**
 * Piece `it` is the server's, by proof `pf` of kind `kind`: asked for under it. A proof that is not one is not kept.
 * @param {any} it @param {string} kind @param {unknown} pf
 */
export function proofTold(it, kind, pf) {
  if (!it || typeof it !== 'object' || !KIND_RE.test(kind) || pf === undefined || !proofValid(pf)) return;
  const p = { k: kind, pf };
  // a stack's proof keeps the piece it was told for: its kind's key is coarser than what the proof made
  if (stacks(it)) return kept(byStack, stackKeyOf(it), { ...p, it: { ...it } });
  byPiece.set(it, p);
  const uid = uidOf(it);
  if (uid) kept(byUid, uid, p);
}

/** The proof the page holds for piece `it`, or null; a stack's with the piece it was told for (`it`).
 *  @param {any} it @returns {{ k: string, pf: unknown, it?: any } | null} */
export function proofOf(it) {
  if (!it || typeof it !== 'object') return null;
  if (stacks(it)) return byStack.get(stackKeyOf(it)) ?? null;
  const uid = uidOf(it);
  return byPiece.get(it) ?? (uid ? byUid.get(uid) : null) ?? null;
}

/** The home answered the ask that carried the proof of `what`, a piece or a stack's key: it is let go. @param {unknown} what */
export function proofDone(what) {
  if (typeof what === 'string') return void byStack.delete(what);
  if (!what || typeof what !== 'object') return;
  byPiece.delete(what);
  const uid = uidOf(what);
  if (uid) byUid.delete(uid);
}

/** Every proof let go, as a new session starts. */
export function proofsCleared() {
  byPiece = new WeakMap();
  byUid.clear();
  byStack.clear();
}
