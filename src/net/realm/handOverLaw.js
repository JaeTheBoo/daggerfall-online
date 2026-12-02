// @ts-check
// What a character may hand to another: never what its home took in on the page's word alone. Where the home only
// watches (claims `log`), it marks each piece and count it let in unproved (pieceBook.js `un`, `uc`) and the gold it
// let stand past its rules (claimBook.js `ov`), on the held clock the save carries. A move that hands value on (a
// trade, a listing, a vault's deposit, a payment to another player, a pile another home asks for) leaves those
// behind: the marked pieces stay, a marked kind keeps its marked count, and the gold left covers the marked gold.
// The setting HANDOVER says how strict: `on` refuses, `log` counts what it would refuse, else nothing. Pure.
import { heldOf } from './heldClock.js';
import { piecesOf } from './pieceBook.js';
import { countGold } from './homeChange.js';

/** Whether a home keeps what nothing proves, as the process's own setting says (UNPROVED `keep`): a plain piece, a
 *  count or a change its rules would refuse is taken in marked, as where it only watches, and its log says why.
 *  Gear (pieceBook.js gearPiece), gold, a piece past the game's bounds and what a prover refused are held as ever.
 *  @param {any} env */
export const unprovedKeptOf = (env) => env?.UNPROVED === 'keep';

/** How strict the gate is, as the process's own setting says: `on`, `log`, or `off`. @param {any} env */
export const handOverModeOf = (env) => (env?.HANDOVER === 'on' || env?.HANDOVER === 'log' ? env.HANDOVER : 'off');

const whole = (/** @type {unknown} */ v) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 ? /** @type {number} */ (v) : 0;

/** The gold a save holds that could be handed on: coin, letters and its accounts at the banks. @param {any} save */
export function goldTotalOf(save) {
  const g = countGold(save);
  const banks = Array.isArray(save?.bankAccounts)
    ? save.bankAccounts.reduce((/** @type {number} */ s, /** @type {any} */ a) => s + whole(a?.accountGold), 0)
    : 0;
  return g.c + g.p + banks;
}

/** The marks a save's home left on it: the pieces (`un`), the counts by kind (`uc`) and the gold (`ov`). @param {any} save */
export function unprovedOf(save) {
  const held = /** @type {any} */ (heldOf(save?.held));
  const un = new Set(Array.isArray(held?.pb?.un) ? held.pb.un : []);
  const uc = new Map(Object.entries(held?.pb?.uc ?? {}));
  return { un, uc, ov: whole(held?.cb?.ov) };
}

/**
 * The gate over a move that hands value out of `save`, read before the move changes it. Answers a check of the save
 * after (`'piece-unproved'`, `'gold-unproved'` or null), or null where the save holds no mark.
 * @param {any} save @returns {((after: any) => string | null) | null}
 */
export function handOverGate(save) {
  const { un, uc, ov } = unprovedOf(save);
  if (!un.size && !uc.size && !ov) return null;
  const was = piecesOf(save);
  const gold = goldTotalOf(save);
  return (after) => {
    const now = piecesOf(after);
    for (const uid of un) if (was.by.has(uid) && !now.by.has(uid)) return 'piece-unproved';
    for (const [k, n] of uc)
      if ((now.counts.get(k) ?? 0) < Math.min(whole(n), was.counts.get(k) ?? 0)) return 'piece-unproved';
    const left = goldTotalOf(after);
    return left < gold && left < ov ? 'gold-unproved' : null;
  };
}

/**
 * Whether a pile another home asks for takes what this home took in on the page's word: a marked piece, more of a
 * marked kind than its unmarked count (`counts` the save's, less what was put down), or gold the purse no longer
 * covers (`left`, the gold the home holds after the offer). Answers the finding, or null.
 * @param {any} held the held clock @param {{ uid?: unknown, key?: unknown, n?: unknown, gold?: unknown }} ask
 * @param {ReadonlyMap<string, number>} counts @param {number} left
 */
export function pileUnproved(held, ask, counts, left) {
  const h = /** @type {any} */ (heldOf(held));
  if (ask.gold !== undefined) return left < whole(h?.cb?.ov) ? 'gold-unproved' : null;
  if (typeof ask.uid === 'string') return (h?.pb?.un ?? []).includes(ask.uid) ? 'piece-unproved' : null;
  if (typeof ask.key !== 'string') return null;
  const marked = whole(h?.pb?.uc?.[ask.key]);
  const after = (counts.get(ask.key) ?? 0) + whole(h?.pb?.os?.[ask.key]) - whole(ask.n);
  return marked > 0 && after < marked ? 'piece-unproved' : null;
}

/**
 * The gate's finding `why` under setting `mode`, for character `who`: logged, and the refusal where the gate is on.
 * @param {string | null} why @param {string} mode @param {string} who
 */
export function handOverSaid(why, mode, who) {
  if (!why || (mode !== 'on' && mode !== 'log')) return null;
  console.log(`handover: ${who} ${mode} ${why}`);
  return mode === 'on' ? why : null;
}

/** The gate over a move from save `before` to save `after`, as handOverSaid answers it. @param {any} before @param {any} after @param {string} mode @param {string} who */
export const handOverRefused = (before, after, mode, who) =>
  mode === 'on' || mode === 'log' ? handOverSaid(handOverGate(before)?.(after) ?? null, mode, who) : null;
