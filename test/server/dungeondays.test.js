// A rerolling dungeon's day roll at the account service (server-account/src/dungeonDays.js), on the real Worker and on
// the node:sqlite database every account pin stands on (test/accountDb.mjs): the first ask draws today's rolls and every
// later ask reads the same ones, staff's odds draw them, an earlier day is only read, an ask the door cannot read is
// refused, an account's draws are bounded, and the hourly clock sweeps the days past their keeping.
import test from 'node:test';
import assert from 'node:assert/strict';

import { standService, d1 } from '../accountDb.mjs';
import { ROUTES } from '../../server-account/src/service.js';
import { runCron, CRON_HOUR } from '../../server-account/src/cron.js';
import {
  dungeonDays,
  dungeonOdds,
  dungeonDaysSweep,
  setDungeonOdds,
  DUNGEON_DAY_ROUTES,
  DUNGEON_DAYS_KEEP,
  DUNGEON_ROLL_ASKS_MAX,
} from '../../server-account/src/dungeonDays.js';
import { DAY_ROLLS_ASK_MAX, DEFAULT_DAY_ODDS, dungeonDayOf, isLairDayRoll, isSpawnDayRoll } from '../../src/world/dungeon/dungeonDayRoll.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { worldLaneMapId, SPAWN_WORLD_LANE } from '../../src/world/worldWide/worldLanes.js';

const LAIR_IDS = [101, 202, 303].map(lairPlaceId);
/** Spawned dungeons on pixels past the Bay, whose own pixels run 0..999 by 0..499. */
const SPAWN_IDS = [0, 1].map((step) => worldLaneMapId(SPAWN_WORLD_LANE, 1500 + step, 40));
/** A MAPS.BSA dungeon's id: the Bay's own dungeons never reroll. */
const BAY_DUNGEON_ID = 1234;
const PLAYER = Object.freeze({ id: 'p-dungeon-days' });

/** A context the door runs on outside the Worker: its own database, the time, and the system's random bytes. */
const contextOf = (db = d1(), nowS = Math.floor(Date.now() / 1000)) => ({
  db,
  nowS,
  rand: (/** @type {Uint32Array} */ bytes) => globalThis.crypto.getRandomValues(bytes),
});

const rowCount = (db) => db._raw.prepare('SELECT COUNT(*) AS n FROM dungeon_days').get().n;

test('the door is a route the service serves', () => {
  for (const path of DUNGEON_DAY_ROUTES) assert.ok(ROUTES.has(path), path);
});

test("a page's first ask draws today's rolls, and every ask after, from any account, reads the same ones", async () => {
  const service = await standService();
  const [first, second] = [await service.guest(), await service.guest()];
  const dayBefore = dungeonDayOf(Date.now());
  const drawn = await service.call('/v1/dungeons/days', { ids: [...LAIR_IDS, ...SPAWN_IDS] }, first.secret);
  assert.equal(drawn.status, 200, JSON.stringify(drawn.body));
  assert.ok(drawn.body.day >= dayBefore && drawn.body.day <= dungeonDayOf(Date.now()));
  assert.deepEqual(Object.keys(drawn.body.rolls).sort(), [...LAIR_IDS, ...SPAWN_IDS].map(String).sort());
  for (const id of LAIR_IDS) assert.ok(isLairDayRoll(drawn.body.rolls[id]), `lair ${id}`);
  for (const id of SPAWN_IDS) assert.ok(isSpawnDayRoll(drawn.body.rolls[id]), `spawn ${id}`);
  const read = await service.call('/v1/dungeons/days', { ids: [...SPAWN_IDS, ...LAIR_IDS].reverse() }, second.secret);
  assert.deepEqual(read.body, drawn.body);
  assert.equal(rowCount(service.env.DB), LAIR_IDS.length + SPAWN_IDS.length);
  assert.equal((await service.call('/v1/dungeons/days', { ids: LAIR_IDS })).status, 401, 'a signed-in session only');
});

test('two asks at once keep one roll between them', async () => {
  const context = contextOf();
  const [one, other] = await Promise.all([
    dungeonDays(context, PLAYER, { ids: LAIR_IDS }),
    dungeonDays(context, { id: 'p-other' }, { ids: LAIR_IDS }),
  ]);
  assert.deepEqual(one, other);
  assert.equal(rowCount(context.db), LAIR_IDS.length);
});

test('an ask the door cannot read is refused, and an earlier day is only read', async () => {
  const context = contextOf();
  const today = dungeonDayOf(context.nowS * 1000);
  const tooMany = Array.from({ length: DAY_ROLLS_ASK_MAX + 1 }, (_, cell) => lairPlaceId(cell));
  for (const body of [
    {},
    { ids: [] },
    { ids: tooMany },
    { ids: [...LAIR_IDS, BAY_DUNGEON_ID] },
    { ids: ['1'] },
    { ids: LAIR_IDS, day: today + 1 },
    { ids: LAIR_IDS, day: today - DUNGEON_DAYS_KEEP - 1 },
    { ids: LAIR_IDS, day: 1.5 },
  ])
    assert.deepEqual(await dungeonDays(context, PLAYER, body), { error: 'body' }, JSON.stringify(body).slice(0, 80));
  assert.deepEqual(await dungeonDays(context, PLAYER, { ids: LAIR_IDS, day: today - 1 }), { day: today - 1, rolls: {} });
  assert.equal(rowCount(context.db), 0, 'nothing is drawn for a day gone');
  const asked = await dungeonDays(context, PLAYER, { ids: tooMany.slice(0, DAY_ROLLS_ASK_MAX) });
  assert.equal(Object.keys(asked.rolls).length, DAY_ROLLS_ASK_MAX, 'a full ask fits the bound values');
});

test("staff's odds draw the rolls, and odds no roll could be drawn by are refused or stand at the Bay's mix", async () => {
  const context = contextOf();
  const keepsOnly = { ...DEFAULT_DAY_ODDS, kinds: { 4: 0, 7: 1, 10: 0, 12: 0 }, sizes: { small: 0, medium: 0, full: 0, huge: 1 }, richness: { poor: 0, normal: 0, rich: 1 }, eliteShare: 1 };
  assert.ok(await setDungeonOdds(context.db, keepsOnly, context.nowS, 'ada'));
  const { rolls } = await dungeonDays(context, PLAYER, { ids: [...LAIR_IDS, ...SPAWN_IDS] });
  for (const id of LAIR_IDS) assert.deepEqual([rolls[id].kind, rolls[id].size, rolls[id].richness], [7, 'huge', 'rich']);
  for (const id of SPAWN_IDS) assert.deepEqual([rolls[id].elite, rolls[id].size, rolls[id].richness], [true, 'huge', 'rich']);
  assert.equal(await setDungeonOdds(context.db, { ...keepsOnly, sizes: { small: 0 } }, context.nowS, 'ada'), null);
  assert.equal(await setDungeonOdds(context.db, { ...keepsOnly, richness: undefined }, context.nowS, 'ada'), null);
  const broken = d1();
  broken._raw.prepare("INSERT INTO realm_config (key, value, at, by) VALUES ('dungeons', '{\"kinds\":1}', 1, 'ada')").run();
  assert.equal(await dungeonOdds(broken), DEFAULT_DAY_ODDS);
});

test("an account's asks that draw are bounded an hour; asks that only read are not", async () => {
  const context = contextOf();
  for (let cell = 0; cell < DUNGEON_ROLL_ASKS_MAX; cell++)
    assert.ok('rolls' in (await dungeonDays(context, PLAYER, { ids: [lairPlaceId(cell)] })), `ask ${cell}`);
  assert.deepEqual(await dungeonDays(context, PLAYER, { ids: [lairPlaceId(9999)] }), { error: 'rate' });
  assert.equal(Object.keys((await dungeonDays(context, PLAYER, { ids: [lairPlaceId(0)] })).rolls).length, 1);
  assert.ok('rolls' in (await dungeonDays(context, { id: 'p-other' }, { ids: [lairPlaceId(9999)] })), 'each account its own');
});

test("the hourly clock deletes the days past their keeping and leaves the last day kept", async () => {
  const service = await standService();
  const nowS = Math.floor(Date.now() / 1000);
  const [, firstKept] = dungeonDaysSweep(nowS);
  assert.equal(firstKept, dungeonDayOf(nowS * 1000) - DUNGEON_DAYS_KEEP);
  const insert = service.env.DB._raw.prepare("INSERT INTO dungeon_days (map_id, day, roll, rolled_at) VALUES (?, ?, '{}', 0)");
  insert.run(LAIR_IDS[0], firstKept - 1);
  insert.run(LAIR_IDS[0], firstKept);
  await runCron(service.env, { cron: CRON_HOUR, nowS });
  assert.deepEqual(service.env.DB._raw.prepare('SELECT day FROM dungeon_days').all().map((row) => row.day), [firstKept]);
});
