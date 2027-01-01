// @ts-check
// A crafting station's fee through the home (actKinds.js stationFee, stationRefund), worked out here with no judge.
// The fee comes off the save the home holds, coin first and then the pack's letters, as a numbered change. The home
// keeps what each fee took by its work (heldClock.js `sv`) and answers a voucher signed for that work alone. A refusal
// the account service signed gives back exactly what its work's fee took, once. A station the page reads as the
// character's own is free where the save holds it in one of the character's own rooms, or, for a visitor, where the
// caravan's room it names says the character sits there with that station.
import { OWN_STATION_FEE, decorStationOf, feeSplit, refusalTrue, stationFeeOf, voucherSig, voucherText } from '../../src/net/stationLaw.js';
import { STATION_KEPT_MAX, heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { DECOR_ROOM_RE } from '../../src/net/realm/actKinds.js';
import { caravanHoldsStation } from './caravanStations.js';

/** A move of `c` coin and `p` paper, as a change carries it: each left out at nought. @param {number} c @param {number} p */
const moved = (c, p) => ({ ...(c ? { c } : {}), ...(p ? { p } : {}) });

/**
 * Whether `save` holds station `f` in a room of the character's own whose pieces the save keeps: a deed's house, the
 * ship's cabin, a boat's cabin or the caravan. A station there was paid its licence as it was placed. An online home's
 * pieces are the account service's, which finds them itself.
 * @param {any} save @param {string} f
 */
export function ownRoomHoldsStation(save, f) {
  const station = decorStationOf(f);
  const scenes = Array.isArray(save?.sceneCache?.scenes) ? save.sceneCache.scenes : [];
  return scenes.some(
    (scene) =>
      typeof scene?.sceneName === 'string' &&
      DECOR_ROOM_RE.test(scene.sceneName) &&
      Array.isArray(scene.decor) &&
      scene.decor.some((piece) => piece?.station === station),
  );
}

/**
 * The home's answer to station act `k` with arguments `a`, for character `id` on save `save` and held clock `clock`:
 * `{ ok: true, set: {}, own, v? }` (a fee answers its voucher, `v`) or `{ ok: false, why }`. A work pays once, a
 * disenchant of many pieces a fee for each (`n`). A refund needs the service's refusal of a work this home took a fee
 * for and has not refunded.
 * @param {any} env @param {string} id @param {string} k @param {any} a @param {any} save @param {unknown} clock
 * @returns {Promise<{ ok: true, set: Record<string, unknown>, own: { c?: number, p?: number }, v?: string } | { ok: false, why: string }>}
 */
export async function stationAnswer(env, id, k, a, save, clock) {
  const kept = heldOf(clock)?.sv ?? [];
  if (k === 'stationFee') {
    if (kept.some((e) => e.w === a.w)) return { ok: false, why: 'paid' };
    const isOwnStation =
      a.own === 1 && (ownRoomHoldsStation(save, a.f) || (a.cv !== undefined && (await caravanHoldsStation(env, a.cv, id, a.f))));
    const g = isOwnStation ? OWN_STATION_FEE : stationFeeOf(a.f, a.n);
    const split = feeSplit(save, g);
    if (!split) return { ok: false, why: 'short' };
    const sig = await voucherSig(env?.VAULT_KEY, id, a.w, a.f, g);
    if (!sig) return { ok: false, why: 'judge' };
    return { ok: true, set: {}, own: moved(-split.c, -split.p), v: voucherText(a.w, a.f, g, sig) };
  }
  const e = kept.find((x) => x.w === a.w);
  if (!e || e.r === 1 || !(await refusalTrue(env?.VAULT_KEY, id, a.w, a.sig))) return { ok: false, why: 'refund' };
  return { ok: true, set: {}, own: moved(e.c ?? 0, e.p ?? 0) };
}

/**
 * Held clock `clock` with station act `k` kept: a fee's work and what it took (`gold`, the home's move), the oldest let
 * go past STATION_KEPT_MAX; a refund marks its work refunded. @param {unknown} clock @param {string} k @param {any} a
 * @param {string} i @param {{ c?: number, p?: number }} gold
 */
export function stationKeptMark(clock, k, a, i, gold) {
  const held = heldOf(clock) ?? newHeld();
  const sv = held.sv ?? [];
  if (k === 'stationRefund') return { ...held, sv: sv.map((e) => (e.w === a.w ? { ...e, r: /** @type {1} */ (1) } : e)) };
  const e = { i, w: a.w, f: a.f, ...moved(-(gold.c ?? 0), -(gold.p ?? 0)) };
  return { ...held, sv: [...sv, e].slice(-STATION_KEPT_MAX) };
}

/** A fee asked again by its id `i`: its voucher, signed again from what the home kept, never from the ask. @param {any} env
 *  @param {string} id @param {unknown} clock @param {string} k @param {unknown} i @returns {Promise<{ v?: string }>} */
export async function stationKeptVoucher(env, id, clock, k, i) {
  const e = k === 'stationFee' ? (heldOf(clock)?.sv ?? []).find((x) => x.i === i) : null;
  if (!e) return {};
  const g = (e.c ?? 0) + (e.p ?? 0);
  const sig = await voucherSig(env?.VAULT_KEY, id, e.w, e.f, g);
  return sig ? { v: voucherText(e.w, e.f, g, sig) } : {};
}
