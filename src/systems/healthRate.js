// @ts-check
// A limit on how much of a player's health one cause may move in any one second: what foes' thorns take
// (foeThorns.js) and what a player's life steal gives (lifeSteal.js). A share of each blow with no limit pays a build
// of few great blows its whole health at once, and a build of many quick blows as much a little later. Counted by the
// second, both pay alike.

/** How long health moved counts against the limit (milliseconds). */
const LIMIT_WINDOW_MS = 1000;

/**
 * A limit of `share` of a player's maximum health a window, each holder counted apart.
 * @param {{ share: number, windowMs?: number }} law `windowMs` how long health moved counts, a second unless it is said
 * @returns {HealthRate}
 */
export function createHealthRate({ share, windowMs = LIMIT_WINDOW_MS }) {
  /** What moved for each holder within the last window. @type {WeakMap<object, { at: number, moved: number }[]>} */
  const recentOf = new WeakMap();
  /** @type {HealthRate['most']} */
  const most = (maxHealth) => Math.max(1, Math.floor((maxHealth ?? 0) * share));
  return {
    most,
    take(holder, amount, nowMs, maxHealth = holder?.maxHealth) {
      const recent = (recentOf.get(holder) ?? []).filter(({ at }) => nowMs - at < windowMs);
      const spent = recent.reduce((total, entry) => total + entry.moved, 0);
      const allowed = Math.max(0, Math.min(amount, most(maxHealth) - spent));
      recentOf.set(holder, allowed > 0 ? [...recent, { at: nowMs, moved: allowed }] : recent);
      return allowed;
    },
  };
}

/**
 * @typedef {object} HealthRate
 * @property {(maxHealth: number | null | undefined) => number} most the most health it lets through in one window, for a
 *   player of that maximum health: at least a point, so a low level still feels it
 * @property {(holder: any, amount: number, nowMs: number, maxHealth?: number) => number} take how much of `amount` it
 *   lets through to `holder` now, counted against it. `maxHealth` is the holder's own unless it is said
 */
