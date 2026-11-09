// @ts-check
// What a realm character's home did to its save and tells the page: a change, numbered so that the page applies each
// one once and in order. Uses the game server saw (`u`) go in by the tally's own rule; an act's or a checkpoint's shift
// (`d`) goes in as it is. Pure: the home (server/src/characterHome.js), the page (systems/realmHome.js) and the tests
// run it, so the page and the server place a change alike.

/** DFU's clamp on a skill's uses (skills.js tallySkill, pinned by test). */
export const USES_CLAMP = 20_000;
/** Where a skill that may pass 100 starts to, and where it stops (skillSoftcap.js, pinned by test). */
export const SKILL_PASS = 100;
export const SKILL_TOP = 200;
/** A save's skill slots (ownedFields.js OWN_SKILL_SLOTS). */
const SLOTS = 35;
/** The most one change moves a slot by. */
export const CHANGE_MOST = 1_000_000;
/**
 * The most changes a home keeps told and unheard. Past it the oldest go: a page that missed one is told so, and its
 * next checkpoint puts its values right.
 */
export const TOLD_MAX = 64;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const slotOk = (/** @type {string} */ s) => /^\d{1,2}$/.test(s) && Number(s) < SLOTS;
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const num = (/** @type {unknown} */ v) => (typeof v === 'number' && Number.isFinite(v) ? v : 0);

/** Uses by slot, each a count past 0. @param {unknown} u */
export const usesValid = (u) =>
  record(u) &&
  Object.entries(/** @type {Record<string, unknown>} */ (u)).every(
    ([s, n]) => slotOk(s) && whole(n) && /** @type {number} */ (n) > 0 && /** @type {number} */ (n) <= CHANGE_MOST,
  );
/** Shifts by slot, each a whole number but 0. @param {unknown} d */
export const shiftsValid = (d) =>
  record(d) &&
  Object.entries(/** @type {Record<string, unknown>} */ (d)).every(
    ([s, n]) => slotOk(s) && Number.isSafeInteger(n) && n !== 0 && Math.abs(/** @type {number} */ (n)) <= CHANGE_MOST,
  );

/** Whether `ch` is a told change: its number, and uses or shifts. @param {any} ch */
export function changeValid(ch) {
  if (!record(ch) || !whole(ch.n) || ch.n < 1) return false;
  if (ch.u === undefined && ch.d === undefined) return false;
  return (ch.u === undefined || usesValid(ch.u)) && (ch.d === undefined || shiftsValid(ch.d));
}

/**
 * A skill's uses after `n` more, by the tally's own branch (skills.js tallySkill): past 100, for a skill that may pass
 * it, no clamp and nothing at 200; otherwise DFU's clamp, at 100 too.
 * @param {number} have @param {number} n @param {number} value @param {boolean} mayPass
 */
export function usesAfter(have, n, value, mayPass) {
  if (value >= SKILL_PASS && mayPass) return value >= SKILL_TOP ? have : have + n;
  return Math.min(have + n, USES_CLAMP);
}

/**
 * Change `ch` placed in `target` in place: a save or a live character, which name their skills alike. Online a
 * mastered skill may pass 100 (masterSkills.js). `only` keeps it to those slots. Answers what could not be placed:
 * uses at 200 or the clamp, a shift that would go below 0.
 * @param {any} target @param {{ u?: Record<string, number>, d?: Record<string, number> }} ch @param {readonly number[] | null} [only]
 */
export function placeChange(target, ch, only = null) {
  /** @type {{ u: Record<string, number>, d: Record<string, number> }} */
  const rest = { u: {}, d: {} };
  if (!record(target) || !record(ch)) return rest;
  const uses = Array.isArray(target.skillUses) ? target.skillUses : (target.skillUses = []);
  const skills = Array.isArray(target.skills) ? target.skills : [];
  const mastered = Array.isArray(target.masteredSkills) ? target.masteredSkills : [];
  const slot = (/** @type {string} */ s) => {
    const i = Number(s);
    if (only && !only.includes(i)) return -1;
    while (uses.length <= i) uses.push(0);
    return i;
  };
  if (usesValid(ch.u))
    for (const [s, n] of Object.entries(/** @type {Record<string, number>} */ (ch.u))) {
      const i = slot(s);
      if (i < 0) continue;
      const have = num(uses[i]);
      uses[i] = usesAfter(have, n, num(skills[i]), mastered.includes(i));
      if (uses[i] - have < n) rest.u[s] = n - (uses[i] - have);
    }
  if (shiftsValid(ch.d))
    for (const [s, n] of Object.entries(/** @type {Record<string, number>} */ (ch.d))) {
      const i = slot(s);
      if (i < 0) continue;
      const have = num(uses[i]);
      uses[i] = Math.max(0, have + n);
      if (uses[i] - have !== n) rest.d[s] = n - (uses[i] - have);
    }
  return rest;
}

/** `save` with change `ch` placed, a fresh copy, and what could not be placed. @param {any} save @param {any} ch @param {readonly number[] | null} [only] */
export function applyChange(save, ch, only = null) {
  const out = { ...(record(save) ? save : {}), skillUses: Array.isArray(save?.skillUses) ? [...save.skillUses] : [] };
  return { save: out, rest: placeChange(out, ch, only) };
}

/**
 * Whether uses weighed at `w` (`[value, mastered 0|1]`, ownSeats.js useMarksValid) go into a skill the save holds at
 * `value`, mastered or not. Below 100 a use counts whole at any value, so two values below it weigh alike. From 100 the
 * weight reads the value and the mastery, so both must be the save's. A use with no mark goes in only below 100.
 * @param {number} value @param {boolean} mastered @param {unknown} w
 */
export function weighedAlike(value, mastered, w) {
  if (!Array.isArray(w)) return value < SKILL_PASS;
  const [v, m] = w;
  if (value < SKILL_PASS && v < SKILL_PASS) return true;
  return v === value && (m === 1) === mastered;
}

/** The told changes after `ca`, the number the page last applied. @param {unknown} tl @param {number} ca */
export const changesAfter = (tl, ca) => (Array.isArray(tl) ? tl.filter((c) => changeValid(c) && c.n > ca) : []);

/** What `changes` move each slot by, uses and shifts together. @param {any[]} changes @returns {Record<string, number>} */
export function movedBy(changes) {
  /** @type {Record<string, number>} */
  const out = {};
  for (const c of changes)
    for (const part of [c.u, c.d])
      if (record(part)) for (const [s, n] of Object.entries(part)) out[s] = (out[s] ?? 0) + n;
  return out;
}

/** The told list as a save keeps it: valid changes, numbered up to `tn`, the last TOLD_MAX. @param {unknown} tl @param {number} tn */
export const toldOf = (tl, tn) =>
  Array.isArray(tl)
    ? tl
        .filter((c) => changeValid(c) && c.n <= tn)
        .slice(-TOLD_MAX)
        .map((c) => ({ ...c }))
    : [];
