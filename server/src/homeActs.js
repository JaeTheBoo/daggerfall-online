// @ts-check
// The home's way to the game server's judge (src/net/realm/actKinds.js). A page's act, and the home's own boot of a
// record at a checkout, are run there on the save the home holds: the judge answers the server fields the rule set,
// and the home keeps only the ones the act may change. A relay with no judge refuses every act and boots nothing.
import { ACTS_PER_MINUTE, ACT_MARK_RE, JUDGE_WAIT_MS, JUDGE_KEY_HEADER, JUDGE_PATH, JOURNEY_MINUTES_MOST, actValid, actSetOf, actFrameMax } from '../../src/net/realm/actKinds.js';
import { GOLD_CHANGE_MOST } from '../../src/net/realm/homeChange.js';
import { craftKind, piecesAnswered } from '../../src/net/realm/actKinds.js';
import { craftAnswerOk } from '../../src/net/realm/craftBook.js';
import { lawArgs, lawKind, lawAnswerOf } from './homeLaw.js';
import { enchantArgs } from './homeEnchant.js';

/** Whether the relay can reach a judge: its binding (or address) and its key. @param {any} env */
export const judgeOn = (env) =>
  typeof env?.GS_JUDGE_KEY === 'string' &&
  env.GS_JUDGE_KEY.length > 0 &&
  (typeof env?.JUDGE?.fetch === 'function' || (typeof env?.GS_JUDGE_URL === 'string' && env.GS_JUDGE_URL.length > 0));

/** The longest refusal the home passes on from the judge, in characters. */
const WHY_MAX = 200;
/** A judge's gold answer: coin and paper apart, each a whole move within a change's bound, at least one. @param {unknown} v */
export const goldAnswerOk = (v) => {
  const g = /** @type {any} */ (v);
  const move = (/** @type {unknown} */ n) =>
    n === undefined || (Number.isSafeInteger(n) && n !== 0 && Math.abs(/** @type {number} */ (n)) <= GOLD_CHANGE_MOST);
  return !!g && typeof g === 'object' && !Array.isArray(g) && move(g.c) && move(g.p) && (g.c !== undefined || g.p !== undefined);
};

/**
 * The judge's answer for act `k` on the save `text`: `{ ok: true, set }`, the set checked against the act, with the
 * gold it moved (`own`, coin and paper), a journey's minutes (`hm`) and a boot's `report`, or `{ ok: false, why }`.
 * The body is built around the save's text, so a large save is not escaped a second time.
 * @param {any} env @param {string} id @param {string} k @param {unknown} a @param {string} text
 * @returns {Promise<{ ok: true, set: Record<string, unknown>, own?: { c?: number, p?: number }, hm?: number, report?: Record<string, number>, pc?: import('../../src/net/realm/craftBook.js').CraftPieces } | { ok: false, why: string }>}
 */
export async function askJudge(env, id, k, a, text) {
  if (!judgeOn(env)) return { ok: false, why: 'judge' };
  const body = `{"id":${JSON.stringify(id)},"k":${JSON.stringify(k)},"a":${JSON.stringify(a ?? {})},"save":${text}}`;
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body,
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    if (!out || typeof out !== 'object') return { ok: false, why: 'judge' };
    if (out.ok !== true) return { ok: false, why: typeof out.why === 'string' && out.why ? out.why.slice(0, WHY_MAX) : 'judge' };
    const set = actSetOf(k, out.set);
    // a gold answer or a journey's minutes outside their bounds are no answer: the judge is not believed at all
    if (!set || (out.own !== undefined && !goldAnswerOk(out.own)) || (out.hm !== undefined && !minutesOk(out.hm)))
      return { ok: false, why: 'judge' };
    // a craft's pieces as the judge moved them, and only an act's that moves pieces (craftBook.js)
    if (out.pc !== undefined && !(piecesAnswered(k) && craftAnswerOk(out.pc))) return { ok: false, why: 'judge' };
    const pc = out.pc !== undefined ? { pc: out.pc } : {};
    const report = out.report && typeof out.report === 'object' && !Array.isArray(out.report) ? { report: out.report } : {};
    const hm = out.hm !== undefined ? { hm: out.hm } : {};
    // a court's act answers its record and its trial (homeLaw.js), or it is no answer
    const court = lawKind(k) ? lawAnswerOf(out) : null;
    if (lawKind(k) && !court) return { ok: false, why: 'judge' };
    return { ok: true, set, ...(out.own ? { own: { ...(out.own.c ? { c: out.own.c } : {}), ...(out.own.p ? { p: out.own.p } : {}) } } : {}), ...hm, ...report, ...pc, ...court };
  } catch {
    return { ok: false, why: 'judge' };
  }
}

/** A journey's minutes as a judge may answer them. @param {unknown} v */
const minutesOk = (v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0 && /** @type {number} */ (v) <= JOURNEY_MINUTES_MOST;

/** A page's act frame the home takes: within its kind's bound, numbered, a known act with arguments of the right
 *  shape, and the page's mark when it carries one. @param {string} raw @param {any} m */
export const actFrameOk = (raw, m) =>
  raw.length <= actFrameMax(m?.k) && Number.isSafeInteger(m?.n) && (m.m === undefined || (typeof m.m === 'string' && ACT_MARK_RE.test(m.m))) && actValid(m);

/** The acts whose roll the home seeds: the judge rolls a session on the seed, never on anything the page sends. */
const SEEDED = Object.freeze(['train', 'lesson', 'summon', 'donate', 'rentRoom', 'arrest', 'plea']);
/** The service acts whose seed counts their own kept asks, by their count in `rewardBook` (serviceActs.js BOOK_COUNT). */
const BOOK_SEEDED = Object.freeze({ summon: 's', donate: 'd', rentRoom: 'r' });
/** Act `k`'s count in the book `book` (the save's `rewardBook`), 0 for none. @param {string} k @param {any} book */
export const bookCountOf = (k, book) => {
  const c = Object.hasOwn(BOOK_SEEDED, k) ? book?.n?.[BOOK_SEEDED[/** @type {keyof typeof BOOK_SEEDED} */ (k)]] : 0;
  return Number.isSafeInteger(c) && c >= 0 ? c : 0;
};
/** @type {{ raw: string, key: Promise<CryptoKey> } | null} the key last imported */
let seedKey = null;

/**
 * Act `k`'s arguments `a` with the home's seed for a session: a keyed hash of the character and the sessions it was
 * judged, so no page knows a roll ahead or rolls it again, and each session rolls anew, as DFU's do. The key is the
 * vault's, kept apart by the hash's own words. Other acts keep their arguments.
 * @param {any} env @param {string} id @param {string} k @param {any} a @param {number} ts
 */
export async function seededArgs(env, id, k, a, ts) {
  if (!SEEDED.includes(k)) return a ?? {};
  const raw = String(env?.VAULT_KEY ?? '');
  if (seedKey?.raw !== raw) {
    const usage = /** @type {KeyUsage[]} */ (['sign']);
    seedKey = { raw, key: crypto.subtle.importKey('raw', new TextEncoder().encode(raw), { name: 'HMAC', hash: 'SHA-256' }, false, usage) };
  }
  const sig = await crypto.subtle.sign('HMAC', await seedKey.key, new TextEncoder().encode(`session:${k}:${id}:${ts}`));
  const r = Array.from(new Uint8Array(sig), (b) => b.toString(16).padStart(2, '0')).join('');
  return { ...(a ?? {}), r };
}

/** A craft's seed: 32 bytes the home draws, in hex (actKinds.js sessionSeed). */
const craftSeed = () => Array.from(crypto.getRandomValues(new Uint8Array(32)), (b) => b.toString(16).padStart(2, '0')).join('');
/** A new ship's number: the wall clock's ms in thousands and a draw within the ms (fleet.js mints `Date.now() * 1000 + n`). */
const shipNumberNow = () => Date.now() * 1000 + Math.floor(Math.random() * 1000);

/**
 * Act `k`'s arguments as the judge reads them: the page's, with the home's word where only the home may speak. A raise
 * carries the uses the held clock refused (`o`), a session its mentor's level (`u`) and seed, a borrow the held minutes
 * (`m`) and sky (`c`), a room the held minutes (`h`), a placed act its seat (`at`), a journey the hub's free ride (`rp`),
 * a spell made at a station the plain price (`f` 1). Each paid service rolls anew on its count in `rewardBook`.
 * @param {any} env @param {string} id @param {string} k @param {any} a
 * @param {{ ts: number, owed?: number[] | null, mentor?: number, minutes?: number, sky?: number, at?: string | null, book?: any, rode?: boolean, law?: any, share?: number }} home
 */
export async function actArgs(env, id, k, a, { ts, owed = null, mentor = 0, minutes = 0, sky = 0, at = null, book = null, rode = false, law = null, share = 0 }) {
  const own = { ...(a ?? {}) };
  delete own.at;
  if (typeof at === 'string') own.at = at;
  // the court's words are the home's law book's, and each court rolls on its own count (homeLaw.js)
  const courts = lawArgs(k, own, law);
  if (lawKind(k)) return seededArgs(env, id, k, own, courts);
  if (k === 'borrow') {
    own.m = minutes;
    own.c = sky;
  }
  if (k === 'rentRoom') own.h = minutes;
  // a wagon rider rides free on the hub's word alone (journeyRide.js), never the page's
  if (k === 'journey') {
    delete own.rp;
    if (rode) own.rp = 1;
  }
  if (k === 'raise') {
    delete own.o;
    if (owed) own.o = owed;
  }
  if (k === 'train' || k === 'lesson') {
    delete own.u;
    if (mentor > 0) own.u = mentor;
  }
  // a ship bought gets her number from the home, as Come Sail Away mints one, never the page's
  if (k === 'shipyardBuy' || k === 'admiraltyCarrack') own.u = shipNumberNow();
  // a craft rolls on a seed the home draws for it alone, so no page knows its roll ahead or rolls it again
  if (craftKind(k)) own.r = craftSeed();
  // an enchant's share and minute are the home's: the account service's Enchanting and the save's sky
  if (k === 'enchant') enchantArgs(own, share, sky);
  // a spell made at a station, which has no seat, costs the plain price: no hall's chapter stands there to read
  if (k === 'spellMake' && typeof at !== 'string') {
    own.f = 1;
    delete own.g;
  }
  return seededArgs(env, id, k, own, Object.hasOwn(BOOK_SEEDED, k) ? bookCountOf(k, book) : ts);
}

/** One home's acts in the last minute: whether one more may run now. */
export class ActGate {
  constructor(max = ACTS_PER_MINUTE, windowMs = 60_000) {
    this.max = max;
    this.windowMs = windowMs;
    /** @type {number[]} */
    this.times = [];
  }
  /** Takes one act's room at `now`, or answers false when the minute holds `max` already. */
  take(now = Date.now()) {
    while (this.times.length && this.times[0] <= now - this.windowMs) this.times.shift();
    if (this.times.length >= this.max) return false;
    this.times.push(now);
    return true;
  }
}
