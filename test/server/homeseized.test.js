// The court's confiscation of stolen goods where the server holds the law (`law:server`; src/net/realm/stolenSeized.js,
// server/src/homeLaw.js lawSeized): a guilty verdict, the court's or the home's own sentence, takes every stolen piece
// the home's save holds, keeps the lit light on its own record and the bag's goods in the pack, and tells the page the
// ids dropped as numbered changes. The theft's mark the home holds stays through a checkpoint, and a counter's piece
// the stock judged stolen carries it whatever the page sent. Played through the real home, vault, account service and
// judge with claims `on`: an honest page loses the stolen goods and nothing else; a page that keeps them, or cleared
// their mark, keeps nothing.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { stolenSeized } from '../../src/net/realm/stolenSeized.js';
import { lawSeized } from '../../server/src/homeLaw.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { STOCK_PATH, stockAskOf } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { standHome } from '../homeHarness.mjs';
import { courtHome, sheetOf, skip } from '../courtHome.mjs';

const free = () => {
  holdGroups([]);
  setActHome(null);
};
const blade = (/** @type {any} */ more = {}) => ({ ...createWeapon(WEAPONS.Longsword, 9, () => 0.5), ...more });
const DUNGEON = 'dungeon:m187853213';

test('the confiscation on a save: every stolen piece of the pack and the bag goes, the lit light stays on its record, a lit stolen torch goes out, and the bag\'s goods go in the pack when no bag is left (mutants: the bag not swept; the light not kept; a piece left)', () => {
  const save = {
    items: [blade({ uid: 'a'.repeat(16), stolen: true }), blade({ uid: 'b'.repeat(16) }), blade({ uid: 'c'.repeat(16), stolen: true }), blade({ uid: 'd'.repeat(16) })],
    bagItems: [blade({ uid: 'e'.repeat(16), stolen: true }), blade({ uid: 'f'.repeat(16) })],
    lightSourceIndex: 3,
  };
  const out = stolenSeized(save);
  assert.deepEqual(out, { ids: ['a'.repeat(16), 'c'.repeat(16), 'e'.repeat(16)], n: 3 });
  assert.deepEqual(save.items.map((it) => it.uid), ['b'.repeat(16), 'd'.repeat(16), 'f'.repeat(16)], 'no bag, so its goods ride in the pack');
  assert.equal(save.lightSourceIndex, 1, 'the lit light is still the record it was');
  const lit = { items: [blade({ uid: 'a'.repeat(16), stolen: true })], lightSourceIndex: 0 };
  stolenSeized(lit);
  assert.equal(lit.lightSourceIndex, -1, 'a stolen torch in hand goes out with it');
  assert.deepEqual(stolenSeized({ items: [blade()] }), { ids: [], n: 0 });
});

test("only a guilty exit takes: an acquittal, a guild's rescue and a warning take nothing, nor anything where the page holds the law (mutants: an exit not read; the switch not read)", (t) => {
  t.after(free);
  holdGroups(['law']);
  const save = () => ({ items: [blade({ uid: 'a'.repeat(16), stolen: true })] });
  for (const o of ['prison', 'released', 'banished', 'executed']) assert.deepEqual(lawSeized(save(), { o }), ['a'.repeat(16)], o);
  for (const o of ['free', 'rescued', 'warned', 'fined']) assert.equal(lawSeized(save(), { o }), null, o);
  holdGroups([]);
  assert.equal(lawSeized(save(), { o: 'prison' }), null);
});

test("a guilty plea under law:server and claims on takes the stolen goods at the home and tells the page their ids; an honest page keeps the rest, and a page that kept the stolen piece keeps nothing of it (mutants: the goods not taken; the page not told; the kept piece let stand)", { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', Object.assign(sheetOf(40, 5000), { items: [blade({ stolen: true }), blade()] }));
  const [hot, mine] = X.kept().items;
  assert.ok(hot.uid && mine.uid && hot.stolen === true, JSON.stringify(X.kept().items));
  // a page that clears the mark before its trial: the home's mark stays
  const cleared = await X.checkpoint({ ...X.kept(), items: [{ ...hot, stolen: false }, mine] });
  assert.equal(cleared.items[0].stolen, true, "the theft's mark is the home's");
  await X.crime(CRIMES.Pickpocketing);
  assert.equal((await X.ask('arrest'))?.ok, true);
  const pled = await X.ask('plea', { p: 0 });
  assert.equal(pled?.ok, true, JSON.stringify(pled));
  assert.deepEqual(X.kept().items.map((/** @type {any} */ it) => it.uid), [mine.uid], 'the stolen piece is the court\'s');
  const told = X.ws.all('own').filter((/** @type {any} */ f) => f.x);
  assert.deepEqual(told.map((/** @type {any} */ f) => [f.x, f.xs]), [[[hot.uid], undefined]], 'told as a numbered change, no save\'s settle');
  // the cheating page that kept it: dropped at its checkpoint
  const kept = await X.checkpoint({ ...X.kept(), items: [hot, mine] });
  assert.deepEqual(kept.items.map((/** @type {any} */ it) => it.uid), [mine.uid]);
});

test("a trial left before its plea: the home's own sentence takes the stolen goods as the court's would (mutants: the sentence takes nothing)", { skip }, async (t) => {
  t.after(free);
  const X = await courtHome('law:server', Object.assign(sheetOf(40, 5000), { items: [blade({ stolen: true }), blade()] }));
  const [hot, mine] = X.kept().items;
  await X.crime(CRIMES.Pickpocketing);
  assert.equal((await X.ask('arrest'))?.ok, true);
  await X.home._seat(DUNGEON, true);
  await X.home.work;
  assert.equal(X.ws.all('sentenced').length, 1);
  assert.deepEqual(X.kept().items.map((/** @type {any} */ it) => it.uid), [mine.uid]);
  assert.ok(X.ws.all('own').some((/** @type {any} */ f) => f.x?.includes(hot.uid)));
});

test("a counter's piece the stock judged stolen carries the theft's mark the home holds, though the page sent it unmarked (mutants: the arrival not marked)", async (t) => {
  t.after(() => holdAllSkills(false));
  const A = await standHome('on', { items: [], goldPieces: 100_000 });
  A.env.OWN_MODE = 'skills:server';
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  await A.home._seat('interior:m4242.7', true);
  await A.send({ t: 'roll', q: 1, s: [{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }] });
  const piece = A.ws.last('rolled').ls[0].find((/** @type {any} */ it) => !stacks(it));
  const was = Math.random;
  Math.random = () => 0.99;
  try {
    await A.send({ t: 'steal', q: 2, k: 'shop', ps: [{ ...stockAskOf(piece), at: 'shelf:1' }] });
  } finally {
    Math.random = was;
  }
  assert.equal(A.ws.last('stole')?.caught, false, JSON.stringify(A.ws.last('stole')));
  await A.send({ t: 'pack', q: 3, as: [{ i: '0'.repeat(15) + '3', k: 'find', it: { ...piece }, at: 'shelf:1' }] });
  const uid = A.ws.last('packed').rs[0].uid;
  assert.match(uid ?? '', /^[0-9a-f]{16}$/);
  const save = await A.checkpoint({ ...A.kept(), items: [{ ...piece, uid }] });
  assert.equal(save.items.find((/** @type {any} */ it) => it.uid === uid)?.stolen, true, 'stolen, as the stock judged it');
});
