// @ts-check
// The home's way to a character's own top speeds (src/net/realm/stepLaw.js): the judge on the game server restores
// the save as a seat's record is and runs the game's speed formulas on it, so what the character wears, the effects
// on it and its sky count. It goes by the judge's door and key (homeActs.js), and changes nothing. The judge answers
// where a place room stands on the map by the same door (src/net/realm/leapLaw.js).
import { JUDGE_KEY_HEADER, JUDGE_PATH, JUDGE_WAIT_MS } from '../../src/net/realm/actKinds.js';
import { PACE_KIND, paceOk } from '../../src/net/realm/stepLaw.js';
import { PLACE_KIND, leapPixelOk } from '../../src/net/realm/leapLaw.js';
import { judgeOn } from './homeActs.js';

/**
 * The pace of the character whose save is `text` and whose sky is `firm` (the tree packed, as the vault hands it), or
 * null when the judge cannot be reached or did not answer one. The body is built around the save's text, so a large
 * save is not escaped a second time.
 * @param {any} env @param {string} id @param {string} text @param {string | null} [firm]
 * @returns {Promise<{ foot: number, ride: number, jump?: number } | null>}
 */
export async function askPace(env, id, text, firm = null) {
  if (!judgeOn(env)) return null;
  const sky = firm ? `"firm":${JSON.stringify(firm)},` : '';
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body: `{"id":${JSON.stringify(id)},"k":${JSON.stringify(PACE_KIND)},${sky}"save":${text}}`,
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    return out?.ok === true && paceOk(out) ? { foot: out.foot, ride: out.ride, ...(out.jump !== undefined ? { jump: out.jump } : {}) } : null;
  } catch {
    return null;
  }
}

/** The most place rooms whose pixel the relay keeps: the map never moves, so each is asked once. */
const PLACES_MAX = 4096;
/** @type {Map<string, [number, number] | null>} each place room's map pixel as the judge answered it, null for none */
const placed = new Map();
/**
 * The map pixel the place room `room` stands at (a town, a building or a dungeon keyed by its map id), from the
 * judge's files, or null where it places none or cannot be reached. An answer is kept; a judge that did not answer is
 * asked again. @param {any} env @param {string} room @returns {Promise<[number, number] | null>}
 */
export async function askPlace(env, room) {
  if (placed.has(room)) return placed.get(room) ?? null;
  if (!judgeOn(env)) return null;
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body: JSON.stringify({ k: PLACE_KIND, room }),
    signal: AbortSignal.timeout(JUDGE_WAIT_MS),
  };
  try {
    const svc = env.JUDGE;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://judge${JUDGE_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${JUDGE_PATH}`, init);
    const out = await res.json().catch(() => null);
    if (!res.ok || !out || (out.ok !== true && out.why !== 'place')) return null;
    const at = out.ok === true && leapPixelOk(out.at) ? /** @type {[number, number]} */ ([out.at[0], out.at[1]]) : null;
    if (placed.size >= PLACES_MAX) placed.clear();
    placed.set(room, at);
    return at;
  } catch {
    return null;
  }
}
/** For the tests: no place kept. */
export const _placesForgotten = () => placed.clear();
/** The pixel the relay already holds for place room `room`, null where it places none, undefined where never asked:
 *  read without an ask (homeMetrics.js). @param {string} room @returns {[number, number] | null | undefined} */
export const placeKnown = (room) => placed.get(room);
