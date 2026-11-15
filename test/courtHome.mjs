// A home that holds the legal standing (`ownMode` `law:server`), with the real judge on the game's files, its character
// sat in a town: the court's acts asked as a page asks them, and the game server's crimes handed in as its feed hands
// them (server/src/homeLaw.js). The home's state and sockets are fakes (test/homeHarness.mjs).
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../game-server/src/actVerdict.js';
import { playerEntity } from '../src/characters/playerEntity.js';
import { snapshotPlayer } from '../src/systems/save/save.js';
import { claimModeNow } from '../server/src/characterHome.js';
import { standHome } from './homeHarness.mjs';
import { actPlaceOf } from '../src/systems/actPlace.js';
import { heldOf } from '../src/net/realm/heldClock.js';

const ARENA2 = process.env.ARENA2_PATH;
export const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** @type {any} */
let judgeCtx = null;
/** Gothway Garrison's town, and a building in it. */
export const TOWN = 'town:m233992630';
export const HALL = `interior:m233992630.${266 + 3 * 0x1000000}`;
const P = '8899aabbccddeeff';
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** Gothway's region, once the judge has read the game's files the places are read from. */
export async function courtRegion() {
  judgeCtx ??= await judgeSetup({ arena2: /** @type {string} */ (ARENA2) });
  return /** @type {any} */ (actPlaceOf({ at: TOWN })).regionIndex;
}
/** A character whose every skill stands at `v`, with `gold` in its purse and a clean name. */
export const sheetOf = (/** @type {number} */ v, gold = 1000) =>
  Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), {
    goldPieces: gold, items: [], skills: Array.from({ length: 35 }, () => v), guildMemberships: { mortal: {}, vampire: {} }, legalRep: {},
  });

/** A home under `mode`, with the real judge, its character sat in Gothway's street. `onGift` hears each gift the judge
 *  gave beside an answer, as its game server is handed them (actJudge.js onGift). */
export async function courtHome(/** @type {string | undefined} */ mode, sheet = sheetOf(40), claims = 'on', onGift = (/** @type {any} */ _g) => {}) {
  judgeCtx ??= await judgeSetup({ arena2: /** @type {string} */ (ARENA2) });
  const A = await standHome(claims, snapshotPlayer(sheet));
  if (mode) A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  /** @type {any[]} the gifts the judge gave beside its answers */
  const gifts = [];
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      const out = judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx);
      if (out.body?.ok && out.gift) {
        gifts.push(out.gift);
        onGift(out.gift);
      }
      return Response.json(out.body);
    },
  };
  await A.home._seat(TOWN, true);
  let n = 0;
  let s = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a = {}) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { i: (0xc0de0000 + n).toString(16).padStart(16, '0'), ...a } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  /** Crimes the game server saw, handed in as its feed hands them: `{ c, w }` events. @param {any[]} evs */
  const told = async (evs) => A.home._events(P, evs.map((ev) => ({ ...ev, s: ++s, ci: A.a.character, k: 'crime' })));
  const crime = (/** @type {number} */ c, w = false) => told([{ c, ...(w ? { w: 1 } : {}) }]);
  const region = /** @type {any} */ (actPlaceOf({ at: TOWN })).regionIndex;
  const rep = () => A.kept().legalRep?.[region] ?? 0;
  const minutes = () => heldOf(A.home.held.heldClock)?.minutes ?? 0;
  return { ...A, ask, crime, told, gifts, region, rep, minutes };
}
