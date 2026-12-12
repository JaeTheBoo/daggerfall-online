// @ts-check
// The account service's question to the game server's judge: what ground a map pixel stands on (groundLaw.js). The
// service holds no map, so it asks the judge (judgeAsk.js). A pixel's ground does not change while the realm runs, so
// each isolate keeps the answers it was given. A service with no judge bound, or a judge that does not answer in
// time, gets null: the harvest then reads the ground as it did before it asked.
import { askJudge } from './judgeAsk.js';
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
 * The judge's reading of the ground at map pixel (x, y), or null when no judge is bound, it does not answer in time,
 * or it cannot read that pixel.
 * @param {any} env
 * @param {number} x @param {number} y
 * @returns {Promise<PixelGround | null>}
 */
export async function judgedGround(env, x, y) {
  const key = pixelKey(x, y);
  const kept = keptGround.get(key);
  if (kept) return kept;
  const ground = groundAnswerOf(await askJudge(env, groundRequest(x, y), GROUND_WAIT_MS));
  if (ground) keepGround(key, ground);
  return ground;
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
