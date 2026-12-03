// The places' stock kept on disk (game-server/src/stockKeep.js, stock.js): a restart of the game server stands each
// list as it was. A piece a character took from its copy of a cupboard is not given again, and a piece its page still
// shows from before the restart is still there to buy: a bow and arrows bought across a restart are the character's,
// in the record its seat reads. Through the real home, the real stock and the real roll. A torn file starts clean.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, readdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { STOCK_PATH, stockAskOf } from '../../src/net/realm/stockBook.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { createStock } from '../../game-server/src/stock.js';
import { openStockKeep } from '../../game-server/src/stockKeep.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { realRoundsOf, shotBow } from '../../game-server/src/shots.js';
import { recordStats } from '../../game-server/src/character.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SEAT = { n: '0123456789abcdef', at: Date.now() };
const run = async (/** @type {Uint8Array} */ bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8')));
const isArrow = (/** @type {any} */ it) => it?.group === 'Weapons' && it.templateIndex === ARROW_TEMPLATE;
const isBow = (/** @type {any} */ it) => it?.group === 'Weapons' && (it.templateIndex === WEAPONS.Short_Bow || it.templateIndex === WEAPONS.Long_Bow);
const folder = () => mkdtempSync(join(tmpdir(), 'gs-stock-'));

/** A home over a stock the test may stop and start again, as the game server's restart does; `keepDir` keeps it. */
async function homeOver(/** @type {string | null} */ keepDir, start = {}) {
  const A = await standHome('on', { ...start, goldPieces: 100_000 });
  const held = { stock: createStock({ run, keepDir, log: () => {} }) };
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await held.stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  const player = A.home.held.player;
  await A.home._record(player, null, SEAT);
  const save = async () => JSON.parse(/** @type {string} */ ((await A.home._record(player, null)).save));
  /** The game server stops and starts again: what its stock kept is written, and a new stock reads it. */
  const restart = () => {
    held.stock.close();
    held.stock = createStock({ run, keepDir, log: () => {} });
  };
  let q = 0;
  const pack = async (/** @type {any} */ frame) => {
    await A.send({ t: 'pack', q: ++q, ...frame });
    return A.ws.last('packed').rs[0];
  };
  return { A, save, restart, pack, roll: async (/** @type {any[]} */ s) => {
    await A.send({ t: 'roll', q: ++q, s });
    return A.ws.last('rolled').ls;
  } };
}

test('stock keep: arrows a General Store\'s counter showed before the game server restarted are bought after it, and are real rounds in the record', async () => {
  for (const keepDir of [folder(), null]) {
    const h = await homeOver(keepDir, { items: [] });
    await h.A.home._seat('interior:m4545.3', true);
    const arrows = (await h.roll([{ k: 'shelf', i: 0, bt: BUILDING_TYPES.GeneralStore }]))[0].find(isArrow);
    assert.ok(arrows, 'the counter sells arrows (guard)');
    h.restart();
    const got = await h.pack({ as: [{ i: U(1), k: 'find', it: { ...arrows, stackCount: 1 }, n: 20, at: 'shelf:0', pay: 20 }] });
    const rounds = realRoundsOf((await h.save()).items, null);
    if (keepDir) assert.deepEqual([got.no, got.most, rounds], [undefined, 20, 20], `kept: bought, twenty real rounds: ${JSON.stringify(got)}`);
    else assert.deepEqual([!!got.no, rounds], [true, 0], `with no keep the restart forgot the counter, and the purchase is refused: ${JSON.stringify(got)}`);
  }
});

test('stock keep: a bow a weaponsmith\'s shelf showed before the restart is bought after it, held in the record under its id, and shot', async () => {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  for (const keepDir of [folder(), null]) {
    const h = await homeOver(keepDir, { ...snapshotPlayer(entity), items: [] });
    let found = null;
    for (let n = 1; n <= 80 && !found; n++) {
      const seat = `interior:m4646.${n}`;
      await h.A.home._seat(seat, true);
      const ls = await h.roll([0, 1, 2].map((i) => ({ k: 'shelf', i, bt: BUILDING_TYPES.WeaponSmith })));
      for (const [i, list] of (ls ?? []).entries()) {
        const bow = list?.find(isBow);
        if (bow && !found) found = { i, bow };
      }
      if (!found) await h.A.home._seat(seat, false);
    }
    assert.ok(found, 'a weaponsmith\'s shelf holds a bow today (guard)');
    h.restart();
    const got = await h.pack({ as: [{ i: U(1), k: 'find', it: { ...found.bow, counterBought: true, counterPaid: 50 }, at: `shelf:${found.i}`, pay: 50 }] });
    const bows = (await h.save()).items.filter(isBow);
    if (!keepDir) {
      assert.deepEqual([!!got.no, bows.length], [true, 0], `with no keep the bow is refused: ${JSON.stringify(got)}`);
      continue;
    }
    assert.match(got.uid ?? '', /^[0-9a-f]{16}$/, JSON.stringify(got));
    assert.deepEqual(bows.map((it) => it.uid), [got.uid], 'the record holds it under the id the home gave it');
    const sheet = (await recordStats(JSON.stringify(await h.save()))).sheet;
    assert.equal(shotBow({ sheetFrom: 'record', sheet }, [found.bow.templateIndex, found.bow.material ?? 0])?.uid, got.uid, 'the seat shoots it');
  }
});

test('stock keep: a piece taken from a character\'s copy of a cupboard is not given again after the restart, and the rest of it and another character\'s copy stand whole', async () => {
  const rolled = async (stock, seat, id) => (await stock.ask({ seat, id, lv: 5, g: 'male', asks: [{ k: 'house', i: 0, bt: BUILDING_TYPES.House1 }] })).body.lists[0];
  const takeOf = (stock, seat, id, it) => stock.ask({ seat, id, take: [stockAskOf(it)] }).then((a) => a.body.got[0]);
  const dir = folder();
  let stock = createStock({ run, keepDir: dir, log: () => {} });
  let seat = null;
  let list = null;
  // a piece no other of the cupboard is alike to, so a take of it again finds none
  const alone = (/** @type {any[]} */ l) => l.findIndex((it) => l.filter((o) => JSON.stringify(stockAskOf(o)) === JSON.stringify(stockAskOf(it))).length === 1);
  for (let n = 1; n <= 200 && !(list?.length >= 2 && alone(list) >= 0); n++) {
    seat = `interior:m999999.${n}`;
    list = await rolled(stock, seat, 'one');
  }
  const k = alone(list);
  assert.ok(list.length >= 2 && k >= 0, 'a cupboard with two pieces, one alike to no other (guard)');
  assert.equal(await takeOf(stock, seat, 'one', list[k]), true, 'taken');
  stock.close();
  stock = createStock({ run, keepDir: dir, log: () => {} });
  assert.equal(await takeOf(stock, seat, 'one', list[k]), false, 'not given again after the restart');
  const rest = list.filter((_, i) => i !== k);
  assert.deepEqual(await rolled(stock, seat, 'one'), rest, 'the copy shows the rest');
  assert.equal(await takeOf(stock, seat, 'one', rest[0]), true, 'the rest is there to take');
  assert.equal(await takeOf(stock, seat, 'two', list[k]), false, 'another character asks its own copy, which it has not rolled');
  assert.deepEqual(await rolled(stock, seat, 'two'), list, 'and its copy stands whole');
  stock.close();
  // with no keep, the same restart gives the piece again: what the keep closes
  let bare = createStock({ run, log: () => {} });
  await rolled(bare, seat, 'one');
  assert.equal(await takeOf(bare, seat, 'one', list[k]), true);
  bare = createStock({ run, log: () => {} });
  await rolled(bare, seat, 'one');
  assert.equal(await takeOf(bare, seat, 'one', list[k]), true, 'with no keep the restart gives it again');
});

test('stock keep: a torn file starts clean with one line, a file of a day past is let go, and nothing throws', () => {
  const dir = folder();
  const day = Math.floor(skyClassicMinutes(Date.now()) / 1440);
  const lines = [];
  // a copy whose roll is not there, a line that is not a line, and a line cut off as a crash cuts one
  writeFileSync(join(dir, `stock.${day}.log`), `{"s":"interior:m1.1","a":"house|interior:m1.1|0|${day}|@x","d":${day},"r":"gone","l":[1]}\nnot json\n{"s":"interior:m1.1","a":"x","d":`);
  writeFileSync(join(dir, `stock.${day - 3}.log`), 'old\n');
  const keep = openStockKeep(dir, { day: () => day, log: (l) => lines.push(l), timer: false });
  assert.equal(keep.lists.size, 0);
  assert.deepEqual(lines, [`stock keep: 0 lists kept from the last run, 3 lines that did not read left out, in ${dir}`]);
  assert.deepEqual(readdirSync(dir), [`stock.${day}.log`], 'the day past is let go');
  keep.close();
  const none = openStockKeep(join(dir, 'never'), { day: () => day, log: (l) => lines.push(l), timer: false });
  assert.equal(none.lists.size, 0);
  assert.equal(lines.at(-1), `stock keep: 0 lists kept from the last run, in ${join(dir, 'never')}`);
  none.close();
});
