// @ts-check
// The estate prover (homeProofs.js PROVERS): an heir's estate paid after its birth is a gold claim of kind `estate`.
// The account service holds the estate its line's record keeps for the character's person (VAULT_ESTATE_PATH,
// server-account/src/estateServed.js). A character's first save holds the estate paid at its birth, so the checkout
// writes the estate as it stands into the prover's own book, once (estateStamped). A claim is paid what the estate grew
// past the book, spent once by the estate's sum, and the book moves to it. Where the home holds the rules, a claim
// asked before the line's write lands is kept in the book (`k`) and paid as the home's own change once it has.
import { vaultAsk } from './characterHome.js';
import { VAULT_ESTATE_PATH } from '../../src/net/realm/vaultWire.js';
import { proofBookOf, proverBookOf, proverBookSet, proofSpend } from '../../src/net/realm/proofBook.js';
import { claimKept } from '../../src/net/realm/claimBook.js';
import { GOLD_CHANGE_MOST } from '../../src/net/realm/homeChange.js';
import { HOME_FLUSH_LATER_MS } from '../../src/net/realm/charHome.js';
import { metricsGold } from './homeMetrics.js';

/** The kind an estate is claimed under, and its prover's name. */
export const ESTATE_KIND = 'estate';
/** The most estate claims a book keeps for the line's write. */
export const ESTATE_KEPT_MAX = 16;
const ID_RE = /^[0-9a-f]{16}$/;
/** The claims a book keeps. @param {any} book @returns {string[]} */
const keptOf = (book) => (Array.isArray(book?.k) ? book.k.filter((/** @type {unknown} */ i) => typeof i === 'string' && ID_RE.test(i)) : []);

/** The estate the account service holds for the character a home holds, or null when it did not answer.
 *  @param {any} env @param {{ id: string, lease: unknown, epoch: unknown }} h */
async function estateOf(env, h) {
  const r = await vaultAsk(env, VAULT_ESTATE_PATH, { id: h.id, lease: h.lease, epoch: h.epoch });
  return Number.isSafeInteger(r?.e) && r.e >= 0 ? /** @type {number} */ (r.e) : null;
}

/**
 * The held clock of character `h`, with the estate it holds now written as paid where its book holds none yet.
 * @param {any} env @param {any} h
 */
export async function estateStamped(env, h) {
  const held = h.heldClock;
  const pv = proofBookOf(held?.pv);
  if (Number.isSafeInteger(proverBookOf(pv, ESTATE_KIND)?.e)) return held;
  const e = await estateOf(env, h);
  return e == null ? held : { ...held, pv: proverBookSet(pv, ESTATE_KIND, { e }) };
}

/**
 * An estate's claim: the estate's growth past what the book holds paid. With nothing grown the line's write may not
 * have landed yet: where the home holds the rules the claim is kept (estateKeptDue), where it watches the page asks
 * again. With no book, the estate as it stands is paid already.
 * @param {import('./homeProofs.js').ProofAt} at @param {{ i?: unknown }} [claim]
 */
async function estateGold(at, claim) {
  const e = await estateOf(at.env, at);
  if (e == null) return { no: 'wait' };
  const base = Number.isSafeInteger(at.book?.e) ? /** @type {number} */ (at.book.e) : null;
  if (base == null) return { no: 'estate', b: { e } };
  const k = keptOf(at.book);
  if (e <= base && at.mode === 'on' && typeof claim?.i === 'string' && ID_RE.test(claim.i))
    return { no: 'kept', b: { e: base, k: [...k.filter((i) => i !== claim.i), claim.i].slice(-ESTATE_KEPT_MAX) } };
  if (e <= base) return { no: 'wait' };
  // the claims kept for this write are answered by this payment: one line's write is one payment
  return { id: `estate:${e}`, c: e - base, b: { e } };
}

/**
 * The estate claims held character `h` keeps, paid once its line's record holds more than the book: the growth as
 * one numbered change, the claims marked paid and the book moved to it. Only where the home holds the rules (`mode`
 * `on`). Answers the coin paid. @param {any} home the Character @param {any} h @param {string} mode the home's claims
 */
export async function estateKeptDue(home, h, mode) {
  const o = h?.owned;
  if (mode !== 'on' || !o || h.dead || !h.heldClock) return 0;
  const pv = proofBookOf(h.heldClock.pv);
  const book = proverBookOf(pv, ESTATE_KIND);
  const kept = keptOf(book);
  if (!kept.length || !Number.isSafeInteger(book?.e)) return 0;
  const e = await estateOf(home.env, h);
  if (e == null || e <= book.e) return 0;
  const c = e - book.e;
  if (!(Number.isSafeInteger(o.pc + c) && o.pc + c <= GOLD_CHANGE_MOST)) return 0;
  // the first claim is paid the growth, the rest are answered paid: one line's write is one payment
  let cb = h.heldClock.cb ?? null;
  for (const [n, i] of kept.entries()) cb = claimKept(cb, i, n === 0 ? c : 0);
  const after = proofSpend(proverBookSet(pv, ESTATE_KIND, { e }), ESTATE_KIND, `estate:${e}`);
  h.heldClock = { ...h.heldClock, ...(after ? { pv: after } : {}), ...(cb ? { cb } : {}) };
  const told = home._change(o, { c });
  o.pc += c;
  h.dirty = true;
  h.due ??= Date.now() + HOME_FLUSH_LATER_MS;
  console.log(`gains: ${h.id} ${mode} estate kept and paid ${c}: ${kept.join(' ')}`);
  metricsGold(home, 'in', 'estate', c);
  await home._keepLight();
  home._tell({ t: 'own', ...told });
  await home._arm();
  return c;
}

export const estateProver = Object.freeze({ gold: estateGold });
