// Alchemy's rank curve (src/net/alchemyRanks.js): the written-out table is the bigger of 2 x rank² and OSRS's experience
// formula sized to a Master of 100,000, each rank dearer than the last, rank 93 at half; the rank an XP total reaches and
// a discovery's XP read it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { ALCHEMY_DISCOVERY_XP_MOST, ALCHEMY_RANK_XP, alchemyRankOfXp, alchemyDiscoveryXp } from '../../src/net/alchemyRanks.js';
import { MIX_EFFECTS } from '../../src/net/mixTables.js';
import { mixXp } from '../../src/net/mixLaw.js';
import { osrsXp, osrsScaledXp } from './osrsExperience.mjs';

test('the formula matches the wiki table it is read from', () => {
  for (const [level, xp] of [[2, 83], [10, 1154], [50, 101333], [92, 6517253], [99, 13034431], [100, 14391160]]) {
    assert.equal(osrsXp(level), xp, `level ${level}`);
  }
  assert.equal(osrsXp(101), 15889109, "level 101, Alchemy's Master");
});

test('the table is the formula: the bigger of 2 x rank² and level r + 1 scaled to 100,000, rounded', () => {
  assert.equal(ALCHEMY_RANK_XP.length, 101);
  ALCHEMY_RANK_XP.forEach((xp, rank) => {
    assert.equal(xp, Math.max(2 * rank * rank, osrsScaledXp(rank)), `rank ${rank}`);
    assert.equal(xp === 2 * rank * rank, rank <= 78, `rank ${rank} on 2 x rank² through 78 only`);
  });
});

test('a first potion is a few ranks: two effects of common goods and two discoveries at rank 0 make rank 3', () => {
  const redBerriesAndRootBulb = [16, 13];
  const firstPotionXp = mixXp({ effects: 2, templates: redBerriesAndRootBulb, rank: 0, newEffects: 2 });
  assert.equal(firstPotionXp, 27);
  assert.equal(alchemyRankOfXp(firstPotionXp), 3);
});

test('every rank needs more than the last, Master is 100,000 and rank 93 holds half', () => {
  for (let rank = 1; rank <= 100; rank++) assert.ok(ALCHEMY_RANK_XP[rank] > ALCHEMY_RANK_XP[rank - 1], `rank ${rank}`);
  assert.equal(ALCHEMY_RANK_XP[0], 0);
  assert.equal(ALCHEMY_RANK_XP[100], 100000);
  assert.equal(ALCHEMY_RANK_XP[93], 50000);
  assert.ok(Object.isFrozen(ALCHEMY_RANK_XP));
});

test('an XP total reaches the highest rank it holds, never past Master', () => {
  assert.equal(alchemyRankOfXp(0), 0);
  assert.equal(alchemyRankOfXp(17), 2);
  assert.equal(alchemyRankOfXp(18), 3);
  assert.equal(alchemyRankOfXp(4999), 49);
  assert.equal(alchemyRankOfXp(5000), 50);
  assert.equal(alchemyRankOfXp(12499), 78);
  assert.equal(alchemyRankOfXp(12500), 79);
  assert.equal(alchemyRankOfXp(49999), 92);
  assert.equal(alchemyRankOfXp(50000), 93);
  assert.equal(alchemyRankOfXp(100000), 100);
  assert.equal(alchemyRankOfXp(5e6), 100);
  assert.equal(alchemyRankOfXp(NaN), 0);
  assert.equal(alchemyRankOfXp(-40), 0);
  for (let rank = 0; rank <= 100; rank++) {
    assert.equal(alchemyRankOfXp(ALCHEMY_RANK_XP[rank]), rank, `at rank ${rank}'s XP`);
    if (rank > 0) assert.equal(alchemyRankOfXp(ALCHEMY_RANK_XP[rank] - 1), rank - 1, `one under rank ${rank}`);
  }
});

test('a discovery is half the XP to the next rank, rounded up, at most 100 XP, and nothing at Master (mutants: the cap unread)', () => {
  assert.equal(alchemyDiscoveryXp(0), 1);
  assert.equal(alchemyDiscoveryXp(10), 21);
  assert.equal(alchemyDiscoveryXp(49), 99);
  assert.equal(alchemyDiscoveryXp(50), ALCHEMY_DISCOVERY_XP_MOST);
  assert.equal(alchemyDiscoveryXp(90), 100);
  assert.equal(alchemyDiscoveryXp(99), 100);
  assert.equal(alchemyDiscoveryXp(100), 0);
  assert.equal(alchemyDiscoveryXp(-1), 0);
  assert.equal(alchemyDiscoveryXp(2.5), 0);
  for (let rank = 0; rank < 100; rank++) {
    const halfStep = Math.ceil((ALCHEMY_RANK_XP[rank + 1] - ALCHEMY_RANK_XP[rank]) / 2);
    assert.equal(alchemyDiscoveryXp(rank), Math.min(100, halfStep), `rank ${rank}`);
  }
});

test('holding new effects back for the top ranks is worth little: every potion effect found at its most is under a tenth of Master (mutants: a discovery at half a top rank)', () => {
  const potionEffects = MIX_EFFECTS.filter((effect) => effect.potion).length;
  const most = Math.max(...Array.from({ length: 101 }, (_, rank) => alchemyDiscoveryXp(rank)));
  assert.equal(most, ALCHEMY_DISCOVERY_XP_MOST);
  assert.ok(potionEffects * most < ALCHEMY_RANK_XP[100] / 10, `${potionEffects} effects x ${most} XP`);
});
