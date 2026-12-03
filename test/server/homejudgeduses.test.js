// The uses a character's home gives for the acts it judges itself (server/src/homeSkills.js), under `ownMode`
// `skills:server`, where the page's own tally counts nothing: Medical for the hours of each night the home takes
// (DaggerfallRestWindow.TickVitals tallies it once a rested hour), and Mercantile once for each trade it prices
// (DaggerfallTradeWindow's confirmed trade). Under `page` they give nothing, as before: the page counts them itself.
// Over the real vault, account service and the game server's stock; the home's state and sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { NIGHT_MEDICAL_USES, BANDAGE_KEY } from '../../server/src/homeSkills.js';
import { mintCondition, setItemFields } from '../../src/systems/item/itemTemplates.js';
import { BANDAGE_TEMPLATE } from '../../src/systems/roleplayRealismItems/rriRealism.js';
import { standHome } from '../homeHarness.mjs';

const MED = SKILLS.Medical;
const MERC = SKILLS.Mercantile;
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4242.7';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };
const uses = (/** @type {any} */ save, /** @type {number} */ i) => save?.skillUses?.[i] ?? 0;
/** A save with both skill lists whole, as the page writes them. */
const whole = (/** @type {any} */ save) => ({ ...save, skills: Array.from({ length: 35 }, (_, i) => save?.skills?.[i] ?? 0), skillUses: Array.from({ length: 35 }, (_, i) => uses(save, i)) });
/** The uses of slot `i` each numbered change told the page. */
const told = (/** @type {any} */ X, /** @type {number} */ i) => X.ws.all('own').reduce((n, /** @type {any} */ f) => n + (f.u?.[i] ?? 0), 0);

/** A home under `mode`, its character seated in a shop whose stock the game server's own code rolls. */
async function homeIn(/** @type {string | undefined} */ mode, items = /** @type {any[]} */ ([])) {
  const A = await standHome('on', { items, goldPieces: 100_000 });
  if (mode) A.env.OWN_MODE = mode;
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

/** The page's checkpoint after a night: the stamp at its clock, the clock moved on by the night's eight hours. */
const afterNight = (/** @type {any} */ save) => {
  const clock = Math.floor(Number(save.classicMinutes) || 0) + 480;
  return { ...save, classicMinutes: clock, restNightAt: clock };
};

test('skills:server: a night the home takes gives Medical for each of its hours, once; under page none (mutants: the night not read; its hours not counted)', async (t) => {
  t.after(() => holdAllSkills(false));
  for (const mode of ['skills:server', undefined]) {
    const held = mode === 'skills:server';
    const A = await homeIn(mode);
    const base = A.kept();
    const night = afterNight(base);
    await A.checkpoint(night);
    assert.equal(heldOf(A.home.held.heldClock)?.night != null, true, 'the home took the night');
    assert.equal(told(A, MED), held ? NIGHT_MEDICAL_USES : 0, `${mode ?? 'page'}: the night's hours told the page`);
    assert.equal(NIGHT_MEDICAL_USES, 8, 'eight hours, as the held clock adds them');
    // the page applied the change: its next save carries the uses, and the home keeps them
    const page = whole(A.kept());
    page.skillUses[MED] = uses(base, MED) + told(A, MED);
    const kept = await A.checkpoint(page);
    assert.equal(uses(kept, MED), uses(base, MED) + (held ? 8 : 0), 'Medical rose by the night\'s hours');
    // the same stamp again is no night: nothing more
    await A.checkpoint({ ...kept, restNightAt: night.restNightAt });
    assert.equal(told(A, MED), held ? 8 : 0, 'a stamp the home holds already is no second night');
    // a stamp inside the held wait is refused, and gives nothing
    await A.checkpoint(afterNight(A.kept()));
    assert.equal(told(A, MED), held ? 8 : 0, 'a night inside the wait is no night');
  }
});

test('skills:server: a page that writes its Medical high is kept to the home\'s count', async (t) => {
  t.after(() => holdAllSkills(false));
  const A = await homeIn('skills:server');
  const base = whole(A.kept());
  const page = whole(base);
  page.skills[MED] = 100;
  page.skillUses[MED] = 9_000;
  const kept = await A.checkpoint(page);
  assert.deepEqual([kept.skills[MED], uses(kept, MED)], [base.skills[MED], uses(base, MED)]);
  assert.equal(told(A, MED), 0);
});

test('skills:server: a trade the home prices gives Mercantile once, a buy and a sale alike; gold with no sale behind it gives none; under page none (mutants: the buy not read; the sale not read; a sale\'s claim of no room counted)', async (t) => {
  t.after(() => holdAllSkills(false));
  for (const mode of ['skills:server', undefined]) {
    const held = mode === 'skills:server';
    const sword = { group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 };
    const axe = { ...sword, templateIndex: WEAPONS.Battle_Axe };
    const A = await homeIn(mode, [sword, axe]);
    // a buy off the armorer's shelf: one confirmed trade, two pieces
    await A.send({ t: 'roll', q: 1, s: [SHELF] });
    const singles = A.ws.last('rolled').ls[0].filter((/** @type {any} */ it) => !stacks(it));
    await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: singles[0], at: 'shelf:1' }, { i: U(2), k: 'find', it: singles[1], at: 'shelf:1' }] });
    assert.ok(A.ws.last('packed').rs.every((/** @type {any} */ r) => r.cost > 0), JSON.stringify(A.ws.last('packed').rs));
    assert.equal(told(A, MERC), held ? 1 : 0, `${mode ?? 'page'}: a buy is one trade`);
    // a sale at the counter of two pieces, which reach the home over two reads, and its gold in one claim
    const mine = A.kept().items.filter((/** @type {any} */ it) => it.group === 'Weapons' && it.uid && !singles.some((/** @type {any} */ s) => s.uid === it.uid));
    await A.send({ t: 'pack', q: 3, of: [{ uid: mine[0].uid, sold: 1 }] });
    assert.equal(A.ws.last('packed').ok, true);
    await A.send({ t: 'pack', q: 4, of: [{ uid: mine[1].uid, sold: 1 }] });
    assert.equal(told(A, MERC), held ? 1 : 0, 'the pieces alone are no trade yet');
    await A.send({ t: 'gain', q: 5, cs: [{ i: U(5), k: 'sale', c: 10 }] });
    assert.equal(A.ws.last('gained').rs[0].c, 10, JSON.stringify(A.ws.last('gained')));
    assert.equal(told(A, MERC), held ? 2 : 0, 'the sale is one more');
    // a sale's gold past the room its pieces gave waits, and is no trade; nor is gold of another kind
    await A.send({ t: 'gain', q: 6, cs: [{ i: U(6), k: 'sale', c: 999_999 }, { i: U(7), k: 'misc', c: 5 }] });
    assert.equal(A.ws.last('gained').rs.find((/** @type {any} */ r) => r.i === U(6))?.why, 'wait');
    assert.equal(told(A, MERC), held ? 2 : 0, 'gold with no sale behind it is no trade');
  }
});

/** The realism kit's bandage, as it mints one (rriKits.js). */
const bandage = (/** @type {object} */ more) => ({ ...mintCondition(setItemFields({ group: 'UselessItems2', templateIndex: BANDAGE_TEMPLATE })), ...more });

test('skills:server: a realism bandage used up gives Medical once each, one of a stack or the last of them; one the home does not hold, or under page, none (mutants: the bandage not read; any piece a bandage; more than held)', async (t) => {
  t.after(() => holdAllSkills(false));
  for (const mode of ['skills:server', undefined]) {
    const held = mode === 'skills:server';
    const A = await homeIn(mode, [bandage({ stackCount: 3 })]);
    await A.send({ t: 'pack', q: 1, of: [{ key: BANDAGE_KEY, n: 1, used: 1 }] });
    await A.send({ t: 'pack', q: 2, of: [{ key: BANDAGE_KEY, n: 2, used: 1 }] });
    // a fourth: the home held three
    await A.send({ t: 'pack', q: 3, of: [{ key: BANDAGE_KEY, n: 1, used: 1 }] });
    assert.equal(told(A, MED), held ? 3 : 0, 'one use a bandage the home held');
  }
  // the last of them, which the home holds by its id
  const B = await homeIn('skills:server', [bandage({ uid: U(7) })]);
  await B.send({ t: 'pack', q: 1, of: [{ uid: U(7), it: bandage({ uid: U(7) }), used: 1 }] });
  await B.send({ t: 'pack', q: 2, of: [{ uid: U(7), it: bandage({ uid: U(7) }), used: 1 }] });
  assert.equal(told(B, MED), 1, 'used once');
  // a piece that is no bandage, and a stack of another kind, earn nothing
  const blade = { group: 'Weapons', templateIndex: WEAPONS.Dagger, name: 'Dagger', value: 30, maxCondition: 100, currentCondition: 100, uid: U(8) };
  const C = await homeIn('skills:server', [blade, { ...bandage({ stackCount: 3 }), templateIndex: BANDAGE_TEMPLATE + 1, name: 'Rag' }]);
  await C.send({ t: 'pack', q: 1, of: [{ uid: U(8), it: blade, used: 1 }] });
  await C.send({ t: 'pack', q: 2, of: [{ key: BANDAGE_KEY, n: 1, used: 1 }] });
  assert.equal(told(C, MED), 0);
});
