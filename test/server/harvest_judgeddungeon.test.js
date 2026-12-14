// @ts-check
// A dungeon vein's ground as the game server's judge reads it (server-account/src/pixelGround.js judgedDungeon): the
// account service asks the judge bound as JUDGE for the dungeon by its id. A claim the judge reads the same, climate
// and region, is confirmed. Any other claim, or one the judge cannot read, is worked as unconfirmed and counted
// against the account's four such veins a day. No dungeon's claim is refused for its ground.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0 } from '../accountDb.mjs';
import { dungeonVeins, dveinKey } from '../../src/net/nodeLaw.js';
import { xpForRank } from '../../src/net/professionLaw.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { DUNGEON_GROUND_KIND, GROUND_UNREAD } from '../../src/net/realm/groundLaw.js';
import { JUDGE_PATH } from '../../src/net/realm/actKinds.js';
import { judgedDungeon, forgetJudgedGround } from '../../server-account/src/pixelGround.js';
import { fakeJudge, dungeonJudge, judgeBound, JUDGE_KEY } from '../fakeJudge.mjs';

const WAYREST = 23;
const GLENUMBRA = 59;
/** A dungeon past the Bay's pixels, by its whole id. */
const RUIN = 0x80000 + 4321;
const WOODS_WAYREST = { climate: CLIMATES.Woodlands, region: WAYREST };
const NOW = utcDay(T0) * 86_400 + 4 * 3600;
const DAY = utcDay(NOW);

/**
 * The service with `judge` bound (none when null) and a miner of Mining 100. The isolate's kept readings are emptied
 * first, as each test binds its own judge.
 * @param {any} judge
 */
async function stand(judge) {
  forgetJudgedGround();
  const service = await standService({ PROFESSIONS_OPEN: 'on', ...(judge ? judgeBound(judge) : {}) });
  const raw = service.env.DB._raw;
  const miner = await service.seated('Miner');
  raw.prepare("INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, 'mining', ?, NULL, NULL, ?)")
    .run(miner.id, miner.character, xpForRank(100), NOW);
  return { service, raw, miner };
}

/**
 * A harvest of the first vein of dungeon `dungeon` under `claim`, and whether the service counted it unconfirmed.
 * @param {{ service: any, raw: any, miner: any }} rig @param {number} dungeon
 * @param {{ climate: number, region: number }} claim @param {string} rid
 */
async function harvest({ service, raw, miner }, dungeon, claim, rid) {
  const node = dveinKey({ dungeon, day: DAY, slot: 0 });
  const body = { character: miner.character, node, kind: 'ore', ...claim, act: { glints: 0 }, at: NOW - 2, rid };
  const answer = await service.call('/v1/prof/harvest', body, miner.secret);
  const row = raw.prepare('SELECT deep_unconfirmed AS unconfirmed FROM node_harvests WHERE player = ? AND node = ?').get(miner.id, node);
  return { answer, unconfirmed: row?.unconfirmed ?? null };
}

/** The material of dungeon `dungeon`'s first vein today. @param {number} dungeon @param {number} climate @param {boolean} confirmed */
const firstVein = (dungeon, climate, confirmed) => dungeonVeins({ dungeon, day: DAY, climate, confirmed })[0].material;

/** Runs `body` with the clock at NOW. @param {() => Promise<void>} body */
async function atNow(body) {
  const realNow = Date.now;
  Date.now = () => NOW * 1000;
  try {
    await body();
  } finally {
    Date.now = realNow;
    forgetJudgedGround();
  }
}

test("a claim the judge reads the same is confirmed, and the judge is asked at its path, with its key, for the dungeon's whole id", () => atNow(async () => {
  const judge = dungeonJudge((id) => (id === RUIN ? WOODS_WAYREST : null));
  const rig = await stand(judge);
  const { answer, unconfirmed } = await harvest(rig, RUIN, WOODS_WAYREST, 'jd-000001');
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  assert.equal(answer.body.material, firstVein(RUIN, CLIMATES.Woodlands, true));
  assert.equal(unconfirmed, 0);
  assert.deepEqual(judge.asked, [{ path: JUDGE_PATH, key: JUDGE_KEY, body: { k: DUNGEON_GROUND_KIND, id: RUIN } }]);
}));

test('a claim of another region is worked as unconfirmed, never refused (mutant: the region unchecked)', () => atNow(async () => {
  const rig = await stand(dungeonJudge((id) => (id === RUIN ? WOODS_WAYREST : null)));
  const { answer, unconfirmed } = await harvest(rig, RUIN, { climate: CLIMATES.Woodlands, region: GLENUMBRA }, 'jd-000002');
  assert.equal(answer.status, 200, JSON.stringify(answer.body));
  assert.equal(answer.body.material, firstVein(RUIN, CLIMATES.Woodlands, false));
  assert.equal(unconfirmed, 1);
}));

test('with the judge down, unable to read the place, not knowing it, or not bound, the claim is worked as unconfirmed and the pixels read says none', () => atNow(async () => {
  const judges = [
    fakeJudge(() => null, { down: true }),
    fakeJudge(() => null, { answer: { ok: false, why: GROUND_UNREAD } }),
    dungeonJudge(() => null),
    null,
  ];
  for (const [index, judge] of judges.entries()) {
    const rig = await stand(judge);
    const { answer, unconfirmed } = await harvest(rig, RUIN, WOODS_WAYREST, `jd-00001${index}`);
    assert.equal(answer.status, 200, JSON.stringify(answer.body));
    assert.equal(answer.body.material, firstVein(RUIN, CLIMATES.Woodlands, false), `judge ${index}`);
    assert.equal(unconfirmed, 1);
    const read = await rig.service.call('/v1/prof/pixels', { character: rig.miner.character, pixels: [], dungeons: [RUIN] }, rig.miner.secret);
    assert.deepEqual(read.body, { pixels: [], dungeons: [{ id: RUIN, state: 'none' }] });
  }
}));

test("an isolate keeps the judge's reading of a dungeon, keeps no unknown or malformed answer, and asks nothing without its key (mutant: the reading unkept)", async () => {
  forgetJudgedGround();
  const judge = dungeonJudge((id) => (id === RUIN ? WOODS_WAYREST : null));
  const env = judgeBound(judge);
  assert.deepEqual(await judgedDungeon(env, RUIN), WOODS_WAYREST);
  assert.deepEqual(await judgedDungeon(env, RUIN), WOODS_WAYREST);
  assert.equal(judge.asked.length, 1, 'asked once for the dungeon');
  assert.equal(await judgedDungeon(env, RUIN + 1), null);
  assert.equal(await judgedDungeon(env, RUIN + 1), null);
  assert.equal(judge.asked.length, 3, 'an id the judge knows no place for is asked again');
  assert.deepEqual(judge.asked.at(-1)?.body, { k: DUNGEON_GROUND_KIND, id: RUIN + 1 });
  const malformed = fakeJudge(() => null, { answer: { ok: true, climate: 'Woodlands', region: WAYREST } });
  assert.equal(await judgedDungeon(judgeBound(malformed), RUIN + 2), null);
  assert.equal(await judgedDungeon(judgeBound(malformed), RUIN + 2), null);
  assert.equal(malformed.asked.length, 2, 'a malformed answer is not kept');
  const keyless = dungeonJudge(() => WOODS_WAYREST);
  assert.equal(await judgedDungeon({ JUDGE: keyless }, RUIN + 3), null);
  assert.equal(keyless.asked.length, 0);
  forgetJudgedGround();
});
