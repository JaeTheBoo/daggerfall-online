// The day's rolls at the account service (server-account/src/dungeonDays.js), on the real Worker and on the node:sqlite
// database every account pin stands on (test/accountDb.mjs): the first ask draws the day, one row for the whole world,
// and every ask works the same rolls out of it. Staff's odds draw the next day, an ask the door cannot read is refused,
// an account's asks are bounded, and a kept day draws the same rolls for ever.
import test from 'node:test';
import assert from 'node:assert/strict';

import { standService, d1 } from '../accountDb.mjs';
import { ROUTES } from '../../server-account/src/service.js';
import {
  dungeonDays,
  dungeonOdds,
  setDungeonOdds,
  DUNGEON_DAY_ROUTES,
  DUNGEON_DAY_ASKS_MAX,
} from '../../server-account/src/dungeonDays.js';
import { DAY_ROLLS_ASK_MAX, DEFAULT_DAY_ODDS, DUNGEON_DAY_MS, dungeonDayOf, isLairDayRoll, isSpawnDayRoll } from '../../src/world/dungeon/dungeonDayRoll.js';
import { lairPlaceId } from '../../src/world/tamrielDungeons.js';
import { worldLaneMapId, SPAWN_WORLD_LANE } from '../../src/world/worldWide/worldLanes.js';

const LAIR_IDS = [101, 202, 303].map(lairPlaceId);
/** Spawned dungeons on pixels past the Bay, whose own pixels run 0..999 by 0..499. */
const SPAWN_IDS = [0, 1].map((step) => worldLaneMapId(SPAWN_WORLD_LANE, 1500 + step, 40));
/** A MAPS.BSA dungeon's id: the Bay's own dungeons never reroll. */
const BAY_DUNGEON_ID = 1234;
const PLAYER = Object.freeze({ id: 'p-dungeon-days' });
const DAY_S = DUNGEON_DAY_MS / 1000;
/** Odds as a kept day's row holds them, written out whole: a later build must still read them. */
const KEPT_ODDS =
  '{"kinds":{"4":1,"7":2,"10":3,"12":1},"dungeonTypes":{"4":{"0":1,"5":3},"7":{"6":1,"9":1},"10":{"3":2,"11":5},"12":{"18":1}},"sizes":{"small":6,"medium":12,"full":6,"huge":1},"richness":{"poor":1,"normal":2,"rich":1},"eliteShare":0.25}';

/** A context the door runs on outside the Worker: its own database, the time, and the system's random bytes. */
const contextOf = (db = d1(), nowS = Math.floor(Date.now() / 1000)) => ({
  db,
  nowS,
  subtle: globalThis.crypto.subtle,
  rand: (/** @type {Uint8Array} */ bytes) => globalThis.crypto.getRandomValues(bytes),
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
  assert.equal(rowCount(service.env.DB), 1, 'one row holds the whole day');
  assert.equal((await service.call('/v1/dungeons/days', { ids: LAIR_IDS })).status, 401, 'a signed-in session only');
});

test('two asks at once keep one day between them', async () => {
  const context = contextOf();
  const [one, other] = await Promise.all([
    dungeonDays(context, PLAYER, { ids: LAIR_IDS }),
    dungeonDays({ ...context }, { id: 'p-other' }, { ids: LAIR_IDS }),
  ]);
  assert.deepEqual(one, other);
  assert.equal(rowCount(context.db), 1);
});

test('each dungeon has a roll of its own, and each day draws them all again', async () => {
  const context = contextOf();
  const ids = Array.from({ length: DAY_ROLLS_ASK_MAX }, (_, cell) => lairPlaceId(cell));
  const today = await dungeonDays(context, PLAYER, { ids });
  assert.equal(new Set(Object.values(today.rolls).map((roll) => roll.layoutSeed)).size, ids.length);
  const tomorrow = await dungeonDays(contextOf(context.db, context.nowS + DAY_S), PLAYER, { ids });
  assert.equal(tomorrow.day, today.day + 1);
  assert.equal(ids.filter((id) => tomorrow.rolls[id].layoutSeed === today.rolls[id].layoutSeed).length, 0);
  assert.equal(rowCount(context.db), 2);
});

test('an ask the door cannot read is refused and draws no day', async () => {
  const context = contextOf();
  const tooMany = Array.from({ length: DAY_ROLLS_ASK_MAX + 1 }, (_, cell) => lairPlaceId(cell));
  for (const body of [{}, { ids: [] }, { ids: tooMany }, { ids: [...LAIR_IDS, BAY_DUNGEON_ID] }, { ids: ['1'] }])
    assert.deepEqual(await dungeonDays(context, PLAYER, body), { error: 'body' }, JSON.stringify(body).slice(0, 80));
  assert.equal(rowCount(context.db), 0);
});

test("staff's odds draw the next day, and a day drawn keeps the odds it began with", async () => {
  const keepsOnly = { ...DEFAULT_DAY_ODDS, kinds: { 4: 0, 7: 1, 10: 0, 12: 0 }, sizes: { small: 0, medium: 0, full: 0, huge: 1 }, richness: { poor: 0, normal: 0, rich: 1 }, eliteShare: 1 };
  const context = contextOf();
  const ids = [...LAIR_IDS, ...SPAWN_IDS];
  const before = await dungeonDays(context, PLAYER, { ids });
  assert.ok(await setDungeonOdds(context.db, keepsOnly, context.nowS, 'ada'));
  // a second isolate reads the day from its row, not from what this one keeps ready
  const elsewhere = { prepare: (sql) => context.db.prepare(sql), batch: (statements) => context.db.batch(statements) };
  assert.deepEqual(await dungeonDays(contextOf(elsewhere, context.nowS), PLAYER, { ids }), before);
  const { rolls } = await dungeonDays(contextOf(context.db, context.nowS + DAY_S), PLAYER, { ids });
  for (const id of LAIR_IDS) assert.deepEqual([rolls[id].kind, rolls[id].size, rolls[id].richness], [7, 'huge', 'rich']);
  for (const id of SPAWN_IDS) assert.deepEqual([rolls[id].elite, rolls[id].size, rolls[id].richness], [true, 'huge', 'rich']);
});

test("odds no roll could be drawn by are refused, and stored ones stand at the Bay's mix", async () => {
  const { db, nowS } = contextOf();
  assert.equal(await setDungeonOdds(db, { ...DEFAULT_DAY_ODDS, sizes: { small: 0 } }, nowS, 'ada'), null);
  assert.equal(await setDungeonOdds(db, { ...DEFAULT_DAY_ODDS, richness: undefined }, nowS, 'ada'), null);
  assert.equal(await dungeonOdds(db), DEFAULT_DAY_ODDS);
  db._raw.prepare("INSERT INTO realm_config (key, value, at, by) VALUES ('dungeons', '{\"kinds\":1}', 1, 'ada')").run();
  assert.equal(await dungeonOdds(db), DEFAULT_DAY_ODDS);
});

test("an account's asks are bounded an hour, and each account has its own", async () => {
  const context = contextOf();
  const asker = { id: 'p-asks-too-often' };
  for (let ask = 0; ask < DUNGEON_DAY_ASKS_MAX; ask++)
    assert.ok('rolls' in (await dungeonDays(context, asker, { ids: SPAWN_IDS })), `ask ${ask}`);
  assert.deepEqual(await dungeonDays(context, asker, { ids: SPAWN_IDS }), { error: 'rate' });
  assert.ok('rolls' in (await dungeonDays(context, { id: 'p-asks-once' }, { ids: SPAWN_IDS })));
  assert.ok('rolls' in (await dungeonDays(contextOf(context.db, context.nowS + DAY_S), asker, { ids: SPAWN_IDS })));
});

test('a kept day draws the same rolls for ever: a quest may stand on one, and the game server lays its room again', async () => {
  // A roll that differs here moves the walls of every room a quest holds. Keep this way of drawing for the days it drew,
  // and give a new one a column that names it.
  const context = contextOf();
  const today = dungeonDayOf(context.nowS * 1000);
  const keep = context.db._raw.prepare('INSERT INTO dungeon_days (day, secret, odds, drawn_at) VALUES (?, ?, ?, 0)');
  keep.run(today, '5e'.repeat(32), KEPT_ODDS);
  const { rolls } = await dungeonDays(context, PLAYER, { ids: [LAIR_IDS[0], SPAWN_IDS[0]] });
  assert.deepEqual(rolls, {
    [LAIR_IDS[0]]: { kind: 10, dungeonType: 11, size: 'full', richness: 'poor', layoutSeed: 2898674786, nameSeed: 1967372311 },
    [SPAWN_IDS[0]]: { elite: false, size: 'medium', richness: 'poor', layoutSeed: 2485479611 },
  });
});
