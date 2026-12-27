// @ts-check
// The held clock: game minutes the server vouches for, because only the home moves them. It runs while the home holds
// the character with a live socket (and the short wait for a reconnect), at the realm's pace, and each night the home
// accepts adds a night's sleep. A gate that reads it opens on time no page can claim. It rides the save as `held`: the
// marks of the last night and training, each producer's last sequence (`at`), the last change numbered (`tn`),
// the changes told and not yet held (`tl`, homeChange.js), the motion pace (`pr`, practicePace.js), the sessions judged
// (`ts`), which seed each roll, the uses a raise still owes (`ro`), passed on first, the money acts kept by id (`ma`), each
// run once, the crossing (`dx`), the fleet carried in (`fx`), station fees (`sv`), Profession Scrolls taken (`ps`), put-ins counted (`tk`), the last journey (`jv`), the claim, piece, leap, quest, proof, law and spoils books.
import { handPlacesOf } from './handPlace.js';
import { toldOf } from './homeChange.js';
import { claimBookOf } from './claimBook.js';
import { leapBookOf } from './leapLaw.js';
import { questBookOf } from './questBook.js';
import { spoilBookOf } from './spoilBookShape.js';
import { pieceBookOf } from './pieceBookShape.js';
import { proofBookOf } from './proofBook.js';
import { practiceOf } from './practicePace.js';
import { lawBookOf } from './lawBook.js';
import { claimsBootOf } from './claimSession.js';
import { skillPaceOf } from './skillPace.js';
import { RAID_KEY_RE } from '../raid/raidLaw.js';
import { takesKeptOf } from '../takeVoucher.js';
/** @typedef {import('./claimSession.js').ClaimsBoot} ClaimsBoot the claims mode the playing page booted under */

/** Held minutes for each real minute held: the realm's pace (wire.js ONLINE_MINUTES_PER_MS). */
export const HELD_MINUTES_PER_REAL_MINUTE = 12;
/** Real seconds for one held minute. */
const SECONDS_PER_MINUTE = 60 / HELD_MINUTES_PER_REAL_MINUTE;
/** What a night the home accepts adds: eight hours asleep (restAct.js NIGHT_MINUTES). */
export const HELD_NIGHT_MINUTES = 480;
/** Live seconds between two nights the home accepts: the rest arc's ten real minutes of play. */
export const HELD_NIGHT_SECONDS = 600;
/** Training needs this many held minutes since the last session (guildServiceActions.js TRAINING_COOLDOWN_MINUTES). */
export const HELD_TRAIN_MINUTES = 720;
/** What a training session spends after its mark: three hours (guildServiceActions.js TRAINING_HOURS). */
export const HELD_SESSION_MINUTES = 180;

/** The skills a save holds (skills.js SKILL_COUNT, pinned by test). */
const SKILL_COUNT = 35;
/** A producer's name as the home keys its sequence (gsEvLaw.js GS_EV_PRODUCER_RE), and the most it keeps. */
const PRODUCER_RE = /^[a-f0-9]{16}$/;
const PRODUCERS_MAX = 16;
/** A money act's id as the page mints it (actKinds.js ACT_ID_RE), and the most the clock keeps, the newest. */
const ACT_ID_RE = /^[0-9a-f]{16}$/;
export const KEPT_ACTS_MAX = 32;
/** A kept money act: its id, and the change it told, when it told one. @param {unknown} v */
const keptAct = (v) => {
  const e = /** @type {any} */ (v);
  return (
    !!e && typeof e === 'object' && ACT_ID_RE.test(e.i) && (e.c === undefined || (!!e.c && typeof e.c === 'object'))
  );
};
/** The station fees the clock keeps, the newest: each refunds once on the service's refusal of its work. */
export const STATION_KEPT_MAX = 16;
/** A station's fee kept: the act's id `i`, the work `w`, the station `f`, the coin `c` and paper `p` paid, and `r` 1 once
 *  refunded. @typedef {{ i: string, w: string, f: string, c?: number, p?: number, r?: 1 }} StationKept */
/** @param {unknown} v */
const stationKept = (v) => {
  const e = /** @type {any} */ (v);
  const paid = (/** @type {unknown} */ n) =>
    n === undefined || (Number.isSafeInteger(n) && /** @type {number} */ (n) > 0);
  return (
    !!e &&
    typeof e === 'object' &&
    ACT_ID_RE.test(e.i) &&
    ACT_ID_RE.test(e.w) &&
    typeof e.f === 'string' &&
    /^[a-z]{1,12}$/.test(e.f) &&
    paid(e.c) &&
    paid(e.p) &&
    (e.r === undefined || e.r === 1)
  );
};
/** The Profession Scrolls the clock keeps taken, the newest: each comes back once on the service's refusal of its read. */
export const SCROLL_KEPT_MAX = 16;
/** A Profession Scroll taken for a read: the act's id `i`, the read `w`, and `r` 1 once given back.
 *  @typedef {{ i: string, w: string, r?: 1 }} ScrollKept */
/** @param {unknown} v */
const scrollKept = (v) => {
  const e = /** @type {any} */ (v);
  return !!e && typeof e === 'object' && ACT_ID_RE.test(e.i) && ACT_ID_RE.test(e.w) && (e.r === undefined || e.r === 1);
};
/** The last journey the home kept, which a journey that never arrived asks back: the act's id `i`, the coin `c` and
 *  paper `p` it took, its minutes `m`, the seat `s` it was asked from, its time `t` in milliseconds, and `r` 1 once
 *  given back. @typedef {{ i: string, c?: number, p?: number, m: number, s: string, t: number, r?: 1 }} JourneyKept */
/** `v` as a kept journey, a fresh copy, or null. @param {unknown} v @returns {JourneyKept | null} */
const journeyKeptOf = (v) => {
  const e = /** @type {any} */ (v);
  const paid = (/** @type {unknown} */ n) =>
    n === undefined || (Number.isSafeInteger(n) && /** @type {number} */ (n) > 0);
  const ok =
    !!e &&
    typeof e === 'object' &&
    ACT_ID_RE.test(e.i) &&
    paid(e.c) &&
    paid(e.p) &&
    count(e.m) &&
    typeof e.s === 'string' &&
    e.s.length > 0 &&
    e.s.length <= 64 &&
    count(e.t) &&
    (e.r === undefined || e.r === 1);
  if (!ok) return null;
  return {
    i: e.i,
    ...(e.c ? { c: e.c } : {}),
    ...(e.p ? { p: e.p } : {}),
    m: e.m,
    s: e.s,
    t: e.t,
    ...(e.r === 1 ? { r: /** @type {1} */ (1) } : {}),
  };
};

/**
 * The held clock: `minutes` held, `seconds` held live, and marks null until first set (`train` reads `minutes`,
 * `night` reads `seconds`). `at`, `tn`, `tl`: the home's sequences; `pr` the pace; `ts` the sessions; `ro` the uses a
 * raise still owes; `ma` money acts; `dx` a crossing; `fx` fleet carried; `jv` last journey; `lo` last loiter.
 * @typedef {{ minutes: number, seconds: number, train: number | null, night: number | null, lo?: number,
 *   at?: Record<string, number>, tn?: number, tl?: any[], pr?: import('./practicePace.js').Practice, ts?: number,
 *   ro?: number[], ma?: { i: string, c?: any }[], dx?: 1, fx?: 1, sv?: StationKept[], ps?: ScrollKept[], tk?: import('../takeVoucher.js').TakeKept[], jv?: JourneyKept, cb?: import('./claimBook.js').ClaimBook, cm?: ClaimsBoot }} Held
 */

const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const mark = (/** @type {unknown} */ v, /** @type {number} */ most) =>
  v === null || (count(v) && /** @type {number} */ (v) <= most);

/** The raids a clock keeps the regard given of: the town cell tells a cleanse once, and a tell heard again gives none. */
export const RAIDS_HELD = 16;
/** A clock at its start: none held, no marks. @returns {Held} */
export const newHeld = () => ({ minutes: 0, seconds: 0, train: null, night: null });

/** `v` as a held clock, a fresh copy, or null when it is none. @param {unknown} v @returns {Held | null} */
export function heldOf(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const o = /** @type {Record<string, unknown>} */ (v);
  const { minutes, seconds } = o;
  const [train, night] = [o.train ?? null, o.night ?? null];
  if (!count(minutes) || !count(seconds)) return null;
  const m = /** @type {number} */ (minutes);
  const s = /** @type {number} */ (seconds);
  if (!mark(train, m) || !mark(night, s)) return null;
  return {
    minutes: m,
    seconds: s,
    train: /** @type {number | null} */ (train),
    night: /** @type {number | null} */ (night),
    ...(count(o.lo) && /** @type {number} */ (o.lo) <= s ? { lo: /** @type {number} */ (o.lo) } : {}),
    ...sequencesOf(o),
  };
}

/**
 * The home's sequences a clock carries, and its pace, each left out when it is none: one the home cannot read starts
 * again, and never makes the clock unreadable. @param {Record<string, unknown>} o
 */
function sequencesOf(o) {
  /** @type {{ at?: Record<string, number>, tn?: number, tl?: any[], pr?: import('./practicePace.js').Practice, ts?: number, ro?: number[], ma?: { i: string, c?: any }[], dx?: 1, fx?: 1, sv?: StationKept[], ps?: ScrollKept[], tk?: import('../takeVoucher.js').TakeKept[], jv?: JourneyKept, cb?: import('./claimBook.js').ClaimBook }} */
  const out = {};
  const cb = claimBookOf(o.cb);
  if (cb) out.cb = cb;
  const pb = pieceBookOf(o.pb);
  if (pb) /** @type {any} */ (out).pb = pb;
  const lp = leapBookOf(o.lp);
  if (lp) /** @type {any} */ (out).lp = lp;
  const qb = questBookOf(o.qb);
  if (qb) /** @type {any} */ (out).qb = qb;
  const sb = spoilBookOf(o.sb);
  if (sb) /** @type {any} */ (out).sb = sb;
  const pv = proofBookOf(o.pv);
  if (pv) /** @type {any} */ (out).pv = pv;
  // where the character put things down for others: a hand-over is given up only there (handPlace.js)
  const hw = handPlacesOf(o.hw);
  if (hw) /** @type {any} */ (out).hw = hw;
  // the crimes the server saw and the trial open, where it holds the legal standing (lawBook.js)
  const lb = lawBookOf(o.lb);
  if (lb) /** @type {any} */ (out).lb = lb;
  // the claims mode the playing page booted under, which the home judges it by (claimSession.js)
  const cm = claimsBootOf(o.cm);
  if (cm) /** @type {any} */ (out).cm = cm;
  // the measure of the page's own skills against their paces (skillPace.js)
  const sp = skillPaceOf(o.sp);
  if (sp) /** @type {any} */ (out).sp = sp;
  const ma = Array.isArray(o.ma) ? o.ma.filter(keptAct).slice(-KEPT_ACTS_MAX) : [];
  if (ma.length) out.ma = ma.map((/** @type {any} */ e) => ({ i: e.i, ...(e.c ? { c: { ...e.c } } : {}) }));
  const sv = Array.isArray(o.sv) ? o.sv.filter(stationKept).slice(-STATION_KEPT_MAX) : [];
  if (sv.length)
    out.sv = sv.map((/** @type {any} */ e) => ({
      i: e.i,
      w: e.w,
      f: e.f,
      ...(e.c ? { c: e.c } : {}),
      ...(e.p ? { p: e.p } : {}),
      ...(e.r === 1 ? { r: /** @type {1} */ (1) } : {}),
    }));
  const ps = Array.isArray(o.ps) ? o.ps.filter(scrollKept).slice(-SCROLL_KEPT_MAX) : [];
  if (ps.length)
    out.ps = ps.map((/** @type {any} */ e) => ({ i: e.i, w: e.w, ...(e.r === 1 ? { r: /** @type {1} */ (1) } : {}) }));
  // what each unanswered put-in into the Stores took out of the pack (server/src/packTakes.js)
  const tk = takesKeptOf(o.tk);
  if (tk.length) out.tk = tk;
  if (o.dx === 1) out.dx = 1;
  if (o.fx === 1) out.fx = 1;
  const jv = journeyKeptOf(o.jv);
  if (jv) out.jv = jv;
  const pr = practiceOf(o.pr);
  if (pr) out.pr = pr;
  if (count(o.ts) && /** @type {number} */ (o.ts) > 0) out.ts = /** @type {number} */ (o.ts);
  // the last of the account service's own regard lines the save took (server/src/homeRoll.js)
  if (count(o.rg) && /** @type {number} */ (o.rg) > 0) /** @type {any} */ (out).rg = /** @type {number} */ (o.rg);
  // the world's minute the held regard last drifted to (standingReps.js)
  if (count(o.sd) && /** @type {number} */ (o.sd) > 0) /** @type {any} */ (out).sd = /** @type {number} */ (o.sd);
  // the raids whose regard the home gave, so a cleanse told again gives none (server/src/raidRegard.js)
  const rd = Array.isArray(o.rd)
    ? o.rd.filter((k) => typeof k === 'string' && RAID_KEY_RE.test(k)).slice(-RAIDS_HELD)
    : [];
  if (rd.length) /** @type {any} */ (out).rd = rd;
  if (Array.isArray(o.ro) && o.ro.length === SKILL_COUNT && o.ro.every(count))
    out.ro = [.../** @type {number[]} */ (o.ro)];
  const at = o.at && typeof o.at === 'object' && !Array.isArray(o.at) ? Object.entries(o.at) : [];
  const kept = at.filter(([p, n]) => PRODUCER_RE.test(p) && count(n)).slice(0, PRODUCERS_MAX);
  if (kept.length) out.at = Object.fromEntries(kept);
  if (count(o.tn) && /** @type {number} */ (o.tn) > 0) {
    out.tn = /** @type {number} */ (o.tn);
    const tl = toldOf(o.tl, out.tn);
    if (tl.length) out.tl = tl;
  }
  return out;
}

/** `held` after `s` more live seconds: a held minute for each five. @param {Held} held @param {number} s @returns {Held} */
export function heldTicked(held, s) {
  if (!(Number.isSafeInteger(s) && s > 0)) return held;
  const seconds = held.seconds + s;
  const minutes =
    held.minutes + Math.floor(seconds / SECONDS_PER_MINUTE) - Math.floor(held.seconds / SECONDS_PER_MINUTE);
  return { ...held, seconds, minutes };
}

/** Whether the home may accept a night: none yet, or ten live minutes since the last. @param {Held} held */
export const nightHeldOpen = (held) => held.night == null || held.seconds - held.night >= HELD_NIGHT_SECONDS;

/** `held` after a night the home accepts: its mark, then eight hours asleep. @param {Held} held @returns {Held} */
export const heldNight = (held) => ({ ...held, night: held.seconds, minutes: held.minutes + HELD_NIGHT_MINUTES });

/**
 * `held` after a training session or a lesson, in DFU's order: the mark is stamped, then the session's three hours
 * pass, and the session is counted. So with a night between them, two sessions are ten real minutes apart.
 * @param {Held} held @returns {Held}
 */
export const heldTrained = (held) => ({
  ...held,
  train: held.minutes,
  minutes: held.minutes + HELD_SESSION_MINUTES,
  ts: (held.ts ?? 0) + 1,
});

/** The most hours one loiter passes (restSession.js loiterLimitHours), and the real seconds a loitered hour takes on
 *  the page (restSession.js LOITER_WAIT_PER_HOUR). */
export const HELD_LOITER_HOURS_MOST = 12;
export const HELD_LOITER_SECONDS_PER_HOUR = 1.25;
/** Whether `m` is a loiter a page tells: whole hours, one to the most. @param {any} m */
export const loiterFrameOk = (m) =>
  !!m &&
  typeof m === 'object' &&
  Number.isSafeInteger(m.h) &&
  m.h >= 1 &&
  m.h <= HELD_LOITER_HOURS_MOST &&
  (m.q === undefined || Number.isSafeInteger(m.q));
/** Whether live time enough has passed since the last loiter taken for one of `hours` to have run on a page: a
 *  loiter takes that long to play, so a page that plays one is never refused. @param {Held} held @param {number} hours */
export const loiterHeldOpen = (held, hours) =>
  held.lo == null || held.seconds - held.lo >= Math.max(0, Math.floor(hours * HELD_LOITER_SECONDS_PER_HOUR) - 1);
/** `held` after a loiter of `hours` the home took: the hours pass, so a training session's wait counts them, as DFU's
 *  own clock does. The night's wait is live time, which no loiter moves.
 *  @param {Held} held @param {number} hours @returns {Held} */
export function heldLoitered(held, hours) {
  const n = Math.max(0, Math.floor(hours) || 0) * 60;
  return { ...held, minutes: held.minutes + n, lo: held.seconds };
}

/** `held` after a journey the home kept: the trip's minutes pass, as they pass on the traveller's own clock. The
 *  training mark moves on with them, since a page names its own trip: the gate counts live time and nights alone.
 *  @param {Held} held @param {number} minutes @returns {Held} */
export function heldJourneyed(held, minutes) {
  const n = Math.max(0, Math.floor(minutes) || 0);
  return { ...held, minutes: held.minutes + n, train: held.train == null ? null : held.train + n };
}

/**
 * `held` with journey `i` kept as the last: the coin and paper `gold` took (the home's move), its `minutes`, the seat
 * it was asked from and the time `now`. @param {Held} held @param {string} i @param {{ c?: number, p?: number } | null} gold
 * @param {number} minutes @param {string} seat @param {number} now @returns {Held}
 */
export function heldJourneyKept(held, i, gold, minutes, seat, now) {
  const c = -(gold?.c ?? 0);
  const p = -(gold?.p ?? 0);
  const jv = journeyKeptOf({
    i,
    ...(c > 0 ? { c } : {}),
    ...(p > 0 ? { p } : {}),
    m: Math.max(0, Math.floor(minutes) || 0),
    s: seat,
    t: now,
  });
  const { jv: _was, ...out } = held;
  return jv ? { ...out, jv } : out;
}

/** `held` with its last journey given back: its minutes taken off the clock and off the mark heldJourneyed moved, and
 *  the journey marked given back. @param {Held} held @returns {Held} */
export function heldJourneyBack(held) {
  const j = held.jv;
  if (!j) return held;
  return {
    ...held,
    minutes: Math.max(0, held.minutes - j.m),
    train: held.train == null ? null : Math.max(0, held.train - j.m),
    jv: { ...j, r: 1 },
  };
}

/** `held` after a raise: the uses it owed are passed, so nothing is owed any more. A raise has no gate: online a rest
 *  raises whatever the uses have earned. @param {Held} held @returns {Held} */
export function heldRaised(held) {
  const { ro: _owed, ...out } = held;
  return out;
}

/** The acts each held gate holds: a guild's session and a quest's lesson share training's. */
export const HELD_GATES = Object.freeze({ train: 'train', lesson: 'train' });

/** The held gate act `k` waits on, or null for none. @param {string} k */
const gateOf = (k) => (Object.hasOwn(HELD_GATES, k) ? HELD_GATES[/** @type {keyof typeof HELD_GATES} */ (k)] : null);

/**
 * Whether act `k` may go on the held clock: an act with no gate always, a session twelve held hours after the last.
 * @param {Held} held @param {string} k
 */
export function heldGateOpen(held, k) {
  if (gateOf(k) !== 'train') return true;
  return held.train == null || held.minutes - held.train >= HELD_TRAIN_MINUTES;
}

/** `held` after act `k` the home kept: a raise passes what it owed, and a gated act stamps its mark.
 *  @param {Held} held @param {string} k @returns {Held} */
export function heldActed(held, k) {
  if (k === 'raise') return heldRaised(held);
  return gateOf(k) === 'train' ? heldTrained(held) : held;
}

/**
 * The real seconds of live play before each gate opens on the held clock, 0 for one open: a night after ten live
 * minutes, training after twelve held hours. A night accepted meanwhile opens training sooner.
 * @param {Held} held @returns {{ night: number, train: number }}
 */
export function heldWaits(held) {
  const minutesWait = (/** @type {number} */ need) =>
    need > 0 ? need * SECONDS_PER_MINUTE - (held.seconds % SECONDS_PER_MINUTE) : 0;
  return {
    night: held.night == null ? 0 : Math.max(0, HELD_NIGHT_SECONDS - (held.seconds - held.night)),
    train: held.train == null ? 0 : minutesWait(HELD_TRAIN_MINUTES - (held.minutes - held.train)),
  };
}
