// @ts-check
// A stand-in for the game server's judge, bound to the account service as JUDGE: it reads each map pixel's ground as
// a test says, so a harvest's ground is the judge's reading without the game's files (server-account/src/pixelGround.js).
import { JUDGE_KEY_HEADER } from '../src/net/realm/actKinds.js';
import { GROUND_UNREAD } from '../src/net/realm/groundLaw.js';

/** The judge's key the stand-in is bound with. */
export const JUDGE_KEY = 'k'.repeat(40);

/** @typedef {{ climate: number, region: number | null, jungle: boolean }} PixelGround */

/**
 * A judge that reads every pixel as `ground`, or each pixel as `ground(x, y)` gives it (null: a pixel it cannot read).
 * It answers `answer` instead when one is given, and throws when `down`. `asked` keeps the path, key and body of each
 * request.
 * @param {PixelGround | ((x: number, y: number) => PixelGround | null)} ground
 * @param {{ answer?: object | null, down?: boolean }} [how]
 */
export function fakeJudge(ground, { answer = null, down = false } = {}) {
  /** @type {Array<{ path: string, key: string | null, body: any }>} */
  const asked = [];
  const groundAt = typeof ground === 'function' ? ground : () => ground;
  return {
    asked,
    fetch: async (/** @type {Request} */ request) => {
      const body = await request.json();
      asked.push({ path: new URL(request.url).pathname, key: request.headers.get(JUDGE_KEY_HEADER), body });
      if (down) throw new Error('the judge is down');
      if (answer) return Response.json(answer);
      const read = groundAt(body.px, body.py);
      return Response.json(read ? { ok: true, ...read } : { ok: false, why: GROUND_UNREAD });
    },
  };
}

/**
 * The service settings that bind `judge` with its key.
 * @param {ReturnType<typeof fakeJudge>} judge
 */
export const judgeBound = (judge) => ({ JUDGE: judge, GS_JUDGE_KEY: JUDGE_KEY });
