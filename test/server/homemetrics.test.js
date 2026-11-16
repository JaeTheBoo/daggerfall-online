// The homes' part of the staff's measure (server/src/homeMetrics.js, src/net/metricsLaw.js), over a real home, the
// real vault and the real judge: a flag a home raises is counted and told as an event with its character, its room
// and what was asked; gold is counted where the home pays or takes it; a minute's turn sends one batch through the
// vault's door, a failed send is tried once more and then dropped and counted; and with the switch off nothing is
// tallied or sent.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { isEndlessStock } from '../../src/systems/shopStock.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { PLACE_KIND } from '../../src/net/realm/leapLaw.js';
import { questKeyOf } from '../../src/net/realm/questBook.js';
import {
  metricBatchOk, metricKeyOk, metricEventOk, METRICS_VERSION, METRIC_MINUTE_MS, METRIC_EVENTS_MAX, METRIC_EVENTS_A_MINUTE, METRIC_ROWS_MAX,
} from '../../src/net/metricsLaw.js';
import { VAULT_METRICS_PATH, METRICS_MAX_BYTES } from '../../src/net/gsMetricsLaw.js';
import { worldRoom } from '../../src/net/wire.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { questBookHeld } from '../../server/src/homeQuests.js';
import { _placesForgotten } from '../../server/src/homePace.js';
import { metricsOn, metricsGold, flagKindOf, _metricsNow, _metricsReset } from '../../server/src/homeMetrics.js';
import { standHome, skew } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4242.7';
const settle = async () => {
  for (let n = 0; n < 60; n++) await new Promise((r) => setImmediate(r));
};

/**
 * `H`'s homes measured: the switch on, the clock moved to a minute's first second, and a vault that keeps each batch
 * posted to its metrics door (and fails it while `at.down`). Everything else reaches the real service.
 */
function measured(/** @type {any} */ H) {
  _metricsReset();
  _placesForgotten();
  H.env.STAFF_METRICS = 'on';
  skew.ms += METRIC_MINUTE_MS - (Date.now() % METRIC_MINUTE_MS) + 1000;
  const at = { down: false, posts: /** @type {any[]} */ ([]), bytes: /** @type {number[]} */ ([]) };
  const real = H.env.ACCOUNTS.fetch;
  H.env.ACCOUNTS = {
    fetch: async (/** @type {Request} */ req) => {
      if (new URL(req.url).pathname !== VAULT_METRICS_PATH) return real(req);
      const text = await req.text();
      at.bytes.push(Buffer.byteLength(text));
      at.posts.push(JSON.parse(text));
      return at.down ? new Response('{}', { status: 503 }) : Response.json({ ok: true });
    },
  };
  /** The minute turned and a home's turn taken: the batches posted by it, their rows summed and their events joined. */
  const turned = async () => {
    const from = at.posts.length;
    skew.ms += METRIC_MINUTE_MS;
    await H.home._seat(SHOP, true);
    await settle();
    const posts = at.posts.slice(from);
    const rows = new Map();
    for (const b of posts) for (const [k, v] of b.rows) rows.set(k, (rows.get(k) ?? 0) + v);
    return { posts, rows: Object.fromEntries(rows), ev: posts.flatMap((b) => b.ev) };
  };
  return { at, turned };
}
/** Every batch is one the service takes: the law's shape, the homes' source, under the door's bytes. */
const lawful = (/** @type {any} */ at) => {
  for (const [n, b] of at.posts.entries()) {
    assert.ok(metricBatchOk(b, Date.now()), JSON.stringify(b));
    assert.deepEqual([b.v, b.src, /^[0-9a-f]{16}$/.test(b.id), b.minute % METRIC_MINUTE_MS], [METRICS_VERSION, 'home', true, 0]);
    assert.ok(at.bytes[n] <= METRICS_MAX_BYTES);
  }
};

test('home metrics: a forged claim is counted under its flag and told once, with the character, its account, its room and what was asked and paid', async () => {
  const H = await standHome('on', { goldPieces: 100 });
  const { at, turned } = measured(H);
  await H.home._seat(SHOP, true);
  await H.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'misc', c: 30 }] });
  assert.deepEqual(H.ws.last('gained').rs, [{ i: U(1), c: 0, why: 'cap' }]);
  assert.equal(H.home.held.flags?.cap, 1);
  assert.equal(at.posts.length, 0, 'nothing is sent inside the minute');
  const { posts, rows, ev } = await turned();
  assert.equal(posts.length, 1, 'one batch for the minute');
  lawful(at);
  assert.deepEqual([rows['cheat.cap'], rows['acts.ok'], rows.homes, rows['gold.in.misc'] ?? 0], [1, 1, 1, 0]);
  assert.equal(ev.length, 1);
  const [e] = ev;
  assert.deepEqual([e.k, e.w, e.c, e.a, e.r], ['cheat', 'cap', H.a.character, H.home.held.player, SHOP]);
  assert.match(e.a, /^[A-Za-z0-9_-]{8,64}$/);
  assert.deepEqual(e.d, { t: 'gained', cs: [['misc', 30, 0, 'cap']] });
  assert.equal(e.x, undefined, 'no judge said where the room stands');
  // the next minute holds nothing of the last: its turn tells the homes held, and no more
  assert.deepEqual((await turned()).posts.map((b) => [b.rows, b.ev]), [[[['homes', 1]], []]]);
});

test('home metrics: where the home only watches, the flag is a watched one, the forged gold is counted as paid, and alike events join into one', async () => {
  const H = await standHome('log', { goldPieces: 100 });
  const { at, turned } = measured(H);
  await H.home._seat(SHOP, true);
  await H.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'misc', c: 30 }] });
  await H.send({ t: 'gain', q: 2, cs: [{ i: U(2), k: 'misc', c: 12 }] });
  const { rows, ev } = await turned();
  lawful(at);
  assert.deepEqual([rows['watch.log-cap'], rows['gold.in.misc'], rows['cheat.cap'] ?? 0], [2, 42, 0]);
  assert.deepEqual(ev.map((e) => [e.k, e.w, e.n, e.r]), [['watch', 'log-cap', 2, SHOP]]);
  assert.deepEqual(flagKindOf('watch-escort-pay'), { k: 'watch', key: 'watch.escort-pay', told: true });
  assert.deepEqual(flagKindOf('item-source'), { k: 'cheat', key: 'cheat.item-source', told: true });
  assert.deepEqual([flagKindOf('step-fast'), flagKindOf('log-step-back')], [{ k: 'move', key: 'move.fast', told: false }, { k: 'move', key: 'move.back', told: true }]);
});

test('home metrics: a sale\'s gold, a shelf\'s price and the gold a page says it spent land under their own keys', async () => {
  const sword = { group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 };
  const H = await standHome('on', { items: [sword], goldPieces: 100_000 });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  H.env.GS_JUDGE_KEY = 'k'.repeat(32);
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return Response.json({ ok: false, why: 'place' });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  const { at, turned } = measured(H);
  await H.home._seat(SHOP, true);
  // he sells his sword at the counter for its worth
  const his = H.kept().items.find((/** @type {any} */ it) => it.uid);
  const worth = itemWorth(his);
  await H.send({ t: 'pack', q: 1, of: [{ uid: his.uid, sold: 1 }] });
  await H.send({ t: 'gain', q: 2, cs: [{ i: U(1), k: 'sale', c: worth }], sp: 40 });
  assert.deepEqual(H.ws.last('gained').rs, [{ i: U(1), c: worth }]);
  // and buys bread off the shelf at the price the stock names
  await H.send({ t: 'roll', q: 3, s: [{ k: 'shelf', i: 0, bt: BUILDING_TYPES.GeneralStore }] });
  const bread = H.ws.last('rolled').ls[0].find((/** @type {any} */ it) => stacks(it) && !isEndlessStock(it) && !(it.group === 'Weapons' && it.templateIndex === ARROW_TEMPLATE));
  await H.send({ t: 'pack', q: 4, as: [{ i: U(2), k: 'find', it: { ...bread, stackCount: 1 }, n: 1 }] });
  const cost = H.ws.last('packed').rs[0].cost;
  assert.ok(worth > 0 && cost > 0);
  const { rows, ev } = await turned();
  lawful(at);
  assert.deepEqual([rows['gold.in.sale'], rows['gold.out.buy'], rows['gold.out.spend']], [worth, cost, 40]);
  assert.deepEqual(ev, [], 'an honest trade raises nothing');
  assert.equal(Object.keys(rows).some((k) => k.startsWith('cheat.') || k.startsWith('watch.')), false);
});

test('home metrics: a quest\'s gold is counted when the home pays it, and a death is counted, its toll taken and told', async () => {
  const judgeCtx = await judgeSetup({ arena2: process.env.ARENA2_PATH });
  const S = 'M0B00Y16';
  const H = await standHome('on', { goldPieces: 100 });
  Object.assign(H.env, {
    GS_JUDGE_KEY: 'k'.repeat(40),
    JUDGE: { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), judgeCtx).body) },
  });
  const { at, turned } = measured(H);
  const n = questBookHeld(H.home.held)?.n ?? 0;
  await H.send({ t: 'quest', q: 1, k: 'take', s: S, n, f: 0, rp: 1000 });
  const gold = H.ws.last('quested').gold._gold_;
  await H.home._events('f'.repeat(16), [{ s: 1, ci: H.a.character, k: 'kill', t: 16, l: 9 }]);
  await H.send({ t: 'gain', q: 2, cs: [{ i: U(3), k: 'quest', key: questKeyOf(S, n, '_gold_'), c: gold }] });
  assert.deepEqual(H.ws.last('gained').rs, [{ i: U(3), c: gold }]);
  // the game server's loot, and then a death it called
  await H.home._events('f'.repeat(16), [{ s: 2, ci: H.a.character, k: 'loot', gold: 50 }, { s: 3, ci: H.a.character, k: 'death' }]);
  const toll = H.home.held.owned.dt;
  assert.ok(gold > 0 && toll > 0);
  const { rows, ev } = await turned();
  lawful(at);
  assert.deepEqual([rows['gold.in.quest'], rows['gold.in.loot'], rows.deaths, rows['gold.out.death']], [gold, 50, 1, toll]);
  const died = ev.filter((e) => e.k === 'death');
  assert.deepEqual(died.map((e) => [e.w, e.c, e.d]), [['death', H.a.character, { gold: toll }]]);
});

test('home metrics: a room\'s count of steps is counted by its kind and only a body put back is told; a warp is told where the character landed', async () => {
  const H = await standHome('on');
  H.env.MOVES = 'on';
  const { at, turned } = measured(H);
  await H.home._steps({ room: SHOP, f: 3, j: 1, d: 2, b: 1, o: 14, v: 22 });
  const cell = worldRoom(300, 300);
  await H.home._leapJudged({ room: worldRoom(200, 200), k: 'first', at: [200, 200] });
  await H.home._leapJudged({ room: cell, k: 'first', at: [300, 300] });
  assert.equal(H.home.held.flags?.['step-warp'], 1);
  const { rows, ev } = await turned();
  lawful(at);
  assert.deepEqual([rows['move.fast'], rows['move.jump'], rows['move.told'], rows['move.back'], rows['move.warp']], [3, 1, 2, 1, 1]);
  assert.deepEqual(ev.map((e) => [e.k, e.w, e.r]).sort(), [['move', 'step-back', SHOP], ['move', 'step-warp', cell]]);
  const back = ev.find((e) => e.w === 'step-back');
  const warp = ev.find((e) => e.w === 'step-warp');
  assert.deepEqual(back.d, { o: 14, v: 22 });
  assert.deepEqual([warp.x, warp.y, warp.d.from, warp.d.to], [300, 300, [200, 200], [300, 300]]);
});

test('home metrics: the room\'s map pixel is the relay\'s own kept answer; a room never asked is asked for the next event and this one waits for nothing', async () => {
  const H = await standHome('on');
  const asks = { n: 0 };
  H.env.GS_JUDGE_KEY = 'k'.repeat(32);
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      const m = await req.json();
      if (m.k !== PLACE_KIND) return new Response('{}', { status: 503 });
      asks.n += 1;
      return Response.json({ ok: true, at: [210, 350] });
    },
  };
  const { at, turned } = measured(H);
  await H.home._seat(SHOP, true);
  await H.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'misc', c: 30 }] });
  await H.send({ t: 'gain', q: 2, cs: [{ i: U(2), k: 'misc', c: 30 }] });
  const first = await turned();
  assert.deepEqual([first.ev.length, first.ev[0].n, first.ev[0].x, asks.n], [1, 2, undefined, 1], 'asked once, and the event did not wait');
  await H.send({ t: 'gain', q: 3, cs: [{ i: U(3), k: 'misc', c: 30 }] });
  const next = await turned();
  lawful(at);
  assert.deepEqual([next.ev[0].x, next.ev[0].y, asks.n], [210, 350, 1]);
});

test('home metrics: a send that fails is tried once more under the same id, then dropped and counted', async () => {
  const H = await standHome('on');
  const { at, turned } = measured(H);
  await H.home._seat(SHOP, true);
  await H.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'misc', c: 30 }] });
  at.down = true;
  const one = await turned();
  assert.equal(one.posts.length, 1);
  assert.equal(_metricsNow().again.length, 1, 'kept for one more try');
  const two = await turned();
  assert.deepEqual(two.posts[0], one.posts[0], 'the same batch under the same id, before the batch of the minute');
  assert.deepEqual(two.posts.slice(1).map((b) => b.rows), [[['homes', 1]]]);
  assert.deepEqual(_metricsNow().again.map((b) => JSON.parse(b.body).id), [two.posts[1].id], 'the first is not kept a third time');
  at.down = false;
  const three = await turned();
  lawful(at);
  assert.deepEqual(three.posts.map((b) => [b.id, b.rows]), [[two.posts[1].id, [['homes', 1]]], [three.posts[1].id, [['events.dropped', 1], ['homes', 1]]]]);
  assert.equal(at.posts.filter((b) => b.id === one.posts[0].id).length, 2);
});

test('home metrics: a minute of many events goes as several batches, the rows in the first; events that are no cheat leave room for the cheats', async () => {
  const H = await standHome('on');
  const { at, turned } = measured(H);
  await H.home._seat(SHOP, true);
  const h = H.home.held;
  // many watched flags in many rooms, raised by turns of the home's queue as its own methods raise them
  for (let n = 0; n < METRIC_EVENTS_A_MINUTE; n++)
    await H.home._serial(async () => {
      h.owned.rooms = [`interior:m${n}.1`];
      h.flags = { ...(h.flags ?? {}), 'watch-escort-pay': (h.flags?.['watch-escort-pay'] ?? 0) + 1 };
    });
  // a cheat after them all, in a room whose key holds more than the law's rooms take
  await H.home._serial(async () => {
    h.owned.rooms = ['dungeon:m77.s~keep'];
    h.flags = { ...h.flags, cap: 1 };
  });
  // and kinds a page made up, each a key of its own until the minute's keys are spent
  for (let n = 0; n < 400; n++) metricsGold(H.home, 'in', `Made_${n}`, 2);
  const { posts, rows, ev } = await turned();
  lawful(at);
  const half = METRIC_EVENTS_A_MINUTE / 2;
  assert.deepEqual([ev.filter((e) => e.k === 'watch').length, ev.filter((e) => e.k === 'cheat').length], [half, 1]);
  assert.deepEqual([rows['watch.escort-pay'], rows['cheat.cap'], rows['events.dropped']], [METRIC_EVENTS_A_MINUTE, 1, half]);
  const cheat = ev.find((e) => e.k === 'cheat');
  assert.deepEqual([cheat.r, cheat.d], ['dungeon:m77.s', { room: 'dungeon:m77.s~keep' }]);
  assert.equal(posts.length, Math.ceil((half + 1) / METRIC_EVENTS_MAX));
  assert.deepEqual(posts.map((b) => b.rows.length > 0), posts.map((_, n) => n === 0));
  assert.ok(Object.keys(rows).every(metricKeyOk) && ev.every(metricEventOk));
  const made = Object.entries(rows).filter(([k]) => k.startsWith('gold.in.'));
  assert.ok(posts[0].rows.length <= METRIC_ROWS_MAX && rows['gold.in.made-0'] === 2 && rows['gold.in.other'] > 0, JSON.stringify(posts[0].rows.length));
  assert.equal(made.reduce((t, [, v]) => t + v, 0), 800, 'no coin is lost to the bound');
});

test('home metrics: an ordinary refusal is a refused act and no cheat', async () => {
  const H = await standHome('on');
  const { at, turned } = measured(H);
  await H.home._seat(SHOP, true);
  await H.send({ t: 'gain', q: 1, cs: [] });
  await H.send({ t: 'pack', q: 2, as: 'none' });
  assert.deepEqual([H.ws.last('gained').why, H.ws.last('packed').why], ['shape', 'shape']);
  const { rows, ev } = await turned();
  lawful(at);
  assert.equal(rows['acts.refused'], 2);
  assert.deepEqual([ev, Object.keys(rows).filter((k) => !['acts.refused', 'homes'].includes(k))], [[], []]);
});

test('home metrics: off, unset or set to no mode, a home tallies nothing and sends nothing, and a frame is answered all the same', async () => {
  for (const value of [undefined, 'off', 'yes', { writeDataPoint() {} }]) {
    const H = await standHome('on');
    const { at, turned } = measured(H);
    if (value === undefined) delete H.env.STAFF_METRICS;
    else H.env.STAFF_METRICS = value;
    // the relay's own METRICS is its point log, never this switch
    H.env.METRICS = 'on';
    assert.equal(metricsOn(H.env), false);
    await H.home._seat(SHOP, true);
    await H.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'misc', c: 30 }] });
    assert.deepEqual(H.ws.last('gained').rs, [{ i: U(1), c: 0, why: 'cap' }]);
    assert.equal(H.home.held.flags?.cap, 1);
    assert.deepEqual([(await turned()).posts.length, _metricsNow().tally, _metricsNow().homes.size], [0, null, 0]);
    assert.equal(at.posts.length, 0);
  }
});
