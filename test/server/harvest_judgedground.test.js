// A harvest's map pixel as the game server's judge reads it (server-account/src/pixelGround.js): the account service
// asks the judge bound as JUDGE, refuses a claim that differs from its reading, and works the pixel as the judge read
// it, whatever the witnesses say. With no judge, or one that does not answer, the ground is worked at its least worth
// and the witnesses refuse a claim against their own reading.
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
const MINER_RANK = 30;
const WEEK_S = 7 * 86_400;
const NOW = utcDay(T0) * 86_400 + 4 * 3600;
const PIXEL = { x: 300, y: 200 };
const MOUNTAIN_WAYREST = { climate: CLIMATES.Mountain, region: WAYREST, jungle: false };

/**
 * The service with `judge` bound (none when null), a miner of Mining 30, and three week-old witnesses who confirmed
 * PIXEL as `witnessed` when one is given.
 * @param {any} judge @param {{ climate: number, region: number } | null} [witnessed]
 */
async function stand(judge, witnessed = null) {
  const service = await standService({ PROFESSIONS_OPEN: 'on', ...(judge ? judgeBound(judge) : {}) });
  const raw = service.env.DB._raw;
  const miner = await service.seated('Miner');
  raw.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'mining', ?, NULL, NULL, ?)")
    .run(miner.id, miner.character, xpForRank(MINER_RANK), NOW);
  if (witnessed) {
    const say = raw.prepare("INSERT INTO world_witness (kind, key, account, report, region, at) VALUES ('pixel', ?, ?, ?, ?, ?)");
    for (let i = 0; i < 3; i++) {
      raw.prepare("INSERT INTO players (id, guest_name, created_at, last_seen) VALUES (?, 'g', 1, 1)").run(`witness${i}`);
      say.run(`${PIXEL.x},${PIXEL.y}`, `witness${i}`, `${witnessed.climate},${witnessed.region}`, witnessed.region, NOW - WEEK_S + i);
    }
  }
  return { service, raw, miner };
}

/**
 * A harvest of PIXEL's first vein under `claim`, the vein as it stands on ground the judge read when `judged`.
 * @param {{ service: any, miner: any }} rig @param {{ climate: number, region: number }} claim @param {string} rid
 * @param {boolean} [judged]
 */
async function harvest({ service, miner }, claim, rid, judged = false) {
  const day = utcDay(NOW);
  const vein = veins({ ...PIXEL, day, climate: claim.climate, region: claim.region, confirmed: judged })[0];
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

test("a claim the judge reads the same is taken, and the judge is asked at its path, with its key, for the vein's pixel", () => atNow(async () => {
  const judge = fakeJudge(MOUNTAIN_WAYREST);
  const rig = await stand(judge);
  const { vein, answer } = await harvest(rig, MOUNTAIN_WAYREST, 'jg-000001', true);
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  assert.equal(answer.body.material, vein.material);
  assert.deepEqual(judge.asked, [{ path: JUDGE_PATH, key: JUDGE_KEY, body: { k: PIXEL_GROUND_KIND, px: PIXEL.x, py: PIXEL.y } }]);
}));

test("a claim that differs from the judge's reading is refused, even one the witnesses confirmed", () => atNow(async () => {
  const glenumbra = { climate: CLIMATES.Mountain, region: GLENUMBRA };
  for (const witnessed of [null, glenumbra]) {
    const rig = await stand(fakeJudge(MOUNTAIN_WAYREST), witnessed);
    const { answer } = await harvest(rig, glenumbra, 'jg-000002');
    assert.deepEqual([answer.status, answer.body], [409, { error: 'prof-pixel' }], witnessed ? 'witnessed' : 'unwitnessed');
  }
}));

test("witnessed ground that differs from the judge's reading no longer refuses an honest claim, and is worked as the judge read it", () => atNow(async () => {
  const rig = await stand(fakeJudge(MOUNTAIN_WAYREST), { climate: CLIMATES.Mountain, region: GLENUMBRA });
  const { vein, answer } = await harvest(rig, MOUNTAIN_WAYREST, 'jg-000003', true);
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  assert.equal(answer.body.material, vein.material, "the read vein's material");
}));

test('with the judge down, or unable to read the pixel, the ground is worked at its least worth and the witnesses refuse a claim against them', () => atNow(async () => {
  for (const judge of [fakeJudge(MOUNTAIN_WAYREST, { down: true }), fakeJudge(MOUNTAIN_WAYREST, { answer: { ok: false, why: GROUND_UNREAD } }), null]) {
    const confirmedElsewhere = await stand(judge, { climate: CLIMATES.Mountain, region: GLENUMBRA });
    const refused = await harvest(confirmedElsewhere, MOUNTAIN_WAYREST, 'jg-000004');
    assert.deepEqual([refused.answer.status, refused.answer.body], [409, { error: 'prof-pixel' }], 'a claim against confirmed ground');
    const unwitnessed = await stand(judge);
    const taken = await harvest(unwitnessed, MOUNTAIN_WAYREST, 'jg-000005');
    assert.equal(taken.answer.status, 200, JSON.stringify(taken.answer.body));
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
