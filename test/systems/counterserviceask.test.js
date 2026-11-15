// The trade window's paid repair and identification asked of the realm (src/systems/counterServiceAsk.js): only where
// a home holds every skill, the confirmed lot's open pieces by their ids, a lot past one act's pieces in parts that share
// the price by their own cost, a later part marked so it earns no use, and the window's deal run as each yes's half.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setActHome } from '../../src/systems/realmActs.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { serviceServed, askService, serviceParts } from '../../src/systems/counterServiceAsk.js';
import { SERVICE_PIECES_MOST } from '../../src/net/realm/actKinds.js';
import { WEAPONS } from '../../src/characters/weapons.js';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (/** @type {number} */ n, /** @type {object} */ more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, value: 400 + n, currentCondition: 40, maxCondition: 100, stackCount: 1, uid: U(n), ...more });
const CTX = { quality: 10, priceAdjustment: 1000 };

/** A home that keeps every act and pays its `g`, and the acts it heard. */
function keepingHome(refuse = () => false) {
  /** @type {any[]} */
  const heard = [];
  return {
    heard,
    act: async (/** @type {string} */ k, /** @type {any} */ a, /** @type {any} */ settle) => {
      heard.push({ k, a });
      return settle(refuse(a) ? { ok: false, why: 'no' } : { ok: true, set: {}, own: { n: heard.length, c: -a.g } }, false);
    },
  };
}

test('a service goes to the realm only where the home holds every skill (mutants: the skills not read)', (t) => {
  t.after(() => {
    setActHome(null);
    holdAllSkills(false);
  });
  assert.equal(serviceServed('Repair'), false, 'no home');
  setActHome(keepingHome(), {});
  assert.equal(serviceServed('Repair'), false, 'a home that holds the page\'s skills');
  holdAllSkills(true);
  assert.deepEqual(['Repair', 'Identify', 'Buy', 'Sell'].map(serviceServed), [true, true, false, false]);
});

test('a lot past one act goes in parts, the price shared by cost and whole, a later part marked; each yes runs its deal (mutants: the parts\' share; the mark; the booked jobs)', async (t) => {
  t.after(() => {
    setActHome(null);
    holdAllSkills(false);
  });
  const lot = Array.from({ length: SERVICE_PIECES_MOST + 4 }, (_, i) => sword(i + 1));
  const booked = sword(99, { repairData: { buildingKey: 1, startTime: 0, endTime: 1 } });
  const parts = serviceParts('Repair', [booked, ...lot], 1000, CTX);
  assert.deepEqual(parts.map((p) => p.lot.length), [SERVICE_PIECES_MOST, 4], 'a job left at the shop is no piece to pay for');
  assert.equal(parts.reduce((n, p) => n + p.g, 0), 1000, 'the parts pay the price whole');
  assert.ok(parts[0].g > parts[1].g * 3, `each part its own cost's share: ${parts.map((p) => p.g)}`);
  const home = keepingHome();
  setActHome(home, {});
  holdAllSkills(true);
  /** @type {any[][]} */
  const deals = [];
  const out = await askService({}, 'Repair', [booked, ...lot], 1000, CTX, (part, g) => deals.push([part.map((it) => it.uid), g]));
  assert.equal(out.ok, true);
  assert.deepEqual(home.heard.map((h) => [h.k, h.a.u.length, h.a.g, h.a.x]), [['repair', SERVICE_PIECES_MOST, parts[0].g, undefined], ['repair', 4, parts[1].g, 1]]);
  assert.deepEqual(deals.map((d) => d[0].length), [SERVICE_PIECES_MOST + 1, 4], 'the first deal stretches the shop\'s queue');
  assert.equal(deals[0][0][0], U(99));
  // an identification of known and unknown pieces names the unknown alone; a refusal stops the lot and runs no deal
  const refusing = keepingHome(() => true);
  setActHome(refusing, {});
  deals.length = 0;
  const known = sword(7, { enchantments: [{ type: 0 }], isIdentified: true });
  const unknown = sword(8, { enchantments: [{ type: 0 }] });
  const no = await askService({}, 'Identify', [known, unknown], 50, CTX, (part, g) => deals.push([part, g]));
  assert.equal(no.ok, false);
  assert.deepEqual(refusing.heard.map((h) => h.a.u), [[U(8)]]);
  assert.equal(deals.length, 0);
  // a piece with no id the home holds is not asked
  const unnamed = await askService({}, 'Repair', [sword(9, { uid: undefined })], 10, CTX, () => {});
  assert.equal(unnamed.ok, false);
  assert.equal(refusing.heard.length, 1);
});
