// @ts-check
// The pace of the skills the server holds (saveOwners.js SERVER_SKILL_SLOTS): the page's practice of them, a count that
// never falls (`practice`), reaches the home at a checkpoint, and the home takes the rise since its last take as far as
// each skill's own timer allows on the held clock (heldClock.js) since the last checkpoint. A pace is the rule's timer,
// not a budget: an honest page that does the thing the whole time reaches it, and nothing honest passes it. Time no
// claim spent goes at the next checkpoint, so none is saved up. The game server's uses of a skill spend the same pace.
// Pure: the home (server/src/characterHome.js) and the tests run it.

/** Skill ids (skills.js SKILLS, pinned by test). */
const JUMPING = 3;
const STEALTH = 16;
const SWIMMING = 17;
const CLIMBING = 18;
const RUNNING = 21;

/**
 * Real milliseconds each use of a paced skill takes at the least: the run's quarter second (PlayerEntity.cs:309-320),
 * the swim's and the Stealth check's game minute (12 game minutes a real minute), the climb's slip check (5 x 0.0549 s,
 * climbing.js, rounded down) and a flat jump's air time (skillUses.js JUMP_FLOOR_S). A steady climb checks each 0.82 s,
 * so a page at the climb's pace earns about three times a steady climber: the slip's timer is the one the home can read.
 */
export const PACE_MS = Object.freeze({
  [JUMPING]: 450,
  [STEALTH]: 5000,
  [SWIMMING]: 5000,
  [CLIMBING]: 274,
  [RUNNING]: 250,
});
/** The skills paced, in the order a claim takes them: the body's states first, then the run, then Stealth. */
export const PACED = Object.freeze([CLIMBING, SWIMMING, JUMPING, RUNNING, STEALTH]);
/** The skills the game server counts in a room it serves (game-server/src/seatEvents.js, seatSenses.js). */
export const SERVED_COUNTS = Object.freeze([JUMPING, STEALTH, SWIMMING, RUNNING]);
/** Of those, the motion it counts only in a batch it replays: one sent free is the page's (gsShadowHost.js). */
export const FREE_COUNTS = Object.freeze([JUMPING, SWIMMING, RUNNING]);
/** The jumps a body banks (skillUses.js JUMP_CREDIT_BANK, pinned by test): two quick jumps after a rest both count. */
const JUMP_BANK_MS = 2 * PACE_MS[JUMPING];
/** The uses a motion skill past 100 banks (skillSoftcap.js MOVE_CREDIT_CAP, pinned by test). */
const MOVE_BANK = 2;
/** A pupil's uses below 100 (mentorMode.js MENTOR_PUPIL_TALLY, pinned by test). */
export const PUPIL_FACTOR = 1.2;

/** The Stealth spam counter past 100 (skillSoftcap.js): its half-life, its free burst, and its decay a check. */
const SPAM_HALF_LIFE_MS = 60_000;
const SPAM_FREE = 6;
const DECAY = 0.5 ** (PACE_MS[STEALTH] / SPAM_HALF_LIFE_MS);
/** Checks the counter is run for one by one; past them it holds its steady weight. */
const LAW_STEPS = 256;
const SKILL_PASS = 100;

/**
 * The pace's state, kept in the held clock: the practice counts taken (`seen`), the held ms of the last checkpoint
 * (`pt`), the milliseconds of body time spent in each lane, and the Stealth counter past 100 (`sv` at held ms `sa`, `sw`
 * the weight carried). The run's lane (`r`) and the jump's (`j`) each share the body's (`b`, the swim and the climb)
 * with the clock: a body swims, climbs or runs one at a time, and a run may jump. Stealth (`s`) runs beside them all.
 * @typedef {{ seen: Record<string, number>, pt: number, r: number, b: number, j: number, s: number, sv: number,
 *   sa: number, sw: number }} Practice
 */

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const lane = (/** @type {unknown} */ v) => Number.isFinite(v) && /** @type {number} */ (v) >= 0;
const LANES = /** @type {const} */ (['r', 'b', 'j', 's', 'sa']);

/** A pace started at held ms `t`, with no room before it. @param {number} [t] @returns {Practice} */
export const newPractice = (t = 0) => ({ seen: {}, pt: t, r: t, b: 0, j: t, s: t, sv: 0, sa: t, sw: 0 });

/** `v` as a pace's state, a fresh copy, or null when it is none. @param {unknown} v @returns {Practice | null} */
export function practiceOf(v) {
  if (!record(v)) return null;
  const o = /** @type {Record<string, any>} */ (v);
  if (!LANES.every((k) => lane(o[k]))) return null;
  if (!(Number.isFinite(o.sv) && o.sv >= 0) || !(Number.isFinite(o.sw) && o.sw <= SPAM_FREE)) return null;
  if (!record(o.seen) || !(o.pt === undefined || count(o.pt))) return null;
  const seen = Object.entries(o.seen).filter(([s, n]) => PACED.includes(Number(s)) && count(n));
  // a state from before the checkpoint's mark has spent no time past its lanes
  const pt = o.pt ?? Math.ceil(Math.max(o.r + o.b, o.j + o.b, o.s));
  return { seen: Object.fromEntries(seen), pt, r: o.r, b: o.b, j: o.j, s: o.s, sv: o.sv, sa: o.sa, sw: o.sw };
}

/** The page's practice counts by slot, each a whole count; anything else counts none. @param {unknown} v */
export function practiceCounts(v) {
  /** @type {Record<string, number>} */
  const out = {};
  if (!record(v)) return out;
  for (const [s, n] of Object.entries(/** @type {Record<string, unknown>} */ (v)))
    if (PACED.includes(Number(s)) && count(n)) out[s] = /** @type {number} */ (n);
  return out;
}

/** Whether skill `i` weighs its uses past 100 on the save (`skills`, `mastered`). */
const past = (/** @type {any} */ sheet, /** @type {number} */ i) =>
  Number(sheet?.skills?.[i]) >= SKILL_PASS && (sheet?.mastered ?? []).includes(i);

/** Real ms one use of skill `i` takes: a pupil's below 100 take its factor less. */
const paceOf = (/** @type {any} */ sheet, /** @type {number} */ i, /** @type {boolean} */ pupil) =>
  PACE_MS[/** @type {keyof typeof PACE_MS} */ (i)] / (pupil && !past(sheet, i) ? PUPIL_FACTOR : 1);

/** The uses skill `i` banks: the jump's two, two for a motion skill past 100, none for Stealth (its law's burst). */
const bankOf = (/** @type {any} */ sheet, /** @type {number} */ i) =>
  i === JUMPING
    ? JUMP_BANK_MS
    : i !== STEALTH && past(sheet, i)
      ? MOVE_BANK * PACE_MS[/** @type {keyof typeof PACE_MS} */ (i)]
      : 0;

/**
 * `p` with the time before its last checkpoint that no lane spent given up: each lane starts there at the latest, and
 * the Stealth counter at its free burst before it. @param {Practice} p
 */
function floored(p) {
  const t = p.pt;
  p.r = Math.max(p.r, t - p.b);
  p.j = Math.max(p.j, t - p.b);
  p.s = Math.max(p.s, t);
  const from = t - SPAM_FREE * PACE_MS[STEALTH];
  if (p.sa < from) {
    const k = Math.floor((from - p.sa) / PACE_MS[STEALTH]);
    p.sv *= DECAY ** k;
    p.sa += k * PACE_MS[STEALTH];
    p.sw = Math.min(p.sw, 0);
  }
}

/** Body time skill `i` may still spend on held ms `t`. @param {Practice} p @param {number} i @param {number} t */
function room(p, i, t) {
  if (i === RUNNING) return t - p.r - p.b;
  if (i === JUMPING) return t - p.j - p.b;
  if (i === STEALTH) return t - p.s;
  return t - Math.max(p.r, p.j) - p.b;
}

/** `ms` spent from skill `i`'s lane. @param {Practice} p @param {number} i @param {number} ms */
function spend(p, i, ms) {
  if (i === RUNNING) p.r += ms;
  else if (i === JUMPING) p.j += ms;
  else if (i === STEALTH) p.s += ms;
  else p.b += ms;
}

/**
 * The weight the spam counter gives past 100 to a Stealth check at each pace slot from `sa` to `t` (skillSoftcap.js
 * spamWeight): the free burst of 6, then about 4 uses a minute. A check at every slot gives the most.
 * @param {Practice} p @param {number} t @returns {{ w: number, v: number, at: number }}
 */
export function stealthLaw(p, t) {
  const n = Math.max(0, Math.floor((t - p.sa) / PACE_MS[STEALTH]));
  let v = p.sv;
  let w = 0;
  const steps = Math.min(n, LAW_STEPS);
  for (let k = 0; k < steps; k++) {
    v = v * DECAY + 1;
    w += v <= SPAM_FREE ? 1 : SPAM_FREE / v;
  }
  if (n > steps) {
    v = 1 / (1 - DECAY);
    w += (n - steps) * SPAM_FREE * (1 - DECAY);
  }
  return { w, v, at: p.sa + n * PACE_MS[STEALTH] };
}

/**
 * `p` after the game server's uses `u` (slot -> count) went into the save on held ms `t`: each spends its lane, and past
 * 100 a Stealth use spends the counter's weight too. Two lanes the server filled at once, as a run in water, hold no
 * more than the time held, so one lane's overlap starves no other. A pace not yet started starts at `t`.
 * @param {Practice | null} p @param {Record<string, number>} u @param {any} sheet the save's skills and masteries
 * @param {number} t @param {{ pupil?: boolean }} [o] @returns {Practice | null}
 */
export function practiceSpent(p, u, sheet, t, { pupil = false } = {}) {
  const paced = Object.entries(u).filter(([s, n]) => PACED.includes(Number(s)) && count(n) && n > 0);
  if (!paced.length) return p;
  const out = p ? { ...p, seen: { ...p.seen } } : newPractice(t);
  floored(out);
  for (const [s, n] of paced) {
    const i = Number(s);
    spend(out, i, n * paceOf(sheet, i, pupil));
    if (i === STEALTH && past(sheet, i)) out.sw -= n;
  }
  const most = Math.max(t, out.pt);
  out.b = Math.min(out.b, most);
  out.r = Math.min(out.r, most - out.b);
  out.j = Math.min(out.j, most - out.b);
  out.s = Math.min(out.s, most);
  return out;
}

/**
 * A checkpoint's claim on held ms `t`: the rise of each practice count since the last taken, taken as far as its pace
 * allows since the last checkpoint, and a skill's own bank. The rest stays the page's to claim at a later checkpoint,
 * where it needs time of its own. A pupil's skills below 100 go at its factor (`pupil`). Answers the state after,
 * marked at `t`, and the uses taken by slot. @param {Practice | null} p @param {unknown} counts the page's `practice`
 * @param {number} t @param {any} sheet @param {{ pupil?: boolean }} [o]
 * @returns {{ p: Practice, take: Record<string, number> }}
 */
export function practiceClaim(p, counts, t, sheet, { pupil = false } = {}) {
  /** @type {Record<string, number>} */
  const take = {};
  const said = practiceCounts(counts);
  const out = p ? { ...p, seen: { ...p.seen } } : newPractice(t);
  floored(out);
  for (const i of PACED) {
    const rise = (said[i] ?? 0) - (out.seen[i] ?? 0);
    if (!(rise > 0)) continue;
    const per = paceOf(sheet, i, pupil);
    let n = Math.min(rise, Math.max(0, Math.floor((room(out, i, t) + bankOf(sheet, i)) / per)));
    if (i === STEALTH && past(sheet, i)) {
      const law = stealthLaw(out, t);
      n = Math.min(n, Math.max(0, Math.floor(law.w + out.sw)));
      out.sw = Math.min(SPAM_FREE, law.w + out.sw - n);
      out.sv = law.v;
      out.sa = law.at;
    }
    if (n <= 0) continue;
    out.seen[i] = (out.seen[i] ?? 0) + n;
    spend(out, i, n * per);
    take[i] = n;
  }
  out.pt = Math.max(out.pt, t);
  return { p: out, take };
}

/**
 * `p` with `ms` of held time a restart could not count given back as room: each lane and the last checkpoint's mark
 * stand that much earlier, never before 0. @param {Practice} p @param {number} ms @returns {Practice}
 */
export function practiceLost(p, ms) {
  const back = (/** @type {number} */ v) => Math.max(0, v - ms);
  return { ...p, seen: { ...p.seen }, pt: back(p.pt), r: back(p.r), j: back(p.j), s: back(p.s), sa: back(p.sa) };
}

/**
 * `p` after a judged act reset the uses of `slots` on held ms `t` (a raise, a mastery): each such skill's lane is spent
 * up to `t`, so a claim of it held back past the act counts only the time after it. The run spends the body's time, a
 * jump keeps its bank, and Stealth gives up the counter's weight carried. `p` itself when no slot is paced.
 * @param {Practice | null} p @param {readonly (number | string)[]} slots @param {number} t @returns {Practice | null}
 */
export function practiceRaised(p, slots, t) {
  const paced = PACED.filter((i) => slots.some((s) => Number(s) === i));
  if (!paced.length) return p;
  const out = p ? { ...p, seen: { ...p.seen } } : newPractice(t);
  for (const i of paced) {
    if (i === RUNNING) out.r = Math.max(out.r, t - out.b);
    else if (i === JUMPING) out.j = Math.max(out.j, t - out.b);
    else if (i === STEALTH) {
      out.s = Math.max(out.s, t);
      const n = Math.max(0, Math.floor((t - out.sa) / PACE_MS[STEALTH]));
      out.sv *= DECAY ** n;
      out.sa += n * PACE_MS[STEALTH];
      out.sw = Math.min(out.sw, 0);
    } else out.b = Math.max(out.b, t - Math.max(out.r, out.j));
  }
  return out;
}
