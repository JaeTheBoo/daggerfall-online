// The Wagon Yard's paid mend, played under `claims on` through the real home, vault, account service and judge: the
// yard's wright asked through the page's own door (systems/wagon/yardMend.js), the gold the home's change, and the
// wagon's rise to whole one the home was paid for (pieceBook.js mendsPaid). A bot that mends its wagon with no act,
// pays under the wright's price, names a piece that is no wagon, pays with gold it has not got, asks from a dungeon,
// or rises a second time on one mend is set back to the wear the home holds.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { setActHome } from '../../src/systems/realmActs.js';
import { setDeathHome } from '../../src/systems/deathPenalty.js';
import { yardMend } from '../../src/systems/wagon/yardMend.js';
import { newWagonItem, isWagonItem } from '../../src/systems/wagon/wagonKinds.js';
import { mendPrice } from '../../src/systems/wagon/wagonUpkeep.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { weaponOfMaterial } from '../../src/combat/enemyEquipment.js';
import { cellSeated } from '../../src/net/realm/actKinds.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const TOWN = 'town:m233992630';
/** The road's cell Gothway Garrison's street stands in, where the world seats a page at its yard, and a cell past the Bay. */
const GOTHWAY_STREET = 'world:11,10';
const PAST_BAY_CELL = 'world:75,18';
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const wagonAt = (/** @type {number} */ c) => {
  const w = mintCondition(setItemFields(newWagonItem('openWagon')));
  w.currentCondition = c;
  return w;
};

/** A traveller with a half-worn wagon and a worn blade, held by a home under `claims` with the real judge, seated at `seat`. */
async function yardHome(claims = 'on', { gold = 10_000, seat = TOWN } = {}) {
  const sword = weaponOfMaterial(120, 1);
  sword.currentCondition = Math.round(sword.maxCondition * 0.4);
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: gold, items: [wagonAt(700), sword] });
  const A = await standHome(claims, snapshotPlayer(sheet));
  claimModeNow(A.env);
  A.env.GS_JUDGE_KEY = 'k'.repeat(40);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => Response.json(judgeBody(new Uint8Array(await req.arrayBuffer()), /** @type {any} */ (judgeCtx)).body) };
  await A.home._seat(seat, true);
  const kept = A.kept();
  const wagon = kept.items.find((/** @type {any} */ it) => isWagonItem(it));
  const blade = kept.items.find((/** @type {any} */ it) => it.group === 'Weapons');
  let n = 0;
  const ask = async (/** @type {string} */ k, /** @type {any} */ a) => {
    n += 1;
    await A.send({ t: 'do', n, k, a: { ...a, i: (1000 + n).toString(16).padStart(16, '0') } });
    await settle();
    return A.ws.all('did').find((/** @type {any} */ f) => f.n === n);
  };
  let q = 0;
  const pack = async (/** @type {any} */ frame) => {
    await A.send({ t: 'pack', q: ++q, n: 0, ...frame });
    return A.ws.last('packed');
  };
  return { ...A, wagon, blade, ask, pack, price: mendPrice(wagon) };
}

test("the Wagon Yard's mend played under claims on: asked through the page's door, paid by the home's change, the wagon whole, and the rise kept through the next checkpoint (mutants: the yard's mend unpaid; the page paying for itself)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    setDeathHome(null);
  });
  const X = await yardHome('on');
  assert.ok(X.price > 0 && X.wagon.uid, 'a half-worn wagon with its id');
  let m = 100;
  const session = {
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settled) => {
      m += 1;
      await X.send({ t: 'do', n: m, k, a });
      await settle();
      return settled(X.ws.all('did').find((/** @type {any} */ f) => f.n === m), false);
    },
  };
  // the session a page under claims on hands its acts and its purse (scenes/realmHomeHost.js)
  setActHome(session, {});
  setDeathHome(session);
  const entity = { isPlayer: true, items: structuredClone(X.kept().items), goldPieces: X.kept().goldPieces };
  const pageWagon = entity.items.find((/** @type {any} */ it) => it.uid === X.wagon.uid);
  let after = 0;
  const r = await yardMend(entity, pageWagon, X.price, () => (after += 1));
  assert.deepEqual(r, { ok: true, text: '' }, JSON.stringify(X.ws.all('did')));
  assert.deepEqual([pageWagon.currentCondition, after], [pageWagon.maxCondition, 1], 'the page mended the wagon on the yes');
  assert.equal(X.kept().goldPieces, 10_000 - X.price, "the wright's price came off the gold the home holds");
  // the wagon told whole is the act's rise: no rule speaks, and the checkpoint keeps it
  const told = await X.pack({ ws: [[X.wagon.uid, pageWagon.maxCondition]] });
  assert.deepEqual([told.ok, told.ws, X.home.held.flags ?? null], [true, undefined, null], JSON.stringify(told));
  const save = await X.checkpoint({ ...X.kept(), items: entity.items });
  assert.equal(save.items.find((/** @type {any} */ it) => it.uid === X.wagon.uid).currentCondition, pageWagon.maxCondition, 'the mend stands');
});

test('a bot at the Wagon Yard is set back: a wagon mended with no act, a price under the wright\'s, a piece that is no wagon, gold it has not got, an ask from a dungeon, a second rise on one mend (mutants: the floor unread; the wagon unchecked; the gold unchecked; the mend not spent)', { skip }, async () => {
  const X = await yardHome('on');
  const whole = X.wagon.maxCondition;
  // mended with no act at all: the home's wear comes back
  assert.deepEqual((await X.pack({ ws: [[X.wagon.uid, whole]] })).ws, [[X.wagon.uid, 700]], 'no act, no mend');
  // a price under the wright's own, and a wagon whole for nothing: refused, and the wagon set back still
  assert.equal((await X.ask('wagonMend', { u: X.wagon.uid, g: X.price - 1 }))?.ok, false, 'under the price');
  assert.equal((await X.ask('wagonMend', { u: X.wagon.uid, g: 0 }))?.ok, false, 'free');
  assert.deepEqual((await X.pack({ ws: [[X.wagon.uid, whole]] })).ws, [[X.wagon.uid, 700]]);
  // the wright's price paid for a blade: no wagon, no mend, and the blade set back
  assert.equal((await X.ask('wagonMend', { u: X.blade.uid, g: X.price }))?.ok, false, 'a blade is no wagon');
  assert.deepEqual((await X.pack({ ws: [[X.blade.uid, X.blade.maxCondition]] })).ws, [[X.blade.uid, X.blade.currentCondition]]);
  // a piece the save does not hold
  assert.equal((await X.ask('wagonMend', { u: 'f'.repeat(16), g: X.price }))?.ok, false, 'no such piece');
  assert.equal(X.kept().goldPieces, 10_000, 'no refusal took gold');
  // paid once: one rise to whole, and the next is the page's word
  assert.equal((await X.ask('wagonMend', { u: X.wagon.uid, g: X.price }))?.ok, true);
  assert.equal((await X.pack({ ws: [[X.wagon.uid, whole]] })).ws, undefined, 'the paid mend');
  await X.pack({ ws: [[X.wagon.uid, 900]] });
  assert.deepEqual((await X.pack({ ws: [[X.wagon.uid, whole]] })).ws, [[X.wagon.uid, 900]], 'one mend, one rise');
  // a purse short of the price
  const P = await yardHome('on', { gold: 10 });
  assert.equal((await P.ask('wagonMend', { u: P.wagon.uid, g: P.price }))?.ok, false, 'too poor');
  assert.deepEqual((await P.pack({ ws: [[P.wagon.uid, whole]] })).ws, [[P.wagon.uid, 700]]);
  // asked from a dungeon: no street seat, no act
  const D = await yardHome('on', { seat: 'dungeon:m233992630' });
  assert.equal((await D.ask('wagonMend', { u: D.wagon.uid, g: D.price }))?.ok, false, 'a dungeon has no yard');
  assert.equal(D.kept().goldPieces, 10_000);
});

test("the Wagon Yard's mend asked from a town's street, the road's cell the world seats it in, on the Bay and past it (mutants: the mend seated only in a town room)", { skip }, async () => {
  assert.ok(cellSeated('wagonMend'), 'the page says its place before it asks');
  for (const street of [GOTHWAY_STREET, PAST_BAY_CELL]) {
    const S = await yardHome('on', { seat: street });
    const r = await S.ask('wagonMend', { u: S.wagon.uid, g: S.price });
    assert.equal(r?.ok, true, `${street}: ${JSON.stringify(r)}`);
    assert.equal(S.kept().goldPieces, 10_000 - S.price, `${street}: the price came off the held gold`);
    assert.equal((await S.pack({ ws: [[S.wagon.uid, S.wagon.maxCondition]] })).ws, undefined, `${street}: the paid mend`);
  }
});
