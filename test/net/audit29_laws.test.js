// AUDIT 29 (2026-09-28, Mac: "Lets audit everything so far before we continue") - THE PROFESSIONS' LAWS, AS THE AUDIT
// FOUND THEM: a node's id read only in its one spelling; a pixel's veins its climate's count, a rare ore one of their draws;
// the unconfirmed patch held to tier 2 by the weights, as a vein is; a dispute only after the confirmation; the day's
// first writ the highest tier; the smelt's XP under the record's quarter; Motherlode Sense locked until its Motherlodes.
// Each pin failed on the code before its fix. bible/06-Systems/Online-Arc.md AUDIT 29.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  parseNodeKey, nodeKey, dveinKey, veins, vein, nodeCount, herbPatch, witnessedFact, courtWrits,
} from '../../src/net/nodeLaw.js';
import { smeltXp, specOk, specOf, SPECIALISATIONS } from '../../src/net/professionLaw.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { COMMON_DEFAULTS } from '../../src/net/commonNodes.js';
import { regionalTablesOf } from '../../src/net/regionalNodes.js';

const C = CLIMATES;
const DAY = 20500;
const DAGGERFALL = 17, WAYREST = 23;

test('AUDIT 29 A1: a node id is read only in its one spelling - a leading zero anywhere is another id, never the same node', () => {
  const k = nodeKey({ kind: 'vein', x: 10, y: 20, day: 20833, slot: 0 });
  assert.deepEqual(parseNodeKey(k), { kind: 'vein', x: 10, y: 20, day: 20833, slot: 0 });
  for (const bad of ['vein:010:20:20833:0', 'vein:10:020:20833:0', 'vein:10:20:020833:0', 'vein:10:20:20833:00', 'herb:005:005:020724:01']) {
    assert.equal(parseNodeKey(bad), null, bad);
  }
  assert.deepEqual(parseNodeKey('herb:0:0:0:0'), { kind: 'herb', x: 0, y: 0, day: 0, slot: 0 }, 'a zero is one digit');
  assert.deepEqual(parseNodeKey(dveinKey({ dungeon: 4321, day: 20833, slot: 1 })), { kind: 'dvein', dungeon: 4321, day: 20833, slot: 1 });
  for (const bad of ['dvein:04321:20833:1', 'dvein:4321:020833:1', 'dvein:4321:20833:01']) assert.equal(parseNodeKey(bad), null, bad);
});

test('AUDIT 29 A6: a pixel stands its climate\'s count of veins, read or not - a rare ore is one of their draws, never a slot past them', () => {
  for (const [climate, region] of [[C.Woodlands, DAGGERFALL], [C.Swamp, WAYREST], [C.Rainforest, WAYREST], [C.Mountain, WAYREST]]) {
    const n = nodeCount(climate, 'vein');
    for (const confirmed of [true, false]) {
      const standing = veins({ x: 400, y: 150, day: DAY, climate, region, confirmed });
      assert.deepEqual(standing.map((v) => v.slot), Array.from({ length: n }, (_, i) => i), `climate ${climate}, read ${confirmed}: every slot a vein`);
      assert.equal(vein({ x: 400, y: 150, day: DAY, slot: n, climate, region, confirmed }), null, 'no slot past the count');
    }
  }
});

test('AUDIT 29 A8: an unread pixel\'s patch draws by the rarities\' weights held to Uncommon (40 : 20) - not a Rare\'s draws clamped onto Uncommon - whatever the tables grow there', () => {
  const woods = [{ herb: 9, tier: 1, weight: 1 }, { herb: 19, tier: 2, weight: 1 }, { herb: 25, tier: 3, weight: 1 }];
  const common = { ...JSON.parse(JSON.stringify(COMMON_DEFAULTS)), herb: { ...JSON.parse(JSON.stringify(COMMON_DEFAULTS.herb)), [C.Woodlands]: woods } };
  const tables = regionalTablesOf({ surveyor: 2, regions: [], common }) ?? undefined;
  assert.ok(tables);
  let t1 = 0, all = 0;
  // days of the three seasons that bare nothing a tier-2 draw needs (winter bares the uncommons - PROF0 4.3)
  for (let x = 100; x < 300; x++) for (let slot = 0; slot < nodeCount(C.Woodlands, 'herb'); slot++) {
    for (const day of [20400, 20415, 20423]) {
      const p = herbPatch({ x, y: 150, day, slot, climate: C.Woodlands, region: DAGGERFALL, confirmed: false, tables });
      if (!p) continue;
      all++;
      if (p.tier === 1) t1++;
      assert.ok(p.tier <= 2);
    }
  }
  const share = t1 / all;
  assert.ok(share > 0.61 && share < 0.72, `tier 1 is ${share.toFixed(3)} of ${all} (40 / 60 = 0.667)`);
});

test('AUDIT 29 A9: a dispute is two accounts giving another answer AFTER the confirmation - a dissent before it is no dispute', () => {
  const r = (account, report, at) => ({ account, report, at });
  const read = (report) => ({ report });
  const X = '231,59', Y = '231,21';
  assert.equal(witnessedFact([r('b', Y, 1), r('a', X, 2), r('d', X, 3), r('e', X, 4), r('c', Y, 5)], read).state, 'confirmed', 'one before, one after');
  assert.equal(witnessedFact([r('b', Y, 1), r('c', Y, 2), r('a', X, 3), r('d', X, 4), r('e', X, 5)], read).state, 'confirmed', 'both before');
  assert.equal(witnessedFact([r('a', X, 1), r('d', X, 2), r('e', X, 3), r('b', Y, 4), r('c', Y, 5)], read).state, 'disputed', 'both after');
});

test('AUDIT 29 A10: the day\'s first Court writ asks the highest tier the table holds of 5-6', () => {
  const table = [1, 3, 4, 5, 6].map((tier) => ({ material: `m${tier}`, tier, value: tier }));
  for (let day = 20000; day < 20200; day++) assert.equal(courtWrits(day, WAYREST, 6, table)[0].tier, 6, `day ${day}`);
});

test('AUDIT 29 A7: a smelt\'s Smithing XP keeps the record\'s quarter (3.2) - a recipe more than two tiers below the rank\'s top gives a quarter', () => {
  assert.equal(smeltXp(1, 10), 100);
  assert.equal(smeltXp(1, 10, 0), 100);
  assert.equal(smeltXp(1, 10, 25), 100, 'rank 25 works tier 3: tier 1 is two below, not more');
  assert.equal(smeltXp(1, 10, 40), 25, 'rank 40 works tier 4: tier 1 is three below - harvestXp\'s own rule');
  assert.equal(smeltXp(6, 3, 100), 180);
});

test('AUDIT 29 A17: Motherlode Sense waited for its Motherlodes (PROF2b) - PIN MOVED (PROF2b, 2026-10-03): its Motherlodes built, it is chosen as any', () => {
  assert.equal(specOk('mining', 100, 'motherlode-sense'), true);
  assert.equal(specOk('mining', 100, 'stonebreaker'), true);
  assert.equal(specOf('mining', 100, 'motherlode-sense').later, undefined);
  assert.ok(SPECIALISATIONS.mining[100].some((s) => s.id === 'motherlode-sense'), 'the card still stands on the page');
});
