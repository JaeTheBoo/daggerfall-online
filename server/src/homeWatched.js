// @ts-check
// The watched words (claimBook.js CLAIM_WATCHED), proved on the page's word alone and each logged by its own name: a
// caravan escort's pay (`escort`, its proof the trip's id) and a caravan counter's pieces and coin (`counter`, its proof
// `{ t }` the trip's id, `n` a stack's count). No server holds the living world's trips, so the owner reads these logs
// apart and holds a kind strict again by taking its name out of the list. An escort is paid once a trip.
import { keyOf, flagsWith, watchedAs } from '../../src/net/realm/claimBook.js';
import { escortMost, counterRefusal, counterStackMost, COUNTER_PURSE_MOST } from '../../src/net/realm/roadLaw.js';

/** The flags a watched word past the road's own tables is counted by (roadLaw.js). */
export const WATCH_ESCORT_OVER = 'watch-escort-over';
export const WATCH_COUNTER_KIND = 'watch-counter-kind';

const tripOf = (/** @type {unknown} */ pf) => {
  const t = typeof pf === 'string' ? pf : pf && typeof pf === 'object' ? /** @type {any} */ (pf).t : null;
  return typeof t === 'string' && t.length > 0 && t.length <= 128 ? t : null;
};
const roomOf = (/** @type {import('./homeProofs.js').ProofAt} */ at) => at.rooms.at(-1) ?? 'no room';
/** One line of a watched kind's own log. @param {import('./homeProofs.js').ProofAt} at @param {string} name @param {string} what @param {string} trip */
const said = (at, name, what, trip) => console.log(`${name}: ${at.id} ${at.mode} ${what} at ${roomOf(at)} trip ${JSON.stringify(trip)}`);

/** An escort's pay: paid whole, once a trip. @param {import('./homeProofs.js').ProofAt} at @param {any} claim */
function escortGold(at, claim) {
  const name = watchedAs('escort');
  const trip = tripOf(claim?.pf);
  if (!name) return { no: 'escort' };
  if (!trip) return { no: 'shape' };
  const most = escortMost(at.level);
  said(at, name, `${claim.c} gold${claim.c > most ? `, paid the most, ${most}` : ''}`, trip);
  return { id: keyOf('escort', trip), c: Math.min(claim.c, most) };
}

/** A counter's coin, its purse taken where its caravan was robbed: paid whole. @param {import('./homeProofs.js').ProofAt} at @param {any} claim */
function counterGold(at, claim) {
  const name = watchedAs('counter');
  const trip = tripOf(claim?.pf);
  if (!name) return { no: 'counter' };
  if (!trip) return { no: 'shape' };
  said(at, name, `${claim.c} gold`, trip);
  return { id: `${keyOf('counter', trip)}.${claim.i}`, c: Math.min(claim.c, COUNTER_PURSE_MOST) };
}

/** A counter's piece, bought or taken: taken in as the page tells it, a stack by the count its proof says. @param {import('./homeProofs.js').ProofAt} at @param {any} a */
function counterPiece(at, a) {
  const name = watchedAs('counter');
  const trip = tripOf(a?.pf);
  if (!name) return { no: 'counter' };
  if (!trip) return { no: 'shape' };
  const n = a?.pf?.n;
  const stack = Number.isSafeInteger(a?.n);
  const why = counterRefusal(a?.it, at.level);
  const count = stack ? Math.min(a.n, Number.isSafeInteger(n) && n > 0 ? n : 1, counterStackMost(a?.it)) : 1;
  said(at, name, `${count} ${String(a.it?.name ?? 'piece').slice(0, 48)}${why ? `, refused: ${why}` : ''}`, trip);
  if (why) return { no: 'source' };
  return { id: `${keyOf('counter', trip)}.${a.i}`, ...(stack ? { n: count } : {}) };
}

export const escortProver = Object.freeze({ gold: escortGold });
export const counterProver = Object.freeze({ gold: counterGold, piece: counterPiece });

/**
 * `flags` with each watched claim of a gain frame its prover paid counted by its kind's name. @param {unknown} flags
 * @param {any[]} claims @param {{ i: string, c: number, pv?: number }[]} rs the provers' answers
 */
export function watchedFlags(flags, claims, rs) {
  let out = flags;
  for (const r of rs) {
    const claim = claims.find((c) => c.i === r.i);
    const name = r.pv === 1 ? watchedAs(claim?.k) : null;
    if (name) out = flagsWith(out, name);
    if (name && claim?.k === 'escort' && claim.c > r.c) out = flagsWith(out, WATCH_ESCORT_OVER);
  }
  return /** @type {any} */ (out);
}

/**
 * `flags` with each watched arrival of a pack frame its prover took counted by its kind's name. @param {unknown} flags
 * @param {any[]} arrivals @param {{ no: ReadonlyMap<string, string> }} proofs
 */
export function watchedArrived(flags, arrivals, proofs) {
  let out = flags;
  for (const a of arrivals) {
    const name = watchedAs(a?.k);
    if (name && !proofs.no.has(a.i)) out = flagsWith(out, name);
    if (name && a.k === 'counter' && proofs.no.get(a.i) === 'source') out = flagsWith(out, WATCH_COUNTER_KIND);
  }
  return /** @type {any} */ (out);
}
