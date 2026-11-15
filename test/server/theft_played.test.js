// A theft played through under `ownMode` `skills:server`: the page's own trade window (ui/native/nativeTrade.js) and
// cupboard close (systems/cupboardTheft.js) over the page's theft door (systems/stockTheft.js), a real home and the
// real stock. The window rolls nothing: it acts out the server's roll, which here differs from the one the page would
// make, and the home gives the Pickpocket. With no stock to ask, the window rolls as it always did.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { NativeTradeWindow, stealSuccessText, stealFailureText } from '../../src/ui/native/nativeTrade.js';
import { setStockHome } from '../../src/systems/stockLists.js';
import { setPracticeHome } from '../../src/systems/practiceDoor.js';
import { cupboardTheft } from '../../src/systems/cupboardTheft.js';
import { readTheftAnswer } from '../../src/net/realm/theftLaw.js';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4242.7';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
const told = (/** @type {any} */ X) => X.ws.all('own').reduce((n, /** @type {any} */ f) => n + (f.u?.[SKILLS.Pickpocket] ?? 0), 0);

/** A character in a shop under skills:server, its home asking a real stock, and the page's session to that home. */
async function seated() {
  const H = await standHome('on', { items: [], goldPieces: 100_000 });
  H.env.OWN_MODE = 'skills:server';
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  H.env.GS_JUDGE_KEY = 'k'.repeat(32);
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  await H.home._seat(SHOP, true);
  let q = 0;
  const session = {
    roll: async (/** @type {any[]} */ s) => {
      await H.send({ t: 'roll', q: ++q, s });
      return H.ws.last('rolled');
    },
    steal: async (/** @type {string} */ k, /** @type {any[]} */ ps) => {
      await H.send({ t: 'steal', q: ++q, k, ps });
      return readTheftAnswer(H.ws.last('stole'));
    },
  };
  return { H, session };
}

/** The trade window at the shop's counter, its thief so deft the page would never see a theft caught. */
function counter(/** @type {any[]} */ shelf) {
  const said = [];
  const pack = [];
  let crimes = 0;
  const w = new NativeTradeWindow({
    mode: 'Buy', shelfItems: () => shelf, packItems: () => pack, otherItems: () => [], isEquipped: () => false,
    accepts: () => true, enchanted: () => false,
    priceCtx: () => ({ quality: 10, priceAdjustment: 1, skills: {} }),
    gold: () => 10000, rows: () => [], weight: () => ({ carriedWeightKg: 0, maxEncumbranceKg: 500 }), commit: () => true,
    icons: { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() },
    entity: { stats: { strength: 50 } }, pickpocketSkill: () => 200,
    tallyPickpocket: () => {}, tallyCrimeGuild: () => {}, crimeTheft: () => crimes++, spawnCityGuards: () => {},
    say: (/** @type {string} */ line) => said.push(line),
  });
  return { w, said, pack, crimes: () => crimes };
}
/** A press of Steal with every die at `roll`, the window's and the stock's, until the answer is acted out. */
async function press(/** @type {any} */ w, /** @type {number} */ roll, between = () => {}) {
  const was = Math.random;
  Math.random = () => roll;
  try {
    w._pickRemote(0);
    w._doSteal();
    between();
    await settle();
  } finally {
    Math.random = was;
  }
}

test('a counter theft played: the window acts out the server\'s roll, never its own, and the home gives Pickpocket (mutants: the page rolls anyway)', async (t) => {
  const { H, session } = await seated();
  t.after(() => {
    setStockHome(null);
    setPracticeHome(false);
    holdAllSkills(false);
  });
  setStockHome(session, { gender: 'male' }, { later: (fn) => fn() });
  setPracticeHome(true);
  const piece = (await session.roll([SHELF])).ls[0].find((/** @type {any} */ it) => !stacks(it));
  // the page's thief (200) would get away at a die of 0.06; the home's, at its own Pickpocket, is caught
  const a = counter([structuredClone(piece)]);
  await press(a.w, 0.06);
  assert.deepEqual([a.said, a.crimes(), a.pack.length, told(H)], [[stealFailureText()], 1, 0, 1], 'caught, as the server rolled it');
  // at 0.99 nobody sees it: the piece is the character's, and the attempt earned Pickpocket again
  const b = counter([structuredClone(piece)]);
  await press(b.w, 0.99);
  assert.deepEqual([b.said, b.crimes(), b.pack.length, told(H)], [[stealSuccessText()], 0, 1, 2]);
  assert.equal(b.pack[0].stolen, true, 'marked stolen');
  // the stolen piece arrives at the home for nothing
  await H.send({ t: 'pack', q: 90, as: [{ i: U(90), k: 'find', it: b.pack[0], at: 'shelf:1' }] });
  assert.deepEqual([typeof H.ws.last('packed').rs[0].uid, H.ws.last('packed').rs[0].cost], ['string', undefined]);
});

test('a counter theft whose window shuts before the answer: unseen, the lot still reaches the pack; caught, it is back on the shelf (mutants: a shut window drops the answer)', async (t) => {
  const { H, session } = await seated();
  t.after(() => {
    setStockHome(null);
    setPracticeHome(false);
    holdAllSkills(false);
  });
  setStockHome(session, { gender: 'male' }, { later: (fn) => fn() });
  setPracticeHome(true);
  const singles = (await session.roll([SHELF])).ls[0].filter((/** @type {any} */ it) => !stacks(it));
  assert.ok(singles.length >= 2, "an armorer's shelf holds two single pieces");
  const a = counter([structuredClone(singles[0])]);
  await press(a.w, 0.99, () => a.w._close());
  assert.deepEqual([a.pack.length, a.w.basket.length, a.said], [1, 0, [stealSuccessText()]], "the pieces the server gave up are the thief's");
  const shelf = [structuredClone(singles[1])];
  const b = counter(shelf);
  await press(b.w, 0, () => b.w._close());
  assert.deepEqual([b.pack.length, shelf.length, b.crimes()], [0, 1, 1], 'caught: on the shelf again, and the crime stands');
});

test('a counter theft with no stock to ask: the window rolls it as it always did', async (t) => {
  t.after(() => setPracticeHome(false));
  setStockHome(null);
  setPracticeHome(true);
  const a = counter([{ group: 'Weapons', templateIndex: 1, value: 100, weight: 2, stackCount: 1 }]);
  await press(a.w, 0.06);
  assert.deepEqual([a.said, a.crimes(), a.pack.length], [[stealSuccessText()], 0, 1]);
});

test('a cupboard shut on a stranger\'s piece, played: the server rolls whether the thief was seen, and the host is handed nothing to roll (mutants: the page rolls anyway)', async (t) => {
  const { H, session } = await seated();
  t.after(() => {
    setStockHome(null);
    setPracticeHome(false);
    holdAllSkills(false);
  });
  setStockHome(session, { gender: 'male' }, { later: (fn) => fn() });
  setPracticeHome(true);
  let cupboard = [];
  let at = -1;
  for (let i = 0; i < 6 && !cupboard.length; i++) {
    cupboard = (await session.roll([{ k: 'house', i, bt: BUILDING_TYPES.House1 }])).ls[0];
    at = i;
  }
  const piece = cupboard[0];
  await H.send({ t: 'pack', q: 80, as: [{ i: U(80), k: 'find', it: piece, ...(stacks(piece) ? { n: piece.stackCount ?? 1 } : {}), at: `house:${at}` }] });
  const player = { crimeCommitted: 0 };
  let guards = 0;
  const was = Math.random;
  Math.random = () => 0.99;
  try {
    const out = cupboardTheft(player, { spawnCityGuards: () => guards++ }, { basket: [piece], pickpocketSkill: 0, shopQuality: 10 });
    assert.equal(out, null, 'the host acts nothing out: the server answers');
    await settle();
  } finally {
    Math.random = was;
  }
  assert.deepEqual([guards, told(H)], [0, 1], 'unseen: no guards, and Pickpocket from the home');
});
