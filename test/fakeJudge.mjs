// @ts-check
// A stand-in for the game server's judge, bound to the account service as JUDGE: it reads each map pixel's ground as
// a test says, so a harvest's ground is the judge's reading without the game's files (server-account/src/pixelGround.js).
// It reads a region's land and picks a day's Motherlode sites the same way, the sites by their own law over the land a
// test gives it (server-account/src/judgedLand.js, game-server/src/landJudge.js), and a dungeon's ground by its id.
import { JUDGE_KEY_HEADER } from '../src/net/realm/actKinds.js';
import { GROUND_UNREAD, PIXEL_GROUND_KIND, DUNGEON_GROUND_KIND, DUNGEON_UNKNOWN } from '../src/net/realm/groundLaw.js';
import { REGION_LAND_KIND, LODE_SITES_KIND } from '../src/net/realm/landLaw.js';
import { motherlodeSites } from '../src/net/motherlodeLaw.js';

/** The judge's key the stand-in is bound with. */
export const JUDGE_KEY = 'k'.repeat(40);

/** @typedef {{ climate: number, region: number | null, jungle: boolean }} PixelGround */
/** @typedef {ReadonlyMap<number, ReadonlyArray<{ x: number, y: number, climate: number }>>} LodeLand */

const UNREAD = Object.freeze({ ok: false, why: GROUND_UNREAD });
const NO_DUNGEON = Object.freeze({ ok: false, why: DUNGEON_UNKNOWN });

/**
 * The land a fixed ground stands for: its own region on its own climate, and every other region on none. A ground read
 * pixel by pixel stands for no land: the test says it.
 * @param {PixelGround | ((x: number, y: number) => PixelGround | null)} ground
 * @returns {(region: number) => number[] | null}
 */
const landOfGround = (ground) =>
  typeof ground === 'function' ? () => null : (region) => (region === ground.region ? [ground.climate] : []);

/**
 * A judge that reads every pixel as `ground`, or each pixel as `ground(x, y)` gives it (null: a pixel it cannot read).
 * A region's land is `land(region)` (null: land it cannot read), by default the land `ground` stands for, and a day's
 * Motherlode sites are picked over `lodeLand` (none given: land it cannot read), and a dungeon's ground is `dungeons(id)`
 * (null: an id that names no place; none given: every id). It answers `answer` instead when one is given, and throws when
 * `down`. `asked` keeps the path, key and body of each request.
 * @param {PixelGround | ((x: number, y: number) => PixelGround | null)} ground
 * @param {{ answer?: object | null, down?: boolean, land?: (region: number) => number[] | null, lodeLand?: LodeLand | null, dungeons?: (id: number) => { climate: number, region: number } | null }} [how]
 */
export function fakeJudge(ground, { answer = null, down = false, land = landOfGround(ground), lodeLand = null, dungeons = () => null } = {}) {
  /** @type {Array<{ path: string, key: string | null, body: any }>} */
  const asked = [];
  const groundAt = typeof ground === 'function' ? ground : () => ground;
  /** The stand-in's answer to one request's body. @param {any} body */
  const answerTo = (body) => {
    if (body?.k === REGION_LAND_KIND) {
      const climates = land(body.region);
      return climates ? { ok: true, climates } : UNREAD;
    }
    if (body?.k === LODE_SITES_KIND) {
      if (!lodeLand) return UNREAD;
      const sites = motherlodeSites(body.day, lodeLand).map(({ k, x, y, climate, region }) => ({ k, x, y, climate, region }));
      return { ok: true, sites };
    }
    if (body?.k === DUNGEON_GROUND_KIND) {
      const place = dungeons(body.id);
      return place ? { ok: true, ...place } : NO_DUNGEON;
    }
    if (body?.k !== PIXEL_GROUND_KIND) return { ok: false, why: 'shape' };
    const read = groundAt(body.px, body.py);
    return read ? { ok: true, ...read } : UNREAD;
  };
  return {
    asked,
    fetch: async (/** @type {Request} */ request) => {
      const body = await request.json();
      asked.push({ path: new URL(request.url).pathname, key: request.headers.get(JUDGE_KEY_HEADER), body });
      if (down) throw new Error('the judge is down');
      return Response.json(answer ?? answerTo(body));
    },
  };
}

/**
 * The service settings that bind `judge` with its key.
 * @param {ReturnType<typeof fakeJudge>} judge
 */
export const judgeBound = (judge) => ({ JUDGE: judge, GS_JUDGE_KEY: JUDGE_KEY });

/**
 * A judge that reads no pixel's ground and each region's land as `byRegion` names it, every other region none: a writ
 * board's land, with every harvest left to the service's own reading.
 * @param {Readonly<Record<number, number[]>>} byRegion
 */
export const landJudge = (byRegion) => fakeJudge(() => null, { land: (region) => byRegion[region] ?? [] });

/**
 * A judge that reads every dungeon id as `place(id)` gives it (null: an id that names no place), and no pixel's ground.
 * @param {(id: number) => { climate: number, region: number } | null} place
 */
export const dungeonJudge = (place) => fakeJudge(() => null, { dungeons: place });
