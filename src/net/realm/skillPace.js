// @ts-check
// The pace of the 30 skills the page tallies itself, measured: what a pace on each skill's own timer would take from
// the page's practice at a checkpoint (practiceDoor.js counts every slot), and what it would hold back. Nothing is
// cut: the home logs it under `ownMode` `skills:measure` and keeps the page's word. A skill whose use has no timer in
// honest play (a talk window opened again, a trade confirmed, a foe met) gets no pace, only its count. The five motion
// skills keep their own pace (practicePace.js). Pure: the home (server/src/homeSkillPace.js) and the tests run it.
import { PACED, PUPIL_FACTOR } from './practicePace.js';
import { SWING_SKILLS, SWING_PAIR_FLOOR_S, HOME_SWING_BANK, CAST_CREDIT_FLOOR_S } from '../refereeUses.js';

/** The skill slots, the six schools and the uses one cast tallies of a school at most (skills.js SKILLS, spellMaker.js
 *  effects a spell, pinned by test). */
export const SKILL_SLOTS = 35;
export const SCHOOL_SKILLS = Object.freeze([22, 23, 24, 25, 26, 27]);
export const SCHOOL_USES_A_CAST = 3;
const MS = 1000;
/**
 * Real ms each use of a timed skill takes at the least: a blow a pair's flurry (refereeUses.js SWING_PAIR_FLOOR_S, as
 * the homes pace a referee's swings), CriticalStrike riding each, and the bow too, under its reload's floor
 * (weaponStates.js bowReloadSeconds); a school a third of a cast (CAST_CREDIT_FLOOR_S), a cast holding three effects.
 */
export const SKILL_PACE_MS = Object.freeze({
  ...Object.fromEntries(Object.values(SWING_SKILLS).map((skill) => [skill, SWING_PAIR_FLOOR_S * MS])),
  ...Object.fromEntries(SCHOOL_SKILLS.map((school) => [school, (CAST_CREDIT_FLOOR_S * MS) / SCHOOL_USES_A_CAST])),
});
/** The uses a timed skill banks: the home's swing bank (refereeUses.js HOME_SWING_BANK), past a Volley's six. */
export const SKILL_PACE_BANK = HOME_SWING_BANK;
/** The timed skills, in slot order. */
export const SKILL_TIMED = Object.freeze(
  Object.keys(SKILL_PACE_MS)
    .map(Number)
    .sort((a, b) => a - b),
);
/** The skills the page tallies itself that no timer bounds: only their counts are logged. */
export const SKILL_UNTIMED = Object.freeze(
  Array.from({ length: SKILL_SLOTS }, (_, i) => i).filter((i) => !PACED.includes(i) && !SKILL_TIMED.includes(i)),
);

/**
 * The measure's state, kept in the held clock (`sp`): the practice counts seen (`seen`), the held ms of the last
 * checkpoint (`pt`), and for each timed skill the held ms its lane has spent up to (`at`).
 * @typedef {{ seen: Record<string, number>, pt: number, at: Record<string, number> }} SkillPace
 */

const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const measured = (/** @type {number} */ i) => SKILL_TIMED.includes(i) || SKILL_UNTIMED.includes(i);

/**
 * Whole counts of `value` by slot, for the measured skills alone; anything else is dropped.
 * @param {unknown} value
 * @returns {Record<string, number>}
 */
function countsOf(value) {
  /** @type {Record<string, number>} */
  const out = {};
  if (!record(value)) return out;
  for (const [slot, n] of Object.entries(/** @type {Record<string, unknown>} */ (value)))
    if (measured(Number(slot)) && count(n)) out[slot] = /** @type {number} */ (n);
  return out;
}

/**
 * `value` as a measure's state, a fresh copy, or null when it is none.
 * @param {unknown} value
 * @returns {SkillPace | null}
 */
export function skillPaceOf(value) {
  if (!record(value)) return null;
  const state = /** @type {Record<string, unknown>} */ (value);
  if (!record(state.seen) || !record(state.at) || !(Number.isFinite(state.pt) && /** @type {number} */ (state.pt) >= 0))
    return null;
  /** @type {Record<string, number>} */
  const at = {};
  for (const [slot, ms] of Object.entries(/** @type {Record<string, unknown>} */ (state.at)))
    if (SKILL_TIMED.includes(Number(slot)) && Number.isFinite(ms) && /** @type {number} */ (ms) >= 0)
      at[slot] = /** @type {number} */ (ms);
  return { seen: countsOf(state.seen), pt: /** @type {number} */ (state.pt), at };
}

/**
 * A checkpoint measured on held ms `now`: each measured skill's rise of the page's `practice` since the last seen. A
 * timed skill's lane has room for the time since the last checkpoint and its bank; the rise past it is what a pace
 * would hold back (`over`). The page's word stands, so the lane spends the whole rise, and a page past its pace stays
 * past it until its lane catches up. A pupil goes at its factor. A fresh state sees the counts and holds back none.
 * @param {SkillPace | null} state @param {unknown} practice @param {number} now @param {{ pupil?: boolean }} [options]
 * @returns {{ state: SkillPace, rise: Record<string, number>, over: Record<string, number> }}
 */
export function skillPaceMeasured(state, practice, now, { pupil = false } = {}) {
  const said = countsOf(practice);
  if (!state) return { state: { seen: said, pt: now, at: {} }, rise: {}, over: {} };
  const next = { seen: { ...state.seen }, pt: Math.max(state.pt, now), at: { ...state.at } };
  /** @type {Record<string, number>} */
  const rise = {};
  /** @type {Record<string, number>} */
  const over = {};
  for (const [slot, n] of Object.entries(said)) {
    const gained = n - (next.seen[slot] ?? 0);
    next.seen[slot] = n;
    if (!(gained > 0)) continue;
    rise[slot] = gained;
    const paceMs = SKILL_PACE_MS[/** @type {keyof typeof SKILL_PACE_MS} */ (Number(slot))];
    if (paceMs == null) continue;
    const perUseMs = paceMs / (pupil ? PUPIL_FACTOR : 1);
    const laneAt = Math.max(next.at[slot] ?? -Infinity, state.pt - SKILL_PACE_BANK * perUseMs);
    const room = Math.max(0, Math.floor((now - laneAt) / perUseMs + 1e-9));
    if (gained > room) over[slot] = gained - room;
    next.at[slot] = laneAt + gained * perUseMs;
  }
  return { state: next, rise, over };
}
