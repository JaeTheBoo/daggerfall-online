// @ts-check
// What a level's points may buy: the attribute spinners' rules (DFU StatsRollout) and the spread a level-up act sends.
// Pure and free of the UI, so the screens and the server's judge read one copy.
import { STAT_KEYS_ORDER, MAX_STAT_VALUE } from './statMods.js';
import { t } from './textManager.js';

export { MAX_STAT_VALUE };

/** A spin up: refused at MAX_STAT_VALUE (100) or with an empty pool. @param {number} working @param {number} pool */
export function statUp(working, pool) {
  if (working === MAX_STAT_VALUE || pool === 0) return { working, pool };
  return { working: working + 1, pool: pool - 1 };
}
/** A spin down: refused at the rolled value, and the point goes back to the pool. @param {number} working @param {number} rolled @param {number} pool */
export function statDown(working, rolled, pool) {
  if (working === rolled || working === 0) return { working, pool }; // minWorkingValue 0 is the freeEdit floor
  return { working: working - 1, pool: pool + 1 };
}

/**
 * DaggerfallStats.IsAllMax (:85-97): all eight at the ceiling. It is the escape in CheckIfDoneLeveling
 * (DaggerfallCharacterSheetWindow.cs:437-443): at 100 everywhere `statUp` refuses every press, so the pool can never
 * reach zero, and only this term lets the sheet close. Every level-up screen reads it from here.
 * @param {Record<string, number> | null | undefined} stats
 */
export const allStatsMax = (stats) => STAT_KEYS_ORDER.every((k) => (stats?.[k] ?? 0) >= MAX_STAT_VALUE);

/** The points a screen moved, as an act sends them: working less base, in STAT_KEYS_ORDER. @param {any} base @param {any} working */
export const spreadOf = (base, working) => STAT_KEYS_ORDER.map((k) => (working?.[k] ?? 0) - (base?.[k] ?? 0));

/** `s` added to `stats`, in place. @param {Record<string, number>} stats @param {number[]} s */
export function addSpread(stats, s) {
  STAT_KEYS_ORDER.forEach((k, i) => {
    stats[k] = (stats[k] ?? 0) + s[i];
  });
  return stats;
}

/**
 * The headless spend (chargen.js spendPoolLowest's policy) as a spread: each point to the lowest attribute in
 * STAT_KEYS_ORDER, never past 100. What is left when every attribute is at 100 is not spent.
 * @param {any} stats @param {number} pool
 */
export function lowestSpread(stats, pool) {
  const now = STAT_KEYS_ORDER.map((k) => stats?.[k] ?? 0);
  const s = now.map(() => 0);
  for (let p = pool; p > 0; p--) {
    let low = -1;
    for (let i = 0; i < now.length; i++) {
      if (now[i] + s[i] >= MAX_STAT_VALUE) continue;
      if (low < 0 || now[i] + s[i] < now[low] + s[low]) low = i;
    }
    if (low < 0) break;
    s[low] += 1;
  }
  return s;
}

/**
 * Why spending `s` on `stats` from a pool of `pool` breaks the screens' rules, or null when it does not. Each number is
 * whole and 0 or more, no point goes on an attribute past 100, and the sum is the pool, or less only when every
 * attribute ends at 100 (the screens' close takes nothing else).
 * @param {any} stats @param {unknown} s @param {number} pool @returns {string | null}
 */
export function spreadRefusal(stats, s, pool) {
  if (!Array.isArray(s) || s.length !== STAT_KEYS_ORDER.length || !s.every((n) => Number.isSafeInteger(n) && n >= 0)) {
    return t('levelup.refuse.spread', 'Those points do not add up.');
  }
  let sum = 0,
    full = true;
  for (let i = 0; i < STAT_KEYS_ORDER.length; i++) {
    const now = stats?.[STAT_KEYS_ORDER[i]] ?? 0;
    if (s[i] > 0 && now + s[i] > MAX_STAT_VALUE) return t('levelup.refuse.max', 'No attribute can go past 100.');
    sum += s[i];
    if (now + s[i] < MAX_STAT_VALUE) full = false;
  }
  if (sum > pool) return t('levelup.refuse.pool', 'You have {pool, number} points to spend.', { pool });
  if (sum < pool && !full) return t('levelup.refuse.unspent', 'Spend all your points first.');
  return null;
}
