// @ts-check
// A judged act's gift to the count of its character's live seat (actJudge.js onGift, through seatWords.js): the magic
// rounds of the minutes a session spends on its character's clock, as its page's tick runs them (worldTick.js
// runMagicRoundsFor). The sky's regeneration, a career's Regenerate Health, a Regenerate still running and the record's
// round gifts run through them, credited as a rest's rounds are (seatVitals.js _restFor). A page that ran its rounds
// before the answer came (TrainPc raises its hours at once) was cut for a rise the gift pays: what the count cut in the
// VIT_DUE_MS before it is given back, never more than the gift, and the page is sent it as a `gain`. A court's exit
// fills the count whole instead (`fill`).
import { roundGift, ROUND_S } from './poolCount.js';
import { regenAway } from './vitalsCarry.js';
import { VIT_DUE_MS } from './seatVitals.js';
import { GS_GAIN_MAX } from '../../src/net/gsWire.js';
import { giftKnown, giftTaken } from './giftCarry.js';

const ROUND_MS = ROUND_S * 1000;

/**
 * A rise past the count, `n` of a pool or of health at `nowMs`, kept on `holder` (the count, or its pool) for VIT_DUE_MS
 * so a gift late to its report pays it. @param {any} holder @param {number} nowMs @param {number} n
 */
export function notePast(holder, nowMs, n) {
  if (!(n > 0)) return;
  const pasts = (holder.pasts ??= []);
  while (pasts.length && nowMs - pasts[0] > VIT_DUE_MS) pasts.splice(0, 2);
  pasts.push(nowMs, n);
}

/** What `holder` rose past its count in the VIT_DUE_MS to `nowMs`. @param {any} holder @param {number} nowMs */
function recentPast(holder, nowMs) {
  let n = 0;
  const pasts = holder.pasts ?? [];
  for (let k = 0; k < pasts.length; k += 2) if (nowMs - pasts[k] <= VIT_DUE_MS) n += pasts[k + 1];
  return n;
}

/** `n` of `holder`'s rises past its count paid, the oldest first. @param {any} holder @param {number} n */
function spendPast(holder, n) {
  const pasts = holder.pasts ?? [];
  while (n > 0 && pasts.length) {
    const take = Math.min(n, pasts[1]);
    pasts[1] -= take;
    n -= take;
    if (pasts[1] <= 0) pasts.splice(0, 2);
  }
}

/**
 * A pool's or health's rise its count cut, paid by `given` of the gift: what the page still shows of it is the count's
 * again, and what the page was cut it is sent back. Answers the whole points sent. @param {any} P the count or its pool
 * @param {number} given @param {number} nowMs @param {{ v: () => number, set: (v: number) => void, max: number }} at
 */
function payBack(P, given, nowMs, at) {
  const back = Math.min(recentPast(P, nowMs), given, P.credit, Math.max(0, at.max - at.v()));
  if (!(back > 0)) return 0;
  const owed = Math.min(P.owed ?? 0, back);
  const sent = Math.min(GS_GAIN_MAX, Math.floor(back - owed));
  P.owed = (P.owed ?? 0) - owed;
  P.credit -= owed + sent;
  at.set(at.v() + owed + sent);
  spendPast(P, owed + sent);
  return sent;
}

/**
 * Credits `seat`'s count in room `vitals` the gift `gift` a judged act gave its character: `minutes` of magic rounds.
 * Answers whether a count took it: one dead, or a seat the room counts none of, takes nothing.
 * @param {any} vitals the room's RoomVitals @param {any} seat @param {{ minutes?: unknown }} gift @param {number} [nowMs]
 */
export function judgedGift(vitals, seat, gift, nowMs = vitals.room.nowMs) {
  if (gift?.fill === 1) return judgedFill(vitals, seat, nowMs);
  const minutes = gift?.minutes;
  if (!seat || seat.unserved || !Number.isSafeInteger(minutes) || /** @type {number} */ (minutes) <= 0) return false;
  // a session's gift its character took already, kept or live, is not taken again (giftCarry.js)
  const carry = seat.events?.carry ?? null;
  if (giftKnown(carry, gift?.id)) return false;
  const L = vitals.ledger(seat, nowMs);
  if (L.dead) return false;
  giftTaken(carry, gift?.id);
  vitals._accrue(L, nowMs);
  const was = { h: L.credit, m: L.m.credit, f: L.f.credit };
  const away = /** @type {number} */ (minutes) * ROUND_MS;
  const s = /** @type {number} */ (minutes) * ROUND_S;
  const book = vitals._poolBook(L, seat);
  // a Regenerate's rounds the hours ran out on the page end here too
  const running = L.regenTo > nowMs ? (Math.min(L.regenTo - nowMs, away) / 1000) * (L.regenPerS || 0) : 0;
  if (running > 0) L.regenTo = Math.max(nowMs, L.regenTo - away);
  vitals._credit(L, regenAway(vitals, L, seat, null, away, nowMs, L.hp) + running + roundGift(book.round.h, L.hp, L.max, s), nowMs);
  vitals._poolCredit(L.m, roundGift(book.round.m, L.m.v, L.m.max, s), nowMs);
  vitals._poolCredit(L.f, roundGift(book.round.f, L.f.v, L.f.max, s), nowMs);
  /** @type {Record<string, any>} */
  const frame = { t: 'gain' };
  if (vitals.enforce) {
    const h = payBack(L, L.credit - was.h, nowMs, { v: () => L.hp, set: (v) => (L.hp = v), max: L.max });
    if (h > 0) frame.h = h;
  }
  for (const which of vitals.cutPools ? /** @type {const} */ (['m', 'f']) : []) {
    const P = L[which];
    const n = payBack(P, P.credit - was[which], nowMs, { v: () => P.v, set: (v) => (P.v = v), max: P.max });
    if (n > 0) frame[which] = n;
  }
  if (Object.keys(frame).length > 1) seat.send?.(frame);
  return true;
}

/**
 * A court's exit (src/systems/courtActs.js `fill`): its page fills health, magicka and fatigue as DFU's FillVitalSigns
 * does, so the count is full at once and its next rise is paid whole, as a staff heal fills it (seatVitals.js
 * staffWord). A dead seat, or one the room counts nothing of, takes nothing. @param {any} vitals @param {any} seat
 * @param {number} nowMs
 */
export function judgedFill(vitals, seat, nowMs = vitals.room.nowMs) {
  if (!seat || seat.unserved) return false;
  const L = vitals.ledger(seat, nowMs);
  if (!L || L.dead) return false;
  vitals._accrue(L, nowMs);
  L.max = vitals._max(L, seat);
  L.hp = L.max;
  L.owed = 0;
  L.credit = Math.max(L.credit, L.max);
  L.creditAt = nowMs;
  if (L.lethal) vitals.pending.delete(L);
  L.lethal = 0;
  for (const P of [L.m, L.f]) if (P.heard) [P.v, P.credit, P.owed] = [P.max, Math.max(P.credit, P.max), 0];
  return true;
}

/**
 * The gifts its character was judged while it held no live seat (giftCarry.js giftWaits), taken by its count `L` at
 * its join, each once: the hours' rounds raise the count as they raised its page, which ran them then, never past its
 * most. A dead count takes none, and each is spent either way. Answers how many raised it.
 * @param {any} vitals the room's RoomVitals @param {any} seat @param {any} L @param {number} nowMs
 */
export function takeGifts(vitals, seat, L, nowMs) {
  const carry = seat?.events?.carry;
  const gifts = Array.isArray(carry?.gifts) ? carry.gifts : [];
  if (!gifts.length) return 0;
  carry.gifts = null;
  let n = 0;
  for (const g of gifts) {
    const minutes = g?.minutes;
    if (typeof g?.id !== 'string' || (carry.giftsTaken ?? []).includes(g.id) || !Number.isSafeInteger(minutes) || minutes <= 0) continue;
    giftTaken(carry, g.id);
    if (L.dead) continue;
    const away = minutes * ROUND_MS;
    const s = minutes * ROUND_S;
    const book = vitals._poolBook(L, seat);
    const running = L.regenTo > nowMs ? (Math.min(L.regenTo - nowMs, away) / 1000) * (L.regenPerS || 0) : 0;
    if (running > 0) L.regenTo = Math.max(nowMs, L.regenTo - away);
    const healed = regenAway(vitals, L, seat, null, away, nowMs, L.hp) + running + roundGift(book.round.h, L.hp, L.max, s);
    L.hp = Math.min(L.max, L.hp + vitals.landing(L, healed));
    for (const which of /** @type {const} */ (['m', 'f'])) {
      const P = L[which];
      if (P.heard) P.v = Math.min(P.max, P.v + roundGift(book.round[which], P.v, P.max, s));
    }
    n++;
  }
  return n;
}
