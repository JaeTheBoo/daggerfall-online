// A theft the stock caught is a crime the home keeps where it holds the legal standing (`law:server`;
// server/src/homeLaw.js lawCaught): the counter's shoplift rolled by the game server's own stock, seen or not, in the
// shop the character sits in. A theft unseen is no crime, and where the page holds the standing nothing is kept.
// Over the real vault, account service and the game server's stock; the home's state and sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { holdGroups } from '../../src/net/realm/heldGroups.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH, stockAskOf } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { CRIMES } from '../../src/systems/crimes.js';
import { lawOf } from '../../server/src/homeLaw.js';
import { standHome } from '../homeHarness.mjs';

const SHOP = 'interior:m4242.7';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };

/** A home under `mode`, its character seated in a shop whose stock the game server's own code rolls. */
async function homeIn(/** @type {string} */ mode) {
  const A = await standHome('on', { items: [], goldPieces: 100_000 });
  A.env.OWN_MODE = mode;
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  await A.home._seat(SHOP, true);
  return A;
}
/** A theft of `piece` off the shelf with the stock's dice at `roll`: 0.99 is never seen, 0 always. */
const steal = async (/** @type {any} */ A, /** @type {number} */ q, /** @type {any} */ piece, roll) => {
  const was = Math.random;
  Math.random = () => roll;
  try {
    await A.send({ t: 'steal', q, k: 'shop', ps: [{ ...stockAskOf(piece), at: 'shelf:1' }] });
  } finally {
    Math.random = was;
  }
  return A.ws.last('stole');
};
const shelfPiece = async (/** @type {any} */ A) => {
  await A.send({ t: 'roll', q: 1, s: [SHELF] });
  return A.ws.last('rolled').ls[0].find((/** @type {any} */ it) => !stacks(it));
};

test('law:server: a theft the stock caught is a Theft kept with the shop it was done in; one unseen is none', async (t) => {
  t.after(() => {
    holdAllSkills(false);
    holdGroups([]);
  });
  const A = await homeIn('skills:server,law:server');
  const piece = await shelfPiece(A);
  assert.ok(piece, 'an armorer\'s shelf holds a single piece');
  assert.deepEqual([(await steal(A, 2, piece, 0.99)).caught, lawOf(A.home.held)?.c], [false, undefined], 'unseen, no crime');
  const seen = await steal(A, 3, (await shelfPiece(A)) ?? piece, 0);
  assert.equal(seen.caught, true, JSON.stringify(seen));
  assert.deepEqual([lawOf(A.home.held)?.c, lawOf(A.home.held)?.s], [CRIMES.Theft, SHOP]);
});

test('where the page holds the legal standing a caught theft keeps nothing on the home (the setting\'s default)', async (t) => {
  t.after(() => holdAllSkills(false));
  const A = await homeIn('skills:server');
  const piece = await shelfPiece(A);
  assert.equal((await steal(A, 2, piece, 0)).caught, true);
  assert.equal(lawOf(A.home.held), null);
});
