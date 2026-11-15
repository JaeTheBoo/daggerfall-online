// Wagers where the home holds the claims (`claims on`, the law's word `wagers`): a realm character plays a tavern's
// regulars for fun, as its host seats them (scenes/worldModes.js `friendly` where the realm acts), so its purse is
// never staked nor paid and no `wager` is claimed; gold at a card table is the relay's gold table, its stake held by the
// account service and its cash-out signed by the relay. A page that claims a wager's winnings is refused: with no hand,
// again, or larger than any table held, from any seat.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openGambitTableGame } from '../../src/scenes/gambitTableGame.js';
import { tierFor } from '../../src/systems/gambit/gambitPatrons.js';
import { CARD_TABLE_W, CARD_TABLE_D } from '../../src/world/card/cardTableProp.js';
import { setGainHome, gainLeft } from '../../src/systems/gainGate.js';
import { _resetForTests as resetPrefs } from '../../src/systems/uiPrefs.js';
import { xorshift } from '../../tools/kgMeasure.mjs';
import { fakeDoc } from '../decorFakes.mjs';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const FRAME = { centre: [0, 0.8, 0], axisYaw: Math.PI / 2, halfLong: CARD_TABLE_W / 2, halfShort: CARD_TABLE_D / 2 };
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};

/** A realm character's home with the claims held and the law's word `wagers`, and the page's gain gate to it. */
async function realm(gold = 500) {
  const H = await standHome('on', { items: [], goldPieces: gold });
  H.env.STOCK_LAW = 'wagers';
  let q = 0;
  /** @type {any[]} */
  const claims = [];
  const session = {
    gain: async (/** @type {any[]} */ cs, /** @type {number} */ sp) => {
      claims.push(...cs);
      await H.send({ t: 'gain', q: ++q, cs, ...(sp > 0 ? { sp } : {}) });
      return H.ws.last('gained');
    },
  };
  const gained = async (/** @type {any[]} */ cs) => {
    await H.send({ t: 'gain', q: ++q, cs });
    return H.ws.last('gained');
  };
  const entity = { name: 'Ves', items: [], goldPieces: gold };
  return { H, session, entity, claims, gained };
}

test("honest: a realm character plays a regular at The King's Gambit for fun, as its host seats it, and its purse is neither staked nor paid; no wager is claimed", async (t) => {
  resetPrefs();
  const R = await realm();
  setGainHome(R.session, R.entity, { later: (fn) => fn() });
  t.after(() => gainLeft(R.session));
  let now = 0;
  const seed = [...Array(400).keys()].find((s) => tierFor(s).key === 'amateur');
  const renderer = { createMesh: (m) => ({ m }), drawMesh() {}, destroyMesh() {}, uploadTexture() {}, releaseTexture() {} };
  const g = openGambitTableGame({
    doc: fakeDoc(), renderer, entity: R.entity, say() {}, holdCursor: () => () => true, relock() {},
    rand32: xorshift(7), now: () => now, day: () => 100, key: 'town:7', friendly: true, regulars: [{ name: 'Ana', seed, chair: 1 }],
    frame: FRAME, mySeatFeet: [0, 0, -0.9], touch: () => false, onHoldem() {}, onIliac() {}, onStand() {},
  });
  g.press('regular', 0);
  g.press('stake', 2);
  g.press('next');
  g.press('autofill');
  g.press('start');
  assert.equal(g.g.game?.stake, 0, 'the realm plays for fun: nothing staked');
  assert.equal(R.entity.goldPieces, 500);
  g.press('forfeit');
  g.press('forfeit');
  now += 60_000;
  g.frame(now);
  await settle();
  assert.equal(R.entity.goldPieces, 500, 'a forfeit costs nothing');
  assert.deepEqual(R.claims.filter((c) => c.k === 'wager'), [], 'no wager claimed');
  g.close();
});

test('cheats: a wager claimed with no hand, the same claim again, and one past any table are refused under the law; without the word a bare wager is the soft claim it was', async () => {
  const R = await realm(1000);
  const bare = await R.gained([{ i: U(1), k: 'wager', c: 400 }]);
  assert.deepEqual(bare.rs.map((/** @type {any} */ x) => [x.c, x.why]), [[0, 'proof']], 'winnings never staked');
  const again = await R.gained([{ i: U(1), k: 'wager', c: 400 }]);
  assert.equal(again.rs.reduce((/** @type {number} */ n, /** @type {any} */ x) => n + (x.c ?? 0), 0), 0, 'a replay pays nothing');
  const huge = await R.gained([{ i: U(2), k: 'wager', c: 900_000 }]);
  assert.equal(huge.rs.reduce((/** @type {number} */ n, /** @type {any} */ x) => n + (x.c ?? 0), 0), 0, 'more than a table held');
  await R.H.home._seat('dungeon:m187853213', true);
  const below = await R.gained([{ i: U(3), k: 'wager', c: 50 }]);
  assert.equal(below.rs[0].c, 0, 'from a dungeon');
  assert.equal(R.H.home.held.flags['no-proof'] >= 3, true, 'each counted');
  const S = await standHome('on', { items: [], goldPieces: 100 });
  S.env.STOCK_LAW = 'takes';
  await S.send({ t: 'gain', q: 1, cs: [{ i: U(9), k: 'wager', c: 50 }] });
  assert.equal(S.ws.last('gained').rs[0].c, 50, 'the word off: as before');
});
