// Alchemy's rank curve (src/net/alchemyRanks.js): the written-out table is OSRS's experience formula sized to a Master
// of 100,000, each rank dearer than the last, rank 93 at half; the rank an XP total reaches and a discovery's XP read it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { ALCHEMY_RANK_XP, alchemyRankOfXp, alchemyDiscoveryXp } from '../../src/net/alchemyRanks.js';

/** OSRS's total XP for level L (oldschool.runescape.wiki/w/Experience): a quarter of the sum of floor(l + 300 x 2^(l/7)). */
function osrsXp(level) {
  let sum = 0;
  for (let l = 1; l < level; l++) sum += Math.floor(l + 300 * 2 ** (l / 7));
  return Math.floor(sum / 4);
}

test('the formula matches the wiki table it is read from', () => {
  for (const [level, xp] of [[2, 83], [10, 1154], [50, 101333], [92, 6517253], [99, 13034431], [100, 14391160]]) {
    assert.equal(osrsXp(level), xp, `level ${level}`);
  }
});

test('the table is the formula: rank r is level r + 1 scaled to 100,000, rounded, never under r', () => {
  const top = osrsXp(101);
  assert.equal(ALCHEMY_RANK_XP.length, 101);
  ALCHEMY_RANK_XP.forEach((xp, rank) => {
    const scaled = rank === 0 ? 0 : Math.max(rank, Math.round((100000 * osrsXp(rank + 1)) / top));
    assert.equal(xp, scaled, `rank ${rank}`);
  });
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
  assert.equal(alchemyRankOfXp(14), 13);
  assert.equal(alchemyRankOfXp(15), 14);
  assert.equal(alchemyRankOfXp(704), 49);
  assert.equal(alchemyRankOfXp(705), 50);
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

test("a discovery is half the XP to the next rank, rounded up, and nothing at Master", () => {
  assert.equal(alchemyDiscoveryXp(0), 1);
  assert.equal(alchemyDiscoveryXp(50), 37);
  assert.equal(alchemyDiscoveryXp(90), 1934);
  assert.equal(alchemyDiscoveryXp(99), 4714);
  assert.equal(alchemyDiscoveryXp(100), 0);
  assert.equal(alchemyDiscoveryXp(-1), 0);
  assert.equal(alchemyDiscoveryXp(2.5), 0);
});
