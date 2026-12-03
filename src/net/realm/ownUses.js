// @ts-check
// How a character's home takes a batch of skill uses into its owned copy (ownedFields.js applyOwn). Each seat and each
// relay room paces a striker's swings on its own, so the home paces them all again: one bank of HOME_SWING_BANK
// credits a character, refilled at one a SWING_PAIR_FLOOR_S on each batch's send time (`m`, held to the home's clock).
// A seat's batch draws its swings (`sw`), and its swing skills shrink to what the bank gave. A relay batch draws one a
// credit and drops the rest. The relay weighs nothing, so the home weighs each credit as the page's skillUseGain does:
// whole below 100, and past 100 by its target's level against the copy's value and mastery, on the copy's own spam
// counter and fractions. Pure: the relay holds it.
import { skillUseGain } from '../../systems/skills.js';
import { challengeTier } from '../../systems/skillSoftcap.js';
import { drawSwingCredits, HOME_SWING_BANK, SWING_PAIR_FLOOR_S, SWING_SKILLS } from '../refereeUses.js';

const SWING_IDS = new Set(/** @type {number[]} */ (Object.values(SWING_SKILLS)));
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const finite = (/** @type {unknown} */ v) => typeof v === 'number' && Number.isFinite(v);

/**
 * The copy's own tallies, made whole when it has none: the swing bank, the spam counter and the fractions.
 * @param {any} own @returns {{ swing: { n: number, at: number }, spam: Record<string, any>, frac: number[] }}
 */
export function ownTallyOf(own) {
  const t = own.tally;
  if (
    record(t) &&
    record(t.swing) &&
    finite(t.swing.n) &&
    finite(t.swing.at) &&
    record(t.spam) &&
    Array.isArray(t.frac)
  )
    return t;
  return (own.tally = { swing: { n: HOME_SWING_BANK, at: 0 }, spam: {}, frac: [] });
}

/**
 * One use of `skill` a relay credit on a target of level `lv` earns, at `m`: skillUseGain on the copy's value and
 * mastery, the target's challenge, and the copy's spam counter and fractions.
 * @param {any} own @param {ReturnType<typeof ownTallyOf>} t @param {number} skill @param {number} lv @param {number} m
 */
function weighed(own, t, skill, lv, m) {
  const view = {
    skills: own.skills.val,
    masteredSkills: own.skills.ma ?? [],
    _online: true,
    _skillChallenge: { tier: challengeTier({ level: lv }), at: m },
    _skillSpam: t.spam,
    skillUseFrac: t.frac,
  };
  return skillUseGain(view, skill, 1, false, m);
}

/**
 * The uses one valid use event (ownedFields.js ownEventValid) adds to the copy `own`, drawn from its bank and weighed.
 * An event with no send time adds its counts as they come. `nowMs` is the home's clock.
 * @param {any} own @param {any} ev @param {number} nowMs
 * @returns {Record<string, number>}
 */
export function ownUsesOf(own, ev, nowMs) {
  if (!Number.isSafeInteger(ev.m)) return { ...ev.u };
  const m = Math.min(ev.m, nowMs);
  const t = ownTallyOf(own);
  /** @type {Record<string, number>} */
  const u = {};
  if (Array.isArray(ev.c) || Array.isArray(ev.x)) {
    const got = Array.isArray(ev.c)
      ? drawSwingCredits(t.swing, m, ev.c.length, SWING_PAIR_FLOOR_S, HOME_SWING_BANK)
      : 0;
    for (const [s, lv] of (ev.c ?? []).slice(0, got))
      for (const skill of s >= 0 ? [s, SWING_SKILLS.CriticalStrike] : [SWING_SKILLS.CriticalStrike]) {
        const n = weighed(own, t, skill, lv, m);
        if (n > 0) u[skill] = (u[skill] ?? 0) + n;
      }
    // a cast's, a dodge's and a backstab's credits, each paced by the relay at its own rule (refereeCredit.js)
    for (const [skill, lv] of ev.x ?? []) {
      const n = weighed(own, t, skill, lv, m);
      if (n > 0) u[skill] = (u[skill] ?? 0) + n;
    }
    return u;
  }
  const sw = Number.isSafeInteger(ev.sw) ? ev.sw : 0;
  const got = sw > 0 ? drawSwingCredits(t.swing, m, sw, SWING_PAIR_FLOOR_S, HOME_SWING_BANK) : 0;
  for (const [s, n] of Object.entries(ev.u)) {
    const k = got < sw && SWING_IDS.has(Number(s)) ? Math.floor((n * got) / sw) : n;
    if (k > 0) u[s] = k;
  }
  return u;
}
