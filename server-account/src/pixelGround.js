// @ts-check
// The account service's question to the game server's judge: what ground a map pixel stands on (groundLaw.js). The
// service holds no map, so it asks the judge through the JUDGE binding, with the judge's key. A pixel's ground does
// not change while the realm runs, so each isolate keeps the answers it was given. A service with no judge bound, or
// a judge that does not answer in time, gets null: the harvest then reads the ground as it did before it asked.
import { JUDGE_KEY_HEADER, JUDGE_PATH } from '../../src/net/realm/actKinds.js';
import { groundRequest, groundAnswerOf } from '../../src/net/realm/groundLaw.js';
import { pixelKey } from '../../src/net/nodeLaw.js';

/** @typedef {import('../../src/net/realm/groundLaw.js').PixelGround} PixelGround */

/** How long a harvest waits for the judge's reading, milliseconds: past it the harvest goes on without one. */
const GROUND_WAIT_MS = 2_000;
/** How many pixels' answers an isolate keeps; the store is emptied when it fills, as a pixel is cheap to ask again. */
const GROUND_KEPT_MOST = 8_192;

/** The answers this isolate was given, by pixel key. @type {Map<string, PixelGround>} */
const keptGround = new Map();

/**
 * Whether this service can ask the judge: the JUDGE binding and the judge's key are both set.
 * @param {any} env
 */
const groundJudgeBound = (env) =>
  typeof env?.JUDGE?.fetch === 'function' && typeof env?.GS_JUDGE_KEY === 'string' && env.GS_JUDGE_KEY.length > 0;

/**
 * The judge's reading of the ground at map pixel (x, y), or null when no judge is bound, it does not answer in time,
 * or it cannot read that pixel.
 * @param {any} env
 * @param {number} x @param {number} y
 * @returns {Promise<PixelGround | null>}
 */
export async function judgedGround(env, x, y) {
  if (!groundJudgeBound(env)) return null;
  const key = pixelKey(x, y);
  const kept = keptGround.get(key);
  if (kept) return kept;
  try {
    const request = new Request(`https://judge${JUDGE_PATH}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
      body: JSON.stringify(groundRequest(x, y)),
      signal: AbortSignal.timeout(GROUND_WAIT_MS),
    });
    const response = await env.JUDGE.fetch(request);
    const ground = response.ok ? groundAnswerOf(await response.json().catch(() => null)) : null;
    if (ground) keepGround(key, ground);
    return ground;
  } catch {
    return null;
  }
}

/** Keeps one pixel's answer, emptying the store first when it is full. @param {string} key @param {PixelGround} ground */
function keepGround(key, ground) {
  if (keptGround.size >= GROUND_KEPT_MOST) keptGround.clear();
  keptGround.set(key, ground);
}

/** Empties this isolate's kept answers, for a test that binds a different judge. */
export function forgetJudgedGround() {
  keptGround.clear();
}
