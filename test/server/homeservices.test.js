// A counter's paid repair and identification, played through a character's home and the real judge: the act names the
// save's own pieces, the judge holds its price to the floor it reads off them at the shop's quality, and the home
// takes the gold as its own change. Under `ownMode` `skills:server` each deal gives Mercantile once, a lot's later
// parts none; under `page` the gold is the home's all the same and the page counts Mercantile itself. The home's state
// and sockets are fakes; the vault, the account service and the judge are real.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { judgeSetup, judgeBody } from '../../game-server/src/actVerdict.js';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createRegularMagicItem } from '../../src/systems/loot/loot.js';
import { setItemFields, mintCondition } from '../../src/systems/item/itemTemplates.js';
import { fakeMagicTemplates, seeded } from '../honestItems.mjs';
import { serviceFloor } from '../../src/systems/tradeActs.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { claimModeNow } from '../../server/src/characterHome.js';
import { standHome } from '../homeHarness.mjs';
import { NativeTradeWindow } from '../../src/ui/native/nativeTrade.js';
import { setActHome } from '../../src/systems/realmActs.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const judgeCtx = skip ? null : await judgeSetup({ arena2: ARENA2 });
const MERC = SKILLS.Mercantile;
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** A building of a Bay town (the inn of homeseats_played), where the judge reads the shop's quality off the files. */
const SHOP = `interior:m233992630.${266 + 3 * 0x1000000}`;
const settle = async () => {
  for (let n = 0; n < 40; n++) await new Promise((r) => setImmediate(r));
};
/** The uses of slot `i` each numbered change told the page. */
const told = (/** @type {any} */ X, /** @type {number} */ i) => X.ws.all('own').reduce((n, /** @type {any} */ f) => n + (f.u?.[i] ?? 0), 0);
/** A regular magic item as the world mints it, unknown, under id `n` (honestItems.mjs): the law holds it lawful. */
const magic = (/** @type {number} */ n) => Object.assign(mintCondition(setItemFields(createRegularMagicItem(fakeMagicTemplates(), 10, 'male', seeded(n)))), { isIdentified: false, uid: U(n) });
const sword = (/** @type {number} */ n, /** @type {object} */ more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, value: 20_000, currentCondition: 40, maxCondition: 100, stackCount: 1, uid: U(n), ...more });

/** A home under `mode`, holding `items`, its character seated in the shop, the real judge behind it. */
async function homeIn(/** @type {string | undefined} */ mode, items = /** @type {any[]} */ ([])) {
  // a save the judge reads: a whole character, as homeseats_played's
  const sheet = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }), { goldPieces: 10_000, items });
  const A = await standHome('on', snapshotPlayer(sheet));
  if (mode) A.env.OWN_MODE = mode;
  // the modes as the home's next frame reads them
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
  return { ...A, ask };
}

test('a repair and an identification: the save\'s own pieces, a price over the judge\'s floor, the gold the home\'s, Mercantile once a deal (mutants: the pieces not read; the floor not read; the gold not taken; the use not given; a later part\'s use)', { skip }, async (t) => {
  t.after(() => holdAllSkills(false));
  // a piece the counter identifies is a lawful one, which the home lays known with the judge's answer
  const ring = magic(5);
  const X = await homeIn('skills:server', [sword(1), sword(2, { currentCondition: 100 }), ring]);
  const gold = () => X.kept().goldPieces;
  const floor = serviceFloor('repair', [sword(1)], 1, 0, 0);
  assert.ok(floor > 0, `a damaged longsword's repair has a floor: ${floor}`);
  // a piece the save holds not, one undamaged, and a price under the floor are refused, and nothing is paid
  const refusals = [
    await X.ask('repair', { u: [U(9)], g: 500 }),
    await X.ask('repair', { u: [U(2)], g: 500 }),
    await X.ask('repair', { u: [U(1)], g: 0 }),
    await X.ask('repair', { u: [U(1)], g: 20_000 }),
  ];
  assert.deepEqual(refusals.map((d) => d?.ok), [false, false, false, false], JSON.stringify(refusals));
  assert.equal(gold(), 10_000, 'nothing paid');
  assert.equal(told(X, MERC), 0, 'and no use given');
  // the counter's own price for the sword: paid, from the save, and one use
  const did = await X.ask('repair', { u: [U(1)], g: 500 });
  assert.equal(did?.ok, true, JSON.stringify(did));
  assert.equal(gold(), 9_500, 'the home took the price');
  assert.equal(told(X, MERC), 1, 'Mercantile once for the deal');
  // a lot's later part pays, and gives no use of its own
  const part = await X.ask('identify', { u: [U(5)], g: 400, x: 1 });
  assert.equal(part?.ok, true, JSON.stringify(part));
  assert.equal(gold(), 9_100);
  assert.equal(X.kept().items.find((/** @type {any} */ it) => it.uid === U(5))?.isIdentified, true, 'and the piece is known at the home');
  assert.equal(told(X, MERC), 1, 'a later part earns none');
});

test('under page a service\'s gold is still the home\'s, and the page counts Mercantile itself', { skip }, async (t) => {
  t.after(() => holdAllSkills(false));
  const X = await homeIn(undefined, [sword(1)]);
  const did = await X.ask('repair', { u: [U(1)], g: 300 });
  assert.equal(did?.ok, true, JSON.stringify(did));
  assert.equal(X.kept().goldPieces, 9_700);
  assert.equal(told(X, MERC), 0, 'no use from the home');
});

test("the trade window's repair played: confirmed, it asks the home, and its deal runs on the yes with the home's price taken (mutants: the window does not ask)", { skip }, async (t) => {
  t.after(() => {
    setActHome(null);
    holdAllSkills(false);
  });
  const X = await homeIn('skills:server', [sword(1)]);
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
  /** @type {any[]} */
  const deals = [];
  const w = new NativeTradeWindow({
    mode: 'Repair', shelfItems: () => [], packItems: () => [blade], otherItems: () => [blade], isEquipped: () => false,
    accepts: () => true, enchanted: () => false,
    priceCtx: () => ({ quality: 10, priceAdjustment: 1000, skills: {} }),
    gold: () => 10_000, rows: () => [], weight: () => ({ carriedWeightKg: 0, maxEncumbranceKg: 500 }),
    commit: (/** @type {string} */ mode, /** @type {any[]} */ lot, /** @type {number} */ g) => {
      deals.push([mode, lot.map((it) => it.uid), g]);
      for (const it of lot) it.currentCondition = it.maxCondition;
    },
    icons: { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() },
    entity: { stats: { strength: 50 } }, say: () => {},
  });
  w._confirm(700);
  await settle();
  await settle();
  assert.deepEqual(deals, [['Repair', [U(1)], 700]], 'the deal ran once, on the yes');
  assert.equal(blade.currentCondition, 100, 'the blade is mended');
  assert.equal(X.kept().goldPieces, 9_300, "the home took the counter's price");
  assert.equal(told(X, MERC), 1, 'and gave Mercantile');
});
