// @ts-check
// A loiter told to the character's home (server/src/homeLoiter.js): the whole hours a loiter passed, so the home's
// held clock counts them for a raise's wait and a training session's. With no home nothing is told: the page's own clock is the
// only one. The home's answer tells its waits anew, which the page counts down (heldWaits.js).

/** @type {{ loiter: (hours: number) => Promise<any> } | null} the home's session */
let home = null;

/** The home's session a loiter is told through, or null for none. @param {any} session */
export function setLoiterHome(session) {
  home = session && typeof session.loiter === 'function' ? session : null;
}

/** `session` has left: no loiter is told through it. @param {any} session */
export function loiterLeft(session) {
  if (home === session) home = null;
}

/**
 * A loiter of `hours` just ended on the page: its whole hours are told to the home. Answers the home's answer, or
 * null where there is no home or no whole hour passed. @param {number} hours
 */
export async function loiterDone(hours) {
  const h = home;
  const n = Math.floor(Number(hours) || 0);
  if (!h || n < 1) return null;
  try {
    return await h.loiter(n);
  } catch {
    return null;
  }
}
