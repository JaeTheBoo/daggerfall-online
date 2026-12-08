// The level gate's rates as the gate reads them (src/systems/loot/lootLevelGate.js): only a whole, well-formed set is
// installed, a bad one changes nothing, and with none installed nothing is gated. The rates here are made up
// (test/lootRates.mjs): the real ones are kept out of the repository.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  lootRatesOf,
  gateCurveOf,
  setLootRates,
  installedLootRates,
  rareGate,
  legendaryGate,
  droughtHeld,
  curveFactor,
  GATE_LEVEL_MAX,
  lootRatesStamp,
  isLootRatesStamp,
  NO_RATES_STAMP,
  withLootRates,
  installedLootStamp,
  onUnknownLootStamp,
} from '../../src/systems/loot/lootLevelGate.js';
import { rarityChances, pileSource } from '../../src/systems/loot/lootRarity.js';
import { STAND_IN_LOOT_RATES, clearLootRates } from '../lootRates.mjs';

test.afterEach(() => clearLootRates());

/** The stand-in rates with one tier's curve changed. */
const withCurve = (tier, change) => ({ ...STAND_IN_LOOT_RATES, [tier]: { ...STAND_IN_LOOT_RATES[tier], ...change } });

test('with no rates installed nothing is gated: every factor is 1, the drought is never held, and a level changes no chance (mutants: ungated with rates)', () => {
  assert.equal(installedLootRates(), null);
  for (const level of [1, 5, 30]) assert.deepEqual([rareGate(level), legendaryGate(level), droughtHeld(level)], [1, 1, false]);
  const crypt = pileSource(9);
  assert.deepEqual(rarityChances({ ...crypt, rollerLevel: 1 }), rarityChances(crypt));
});

test('a whole set of rates is read frozen, with a missing step read as none', () => {
  const rates = lootRatesOf({ ...STAND_IN_LOOT_RATES, rare: { floor: 0.2, holdTo: 3, fullAt: 6 } });
  assert.deepEqual(rates?.rare, { floor: 0.2, holdTo: 3, step: null, fullAt: 6 });
  assert.ok(Object.isFrozen(rates) && Object.isFrozen(rates?.rare) && Object.isFrozen(rates?.legendary));
  assert.deepEqual(lootRatesOf(STAND_IN_LOOT_RATES), STAND_IN_LOOT_RATES);
});

test('a set of rates is refused whole for any key missing, misspelt or out of bounds, or a curve that cannot climb (mutants: a misspelt key read; a step under the floor taken)', () => {
  const refused = [
    null,
    [],
    'rates',
    { rare: STAND_IN_LOOT_RATES.rare, legendary: STAND_IN_LOOT_RATES.legendary },
    { ...STAND_IN_LOOT_RATES, droughtFrom: 0 },
    { ...STAND_IN_LOOT_RATES, droughtFrom: GATE_LEVEL_MAX + 1 },
    { ...STAND_IN_LOOT_RATES, droughtFrom: 7.5 },
    { ...STAND_IN_LOOT_RATES, extra: 1 },
    withCurve('rare', { floor: 1.2 }),
    withCurve('rare', { floor: -0.1 }),
    withCurve('rare', { floor: Number.NaN }),
    withCurve('rare', { holdTo: 0 }),
    withCurve('rare', { fullAt: STAND_IN_LOOT_RATES.rare.holdTo }),
    withCurve('rare', { stepp: 0.5 }),
    withCurve('legendary', { step: STAND_IN_LOOT_RATES.legendary.floor / 2 }),
    withCurve('legendary', { step: 1.5 }),
    withCurve('legendary', { fullAt: STAND_IN_LOOT_RATES.legendary.holdTo + 1 }),
    withCurve('legendary', { holdTo: '6' }),
  ];
  for (const value of refused) assert.equal(lootRatesOf(value), null, JSON.stringify(value));
  assert.equal(gateCurveOf({ floor: 0.5, holdTo: 2, step: null, fullAt: 3 })?.fullAt, 3, 'one level to climb is enough');
});

test('setLootRates installs a whole set, takes it away with null, and leaves the rates as they stand for anything else', () => {
  assert.equal(setLootRates(STAND_IN_LOOT_RATES), true);
  assert.deepEqual(installedLootRates(), STAND_IN_LOOT_RATES);
  assert.equal(setLootRates({ ...STAND_IN_LOOT_RATES, droughtFrom: -1 }), false);
  assert.deepEqual(installedLootRates(), STAND_IN_LOOT_RATES, 'a bad set changes nothing');
  assert.equal(rareGate(1), STAND_IN_LOOT_RATES.rare.floor);
  assert.equal(setLootRates(null), true);
  assert.equal(installedLootRates(), null);
  assert.equal(rareGate(1), 1);
});

test('a curve climbs in a straight line, never past 1, and reads a level as a whole number of at least 1', () => {
  const curve = { floor: 0.2, holdTo: 2, step: null, fullAt: 6 };
  assert.deepEqual([0, 1, 2, 3, 4, 5, 6, 99].map((level) => +curveFactor(curve, level).toFixed(2)), [0.2, 0.2, 0.2, 0.4, 0.6, 0.8, 1, 1]);
  assert.equal(curveFactor(curve, 3.9), curveFactor(curve, 3));
  const stepped = { floor: 0.1, holdTo: 2, step: 0.5, fullAt: 5 };
  assert.deepEqual([2, 3, 4, 5].map((level) => +curveFactor(stepped, level).toFixed(2)), [0.1, 0.5, 0.75, 1]);
});

test('a set of rates has one stamp wherever it is made, another set another, and none its own (mutants: a stamp blind to a curve)', () => {
  const stamp = lootRatesStamp(STAND_IN_LOOT_RATES);
  assert.ok(isLootRatesStamp(stamp));
  assert.equal(lootRatesStamp(lootRatesOf(JSON.parse(JSON.stringify(STAND_IN_LOOT_RATES)))), stamp, 'a copy read from the wire');
  const others = [withCurve('rare', { fullAt: 9 }), withCurve('legendary', { step: null }), { ...STAND_IN_LOOT_RATES, droughtFrom: 6 }];
  for (const other of others) assert.notEqual(lootRatesStamp(other), stamp, JSON.stringify(other));
  assert.equal(lootRatesStamp(null), NO_RATES_STAMP);
  assert.ok(isLootRatesStamp(NO_RATES_STAMP));
  for (const bad of ['', 'ABC', '12345678', '--', 7, null]) assert.equal(isLootRatesStamp(bad), false, String(bad));
});

test('withLootRates rolls by the set a stamp names: one held here though another is installed, none for the no-rates stamp, the installed set with no stamp (mutants: the scope ignored)', () => {
  const later = withCurve('rare', { floor: 0.5 });
  setLootRates(STAND_IN_LOOT_RATES);
  setLootRates(later);
  const stamp = lootRatesStamp(STAND_IN_LOOT_RATES);
  assert.equal(withLootRates(stamp, () => rareGate(1)), STAND_IN_LOOT_RATES.rare.floor);
  assert.equal(withLootRates(NO_RATES_STAMP, () => [rareGate(1), legendaryGate(1), droughtHeld(1)]).join(), '1,1,false');
  assert.equal(withLootRates(undefined, () => rareGate(1)), later.rare.floor);
  assert.equal(withLootRates(stamp, () => withLootRates(NO_RATES_STAMP, () => rareGate(1))), 1, 'nests');
  assert.equal(rareGate(1), later.rare.floor, 'the scope ends with its body');
  assert.equal(installedLootStamp(), lootRatesStamp(later));
});

test("a stamp never held here rolls by the installed set and is said to the listener; a thread keeps the last eight sets it held (mutants: an unknown stamp unsaid)", () => {
  const heard = [];
  onUnknownLootStamp((stamp) => heard.push(stamp));
  setLootRates(STAND_IN_LOOT_RATES);
  assert.equal(withLootRates('zzz', () => rareGate(1)), STAND_IN_LOOT_RATES.rare.floor);
  assert.deepEqual(heard, ['zzz']);
  const first = lootRatesStamp(STAND_IN_LOOT_RATES);
  for (const drought of [2, 3, 4, 5, 6, 7, 9, 10]) setLootRates({ ...STAND_IN_LOOT_RATES, droughtFrom: drought });
  withLootRates(first, () => {});
  assert.deepEqual(heard, ['zzz', first], 'the oldest of nine sets is let go');
  onUnknownLootStamp(null);
  withLootRates('yyy', () => {});
  assert.equal(heard.length, 2, 'no listener, nothing said');
});
