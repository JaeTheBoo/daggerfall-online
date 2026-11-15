// A counter's mend at a character's home (src/net/realm/pieceBook.js mendsPaid, wearVerdict, packSettled): a repair
// the judge priced lets each piece it named rise to its whole once, wherever the home holds the item rules; and while
// the home holds every skill (`ownMode` `skills:server`), a piece left at a counter rises by that act alone, so a mend
// no act paid for is set back even where the home only watches the rest of the wear. Played through the real home,
// vault, account service and judge; the home's state and sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { NativeTradeWindow } from '../../src/ui/native/nativeTrade.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { leaveForRepair } from '../../src/systems/repairService.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** A building of a Bay town, where the judge reads the shop's quality off the files. */
const SHOP_KEY = 266 + 3 * 0x1000000;
const SHOP = `interior:m233992630.${SHOP_KEY}`;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const sword = (/** @type {number} */ n, /** @type {object} */ more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, value: 20_000, currentCondition: 40, maxCondition: 100, stackCount: 1, uid: U(n), ...more });
/** A blade left at the shop's counter, as the trade window books a job (repairService.js leaveForRepair). */
const atCounter = (/** @type {number} */ n) => {
  const it = sword(n);
  leaveForRepair(it, SHOP_KEY, 0, 60);
  return it;
};
const wearOf = (/** @type {any} */ save, /** @type {string} */ uid) =>
  [...(save.items ?? []), ...(save.otherItems ?? [])].find((it) => it.uid === uid)?.currentCondition;
/** The pieces put back by each numbered change told the page, as [id, wear]. */
const putBack = (/** @type {any} */ X) => X.ws.all('own').flatMap((/** @type {any} */ f) => (f.b ?? []).map((it) => [it.uid, it.currentCondition]));

/** A home under claims `claims` and `mode`, holding `items` and `other`, seated in the shop, the real judge behind it. */
async function homeIn(/** @type {string} */ claims, /** @type {string | undefined} */ mode, items = /** @type {any[]} */ ([]), other = /** @type {any[]} */ ([])) {
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 10_000, items, otherItems: other });
  const A = await standHome(claims, snapshotPlayer(sheet));
  if (mode) A.env.OWN_MODE = mode;
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(SHOP, true);
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { ...a, i: U(1000 + n) } });
    await settle();
    return A.ws.all('did').find((f) => f.n === n);
  };
  let q = 0;
  const pack = async (/** @type {any} */ frame) => {
    await A.send({ t: 'pack', q: ++q, n: 0, ...frame });
    return A.ws.last('packed');
  };
  return { ...A, ask, pack };
}

test('a mend the repair act paid for rises to whole where the home holds the item rules, once (mutants: the mend not kept; the mend not spent)', { skip }, async (t) => {
  t.after(() => holdAllSkills(false));
  const X = await homeIn('on', 'skills:server', [sword(1), sword(2)]);
  assert.equal((await X.ask('repair', { u: [U(1)], g: 500 }))?.ok, true);
  // the counter mended the blade: its wear told whole is the act's own rise, with no rule speaking
  const first = await X.pack({ ws: [[U(1), 100]] });
  assert.deepEqual([first.ok, first.ws, X.home.held.flags ?? null], [true, undefined, null], JSON.stringify(first));
  // worn again and risen again with nothing paid: the mend was one, and the rise is refused with the home's wear
  await X.pack({ ws: [[U(1), 70]] });
  const again = await X.pack({ ws: [[U(1), 100]] });
  assert.deepEqual(again.ws, [[U(1), 70]], 'a second rise is no mend paid');
  // the other blade, never paid for, keeps its wear through a checkpoint that says it is whole
  const save = await X.checkpoint({ ...X.kept(), items: X.kept().items.map((it) => (it.uid === U(2) ? { ...it, currentCondition: 100 } : it)) });
  assert.equal(wearOf(save, U(2)), 40);
});

test('a checkpoint carries a paid mend through where the home holds the item rules (mutants: the checkpoint\'s mend not read)', { skip }, async (t) => {
  t.after(() => holdAllSkills(false));
  const X = await homeIn('on', 'skills:server', [sword(1)]);
  assert.equal((await X.ask('repair', { u: [U(1)], g: 500 }))?.ok, true);
  const save = await X.checkpoint({ ...X.kept(), items: X.kept().items.map((it) => (it.uid === U(1) ? { ...it, currentCondition: 100 } : it)) });
  assert.equal(wearOf(save, U(1)), 100, 'the mend stands');
  assert.deepEqual(putBack(X), [], 'and nothing is put back');
});

test('where every skill is held, a piece left at a counter rises by the act alone: unpaid, it is set back even where the home only watches (mutants: the counter not read; the set back not told)', { skip }, async (t) => {
  t.after(() => holdAllSkills(false));
  const X = await homeIn('log', 'skills:server', [sword(2)], [atCounter(1)]);
  // the job is done with no act asked: the wear told is refused, with the home's
  const told = await X.pack({ ws: [[U(1), 100]] });
  assert.deepEqual(told.ws, [[U(1), 40]], JSON.stringify(told));
  // and a checkpoint that says it anyway keeps the home's wear, the page told by a numbered change
  const save = await X.checkpoint({ ...X.kept(), otherItems: X.kept().otherItems.map((it) => ({ ...it, currentCondition: 100 })) });
  assert.equal(wearOf(save, U(1)), 40);
  assert.deepEqual(putBack(X), [[U(1), 40]]);
  // a blade paid for at the confirm and then left at the counter: its job's rise stands
  assert.equal((await X.ask('repair', { u: [U(2)], g: 500 }))?.ok, true);
  const left = X.kept().items.find((/** @type {any} */ it) => it.uid === U(2));
  leaveForRepair(left, SHOP_KEY, 0, 60);
  await X.checkpoint({ ...X.kept(), items: X.kept().items.filter((/** @type {any} */ it) => it.uid !== U(2)), otherItems: [...X.kept().otherItems, left] });
  const paid = await X.pack({ ws: [[U(2), 100]] });
  assert.equal(paid.ws, undefined, 'a paid mend is the act\'s rise');
});

test('under page the counter\'s mend is the page\'s word as before: taken and counted where the home only watches', { skip }, async () => {
  const X = await homeIn('log', undefined, [], [atCounter(1)]);
  const told = await X.pack({ ws: [[U(1), 100]] });
  assert.deepEqual([told.ws, X.home.held.flags], [undefined, { 'log-item-wear': 1 }]);
});

test("the trade window's repair played where the home holds every skill and the item rules: asked, paid, mended, and the mend stands at the next checkpoint (mutants: the mend not kept)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    holdAllSkills(false);
  });
  const X = await homeIn('on', 'skills:server', [sword(1)]);
  let n = 100;
  setActHome({
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      n += 1;
      await X.send({ t: 'do', n, k, a });
      await settle();
      return settled(X.ws.all('did').find((f) => f.n === n), false);
    },
  }, {});
  const blade = sword(1);
  const w = new NativeTradeWindow({
    mode: 'Repair', shelfItems: () => [], packItems: () => [blade], otherItems: () => [blade], isEquipped: () => false,
    accepts: () => true, enchanted: () => false,
    priceCtx: () => ({ quality: 10, priceAdjustment: 1000, skills: {} }),
    gold: () => 10_000, rows: () => [], weight: () => ({ carriedWeightKg: 0, maxEncumbranceKg: 500 }),
    commit: (/** @type {string} */ _mode, /** @type {any[]} */ lot) => {
      for (const it of lot) it.currentCondition = it.maxCondition;
    },
    icons: { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() },
    entity: { stats: { strength: 50 } }, say: () => {},
  });
  w._confirm(700);
  await settle();
  await settle();
  assert.equal(blade.currentCondition, 100, 'the window mended the blade on the yes');
  const save = await X.checkpoint({ ...X.kept(), items: [{ ...X.kept().items.find((it) => it.uid === U(1)), currentCondition: blade.currentCondition }] });
  assert.equal(wearOf(save, U(1)), 100, 'the home keeps the mend it was paid for');
  assert.deepEqual(putBack(X), []);
});
