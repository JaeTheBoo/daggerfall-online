// The needs' own changes to a held piece are no change of power to the home (src/net/realm/pieceBook.js needsMoved).
// A waterskin is drunk from and filled, and a food spoils a stage at a time with its name, its picture and its worth
// (src/systems/survival/food.js): the page makes both with no word to the home, as it wears a blade. Before, the home
// read each as a power with no source: every sip and every day's rot was refused and flagged.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { onlyFell, needsMoved, powerVerdict } from '../../src/net/realm/pieceBook.js';
import { TEMPLATE, SURVIVAL_GROUP, FOOD_STAGE, WATERSKIN_CAPACITY_KG, DRINK_KG, foodName, waterskinName, rotOnce, drinkFrom } from '../../src/systems/survival/food.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const skin = (water = 2, more = {}) => ({ group: SURVIVAL_GROUP, templateIndex: TEMPLATE.Waterskin, name: 'Waterskin', value: 5, water, uid: U(1), currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const bread = (more = {}) => ({ group: SURVIVAL_GROUP, templateIndex: TEMPLATE.Bread, name: 'Bread', value: 4, uid: U(2), currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: 120, material: 0, name: 'Broadsword', value: 100, uid: U(3), currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const lawful = () => true;

test('needs piece: a waterskin drunk from and filled, and a food gone staler, are the needs\' own', () => {
  // the page's own rules make the change
  const drunk = skin();
  assert.equal(drinkFrom(drunk).ok, true);
  assert.ok(drunk.water < 2 && needsMoved(skin(), drunk) && onlyFell(skin(), drunk));
  const empty = skin(0, { name: waterskinName({ water: 0 }) });
  assert.ok(empty.name !== 'Waterskin' && onlyFell(skin(DRINK_KG), empty), 'the last sip names it empty');
  assert.ok(onlyFell(empty, skin(WATERSKIN_CAPACITY_KG)), 'and a well fills it again');
  const stale = bread();
  assert.equal(rotOnce(stale), true);
  assert.deepEqual([stale.foodStage, stale.value, stale.name], [FOOD_STAGE.Stale, 0, foodName(stale)]);
  assert.ok(onlyFell(bread(), stale));
  const mouldy = { ...stale };
  rotOnce(mouldy);
  assert.ok(onlyFell(stale, mouldy) && onlyFell(bread(), mouldy), 'a stage at a time, or two between two words');
  assert.ok(onlyFell(bread(), bread({ rotDay: 41 })), 'the day its rot is counted from, set once');
  // what the needs never do is still a change with no source
  for (const [was, now, why] of /** @type {[any, any, string][]} */ ([
    [skin(1), skin(WATERSKIN_CAPACITY_KG + 1), 'more water than a waterskin holds'],
    [skin(1), skin(1, { value: 500 }), 'a waterskin worth more'],
    [skin(1), skin(1, { name: 'Daedric Waterskin' }), 'a name no waterskin has'],
    [skin(1), skin(1, { enchantments: [{ type: 1, param: 0 }] }), 'a power'],
    [stale, bread(), 'a food made fresh again'],
    [bread(), bread({ value: 400 }), 'a food worth more'],
    [bread(), bread({ name: 'Daedric Bread' }), 'a name its stage does not give'],
    [bread({ rotDay: 41 }), bread({ rotDay: 90 }), 'its rot\'s day moved'],
    [bread(), bread({ foodStage: 9 }), 'a stage no food has'],
    [bread(), bread({ material: 7 }), 'another field'],
    [sword(), sword({ value: 1 }), 'a piece that is not the needs\' own'],
    [sword(), sword({ name: 'Bread' }), 'nor one named as a food'],
  ])) {
    assert.equal(needsMoved(was, now), false, why);
    assert.equal(onlyFell(was, now), false, why);
  }
  // the verdict a home gives
  assert.deepEqual([powerVerdict(null, skin(), drunk, { lawful }).ok, powerVerdict(null, skin(), drunk, { lawful }).why ?? null], [true, null]);
  assert.deepEqual([powerVerdict(null, bread(), bread({ value: 400 }), { lawful }).ok, powerVerdict(null, bread(), bread({ value: 400 }), { lawful }).why], [false, 'source']);
});

test('needs piece: a home that holds the rules takes a sip and a day\'s rot with no flag, and still refuses a made-up power', async () => {
  const A = await standHome('on', { items: [skin(), bread(), sword()], goldPieces: 100 });
  const drunk = skin(1.9);
  const stale = bread({ foodStage: FOOD_STAGE.Stale, value: 0, name: foodName({ templateIndex: TEMPLATE.Bread, group: SURVIVAL_GROUP, foodStage: FOOD_STAGE.Stale }) });
  await A.send({ t: 'pack', q: 1, us: [{ i: U(11), it: drunk }, { i: U(12), it: stale }] });
  assert.deepEqual(A.ws.last('packed').us, [{ i: U(11), ok: true }, { i: U(12), ok: true }]);
  assert.equal(A.home.held.flags ?? null, null, 'and nothing is flagged');
  // the cheat: the same word used to raise a piece that is not the needs' own
  await A.send({ t: 'pack', q: 2, us: [{ i: U(13), it: sword({ material: 9 }) }] });
  const no = A.ws.last('packed').us[0];
  assert.deepEqual([no.i, no.ok], [U(13), false]);
  assert.ok(A.home.held.flags, 'which is flagged');
});
