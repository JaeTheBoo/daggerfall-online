// @ts-check
// A Profession Scroll read through the home (actKinds.js profScroll, profScrollBack). The judge moves the scroll in the
// pack (systems/scrolls/scrollActs.js); this module is the home's own part of both acts. A read is asked only while the
// home can sign, and its answer carries a voucher for that read alone. The home keeps each read it took a scroll for
// (heldClock.js `ps`), so a scroll comes back once, and only on the account service's signed refusal of its read.
import { SCROLL_KEPT_MAX, heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { scrollRefusalTrue, scrollVoucherSig, scrollVoucherText } from '../../src/net/scrollVoucher.js';

/** The acts a Profession Scroll is read and given back by. */
const READ = 'profScroll';
const BACK = 'profScrollBack';

/** Whether act `k` is a Profession Scroll's. @param {string} k */
export const scrollKind = (k) => k === READ || k === BACK;

/**
 * Why the home refuses scroll act `k` with arguments `a` before the judge runs it, or null. A read needs the vault's
 * key, so its voucher can be signed, and a read this home took a scroll for already is not taken twice. A scroll given
 * back needs a read this home took one for, not given back yet, and the service's signed refusal of it.
 * @param {any} env @param {string} characterId @param {string} k @param {any} a @param {unknown} clock
 * @returns {Promise<string | null>}
 */
export async function scrollActRefusal(env, characterId, k, a, clock) {
  if (!scrollKind(k)) return null;
  const kept = heldOf(clock)?.ps ?? [];
  if (k === READ) {
    if (!env?.VAULT_KEY) return 'judge';
    return kept.some((e) => e.w === a?.w) ? 'paid' : null;
  }
  const taken = kept.find((e) => e.w === a?.w);
  if (!taken || taken.r === 1) return 'refund';
  return (await scrollRefusalTrue(env?.VAULT_KEY, characterId, taken.w, a?.sig)) ? null : 'refund';
}

/**
 * What a scroll act the judge allowed leaves the home: the held clock `held` with the read kept (or marked given back),
 * and for a read, its voucher `v`. Null for any other act.
 * @param {any} env @param {string} characterId @param {string} k @param {any} a @param {unknown} clock
 * @returns {Promise<{ held: any, v?: string } | null>}
 */
export async function scrollAnswered(env, characterId, k, a, clock) {
  if (!scrollKind(k)) return null;
  const held = heldOf(clock) ?? newHeld();
  const kept = held.ps ?? [];
  if (k === BACK) return { held: { ...held, ps: kept.map((e) => (e.w === a.w ? { ...e, r: /** @type {1} */ (1) } : e)) } };
  const sig = await scrollVoucherSig(env?.VAULT_KEY, characterId, a.w);
  const ps = [...kept, { i: a.i, w: a.w }].slice(-SCROLL_KEPT_MAX);
  return { held: { ...held, ps }, ...(sig ? { v: scrollVoucherText(a.w, sig) } : {}) };
}

/** The read kept under act id `i` whose scroll is still taken, or undefined. @param {unknown} clock @param {unknown} i */
const takenUnder = (clock, i) => (heldOf(clock)?.ps ?? []).find((e) => e.i === i && e.r !== 1);

/**
 * Read act `k` asked again by its id `i`, as the home's kept money acts answer one (heldClock.js `ma`): `{ i }` while
 * the home keeps the read and its scroll is still taken, so a read whose answer was lost is never taken twice, however
 * many acts came after it. Undefined for any other act.
 * @param {unknown} clock @param {string} k @param {unknown} i
 */
export const scrollReadKept = (clock, k, i) => (k === READ && takenUnder(clock, i) ? { i } : undefined);

/**
 * A read asked again by its act's id `i`: its voucher, signed again from what the home kept, never from the ask. A
 * read whose scroll was given back has none.
 * @param {any} env @param {string} characterId @param {unknown} clock @param {string} k @param {unknown} i
 * @returns {Promise<{ v?: string }>}
 */
export async function scrollKeptVoucher(env, characterId, clock, k, i) {
  const taken = k === READ ? takenUnder(clock, i) : null;
  if (!taken) return {};
  const sig = await scrollVoucherSig(env?.VAULT_KEY, characterId, taken.w);
  return sig ? { v: scrollVoucherText(taken.w, sig) } : {};
}
