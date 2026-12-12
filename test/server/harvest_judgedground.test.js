// A harvest's map pixel as the game server's judge reads it (server-account/src/pixelGround.js): the account service
// asks the judge bound as JUDGE, refuses a claim that differs from its reading, and works the pixel as the judge read
// it. With no judge, or one that does not answer, the ground is worked at its least worth. No harvest leaves a witness.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { veins, nodeKey } from '../../src/net/nodeLaw.js';
import { xpForRank } from '../../src/net/professionLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { PIXEL_GROUND_KIND, GROUND_UNREAD } from '../../src/net/realm/groundLaw.js';
import { JUDGE_PATH } from '../../src/net/realm/actKinds.js';
import { judgedGround, forgetJudgedGround } from '../../server-account/src/pixelGround.js';
import { fakeJudge, judgeBound, JUDGE_KEY } from '../fakeJudge.mjs';

const WAYREST = 23;
const GLENUMBRA = 59;
const MINER_RANK = 55;
const NOW = utcDay(T0) * 86_400 + 4 * 3600;
const PIXEL = { x: 300, y: 200 };
const MOUNTAIN_WAYREST = { climate: CLIMATES.Mountain, region: WAYREST, jungle: false };
/** The vein harvested: PIXEL's sixth holds Mithril on read Mountain ground and Iron on ground no one read. */
const TELLING_SLOT = 5;

/**
 * The service with `judge` bound (none when null) and a miner of Mining 55, who may work Mithril. The isolate's kept
 * readings are emptied first, as each test binds its own judge.
 * @param {any} judge
 */
async function stand(judge) {
  forgetJudgedGround();
  const service = await standService({ PROFESSIONS_OPEN: 'on', ...(judge ? judgeBound(judge) : {}) });
  const raw = service.env.DB._raw;
  const miner = await service.seated('Miner');
  raw.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'mining', ?, NULL, NULL, ?)")
    .run(miner.id, miner.character, xpForRank(MINER_RANK), NOW);
  return { service, raw, miner };
}

/**
 * A harvest of PIXEL's telling vein under `claim`, the vein as it stands on ground the judge read when `judged`.
 * @param {{ service: any, miner: any }} rig @param {{ climate: number, region: number }} claim @param {string} rid
 * @param {boolean} [judged]
 */
async function harvest({ service, miner }, claim, rid, judged = false) {
  const day = utcDay(NOW);
  const vein = veins({ ...PIXEL, day, climate: claim.climate, region: claim.region, confirmed: judged })[TELLING_SLOT];
  const body = {
    character: miner.character, node: nodeKey({ kind: 'vein', ...PIXEL, day, slot: vein.slot }), kind: 'ore',
    climate: claim.climate, region: claim.region, act: { glints: 0, clean: false }, at: NOW - 2, rid,
  };
  return { vein, answer: await service.call('/v1/prof/harvest', body, miner.secret) };
}

/** Runs `body` with the clock at NOW. @param {() => Promise<void>} body */
async function atNow(body) {
  const realNow = Date.now;
  Date.now = () => NOW * 1000;
  try {
    await body();
  } finally {
    Date.now = realNow;
  }
}

test("a claim the judge reads the same is taken, the judge is asked at its path, with its key, for the vein's pixel, and the harvest leaves no witness", () => atNow(async () => {
  const judge = fakeJudge(MOUNTAIN_WAYREST);
  const rig = await stand(judge);
  const { vein, answer } = await harvest(rig, MOUNTAIN_WAYREST, 'jg-000001', true);
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  assert.equal(answer.body.material, vein.material);
  assert.deepEqual(judge.asked, [{ path: JUDGE_PATH, key: JUDGE_KEY, body: { k: PIXEL_GROUND_KIND, px: PIXEL.x, py: PIXEL.y } }]);
  assert.equal(rig.raw.prepare('SELECT COUNT(*) AS n FROM world_witness').get().n, 0, 'no witness row');
}));

test("a claim that differs from the judge's reading is refused", () => atNow(async () => {
  const rig = await stand(fakeJudge(MOUNTAIN_WAYREST));
  const { answer } = await harvest(rig, { climate: CLIMATES.Mountain, region: GLENUMBRA }, 'jg-000002');
  assert.deepEqual([answer.status, answer.body], [409, { error: 'prof-pixel' }]);
}));

test('with the judge down, unable to read the pixel or not bound, any claim is taken and its ground worked at its least worth', () => atNow(async () => {
  const judges = [fakeJudge(MOUNTAIN_WAYREST, { down: true }), fakeJudge(MOUNTAIN_WAYREST, { answer: { ok: false, why: GROUND_UNREAD } }), null];
  for (const [index, judge] of judges.entries()) {
    for (const claim of [MOUNTAIN_WAYREST, { climate: CLIMATES.Mountain, region: GLENUMBRA }]) {
      const rig = await stand(judge);
      const { vein, answer } = await harvest(rig, claim, `jg-00001${index}`);
      assert.equal(answer.status, 200, JSON.stringify(answer.body));
      assert.equal(answer.body.material, vein.material, "the vein of ground no one read");
    }
  }
}));

test("an isolate keeps the judge's reading of a pixel, keeps no malformed answer, and asks nothing without its key", async () => {
  forgetJudgedGround();
  const judge = fakeJudge(MOUNTAIN_WAYREST);
  const env = { JUDGE: judge, GS_JUDGE_KEY: JUDGE_KEY };
  assert.deepEqual(await judgedGround(env, 410, 200), MOUNTAIN_WAYREST);
  assert.deepEqual(await judgedGround(env, 410, 200), MOUNTAIN_WAYREST);
  assert.equal(judge.asked.length, 1, 'asked once for the pixel');
  const malformed = fakeJudge(MOUNTAIN_WAYREST, { answer: { ok: true, climate: 'Mountain', region: WAYREST, jungle: false } });
  const malformedEnv = { JUDGE: malformed, GS_JUDGE_KEY: JUDGE_KEY };
  assert.equal(await judgedGround(malformedEnv, 411, 200), null);
  assert.equal(await judgedGround(malformedEnv, 411, 200), null);
  assert.equal(malformed.asked.length, 2, 'a malformed answer is not kept');
  const keyless = fakeJudge(MOUNTAIN_WAYREST);
  assert.equal(await judgedGround({ JUDGE: keyless }, 412, 200), null);
  assert.equal(keyless.asked.length, 0);
  forgetJudgedGround();
});
