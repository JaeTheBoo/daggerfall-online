// The companions a dungeon's enemies bring as its packs grow (characters/foeCompanions.js) and the rule they grow by
// (systems/packGrowth.js): how many at a level, in one order whatever the level, of the lead's own family, what a pair
// pays, and who leads a large pack.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import {
  companionCount,
  layoutCompanions,
  packLeaders,
  packsGrowAt,
  pairWith,
} from '../../src/characters/foeCompanions.js';
import { foeKin } from '../../src/characters/foeKin.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';
import { CHAMPION_TRAITS } from '../../src/systems/champions.js';
import {
  grownCount,
  grownMembers,
  leaderPackLevel,
  packPay,
  packPayOf,
  packSize,
  PACK_LEADER_SIZE,
  PAIR_PAY,
} from '../../src/systems/packGrowth.js';

const { Orc, OrcSergeant, Rat } = MOBILE_TYPES;
const foeAt = (mobileType, x, over = {}) => ({ mobileType, x, y: 0, z: 0, gender: 'male', ...over });
const SEED = 7;
const at = (level) => ({ seed: SEED, level });

test('a pack stands as it was up to level 10, half as many again at 20 and twice as many from 30', () => {
  assert.deepEqual([1, 10, 15, 20, 25, 30, 60].map(packSize), [1, 1, 1.25, 1.5, 1.75, 2, 2]);
  assert.equal(packSize(NaN), 1);
  assert.deepEqual(
    [0, 0.49, 0.5, 0.99].map((roll) => grownCount(3, 20, roll)),
    [5, 5, 4, 4],
    'half an enemy is one more half of the time',
  );
  assert.equal(grownCount(5, 10, 0), 5);
  assert.deepEqual(grownMembers([Orc, OrcSergeant], 30), [Orc, OrcSergeant, Orc, OrcSergeant]);
  assert.deepEqual(grownMembers([], 30), []);
});

test("a grown pack's rewards are half of what its size would bring, split evenly over it", () => {
  assert.equal(packPay(4, 4), 1);
  assert.equal(packPay(4, 8), 0.75);
  assert.equal(packPay(4, 6), 5 / 6);
  assert.equal(PAIR_PAY, 0.75);
  for (const count of [1, 3, 5]) assert.equal(packPay(count, count * 2) * count * 2, count * 1.5);
  assert.deepEqual([0.75, 1, 1.5, 0, -1, NaN, null, '0.5'].map(packPayOf), [0.75, 1, 1, 1, 1, 1, 1, 1]);
});

test("a party's packs grow by its leader's level, and by the group's while the leader mentors it", () => {
  assert.equal(leaderPackLevel(null, [30]), null);
  assert.equal(leaderPackLevel(25), 25);
  assert.equal(leaderPackLevel(25, [24, 26]), 25);
  assert.ok(Number(leaderPackLevel(40, [8])) < 40);
});

test('the companions come in one order the seed sets, so a higher level only adds to the ones that stood', () => {
  const records = Array.from({ length: 24 }, (_, i) => foeAt(i % 2 ? Orc : Rat, i * 40));
  const low = layoutCompanions(records, at(12));
  const high = layoutCompanions(records, at(12));
  assert.deepEqual(low, high, 'every machine works out the same');
  assert.equal(low.length, records.length);
  assert.deepEqual(
    [...new Set(low.map((one) => one.pack))].sort((a, b) => a - b),
    records.map((_, i) => i),
    'one for each enemy',
  );
  assert.deepEqual(
    [10, 15, 20, 30, 50].map((level) => companionCount(24, level)),
    [0, 6, 12, 24, 24],
  );
  assert.notDeepEqual(
    low.map((one) => one.pack),
    layoutCompanions(records, { ...at(12), seed: SEED + 1 }).map((one) => one.pack),
  );
});

test("a companion is of its lead's own family, stands beside it, and has none of its marks", () => {
  const lead = foeAt(Orc, 5, { champion: 2, eliteFoe: true, eliteSeed: 9, fixed: true });
  const [companion] = layoutCompanions([lead], at(30));
  assert.ok([Orc, ...foeKin(Orc, 30, { underground: true, inWater: true })].includes(companion.mobileType));
  assert.ok(ENEMY_BASICS[companion.mobileType]);
  assert.deepEqual(
    [companion.companion, companion.pack, companion.packPay, companion.fixed],
    [true, 0, PAIR_PAY, false],
  );
  for (const mark of ['champion', 'eliteFoe', 'eliteSeed']) assert.equal(mark in companion, false, mark);
  assert.ok(Math.hypot(companion.x - lead.x, companion.z - lead.z) < 2, "an arm's reach away");
  assert.equal(lead.packPay, undefined, "the layout's own record is left as it was");
  pairWith(lead, companion);
  assert.deepEqual([lead.packPay, lead.kinGroup], [PAIR_PAY, companion.kinGroup], 'the two share the pay and a truce');
  pairWith(lead, null);
  assert.equal(lead.packPay, undefined);
});

test('an enemy placed to be left alone brings nobody, and neither does one the game cannot draw', () => {
  assert.deepEqual(layoutCompanions([foeAt(Orc, 0, { reaction: 'passive' }), foeAt(9999, 4)], at(30)), []);
});

test("a large grown pack with no elite or champion gets a champion out of the layout's own foes", () => {
  const pack = [foeAt(OrcSergeant, 0), foeAt(OrcSergeant, 2), foeAt(OrcSergeant, 4)];
  const isMarked = (record) => !!record.eliteFoe || Number.isInteger(record.champion);
  const standing = (count) => [...pack, ...layoutCompanions(pack, at(30)).slice(0, count)];
  const grown = standing(PACK_LEADER_SIZE - pack.length);
  const [leader, ...others] = packLeaders(grown, { seed: SEED, isMarked });
  assert.equal(others.length, 0, 'one for the pack');
  assert.ok(pack.includes(leader.record), "one of the layout's own");
  assert.ok(Number.isInteger(leader.champion) && CHAMPION_TRAITS[leader.champion]);
  assert.deepEqual(packLeaders(grown, { seed: SEED, isMarked }), [leader], 'the same on every machine');
  assert.deepEqual(
    packLeaders(standing(PACK_LEADER_SIZE - pack.length - 1), { seed: SEED, isMarked }),
    [],
    'a smaller pack has none',
  );
  assert.deepEqual(
    packLeaders([...pack, foeAt(OrcSergeant, 6), foeAt(OrcSergeant, 8)], { seed: SEED, isMarked }),
    [],
    'nor one that did not grow',
  );
  pack[1].eliteFoe = true;
  assert.deepEqual(packLeaders(grown, { seed: SEED, isMarked }), [], 'nor one that has an elite');
});

test('the packs of an Elite Dungeon and of a place that sets its own difficulty do not grow', () => {
  const place = (over = {}) => ({ regionIndex: 17, mapTableData: { mapId: 5000, dungeonType: 0 }, ...over });
  assert.equal(packsGrowAt(place()), true);
  assert.equal(packsGrowAt(place({ regionIndex: 64 })), true, 'a province past the Bay');
  assert.equal(packsGrowAt(place({ regionIndex: 64, wildRing: 1 })), false, 'a tier of Cyrodiil');
  assert.equal(packsGrowAt(place({ elite: true })), false);
  assert.equal(packsGrowAt(place({ capital: true })), false, "a capital's castle");
  assert.equal(packsGrowAt(place({ superTier: true })), false, 'an Abyss Dungeon');
  assert.equal(packsGrowAt(place({ mapTableData: { mapId: 0, dungeonType: 0 } })), false, 'a made place on no map');
});
