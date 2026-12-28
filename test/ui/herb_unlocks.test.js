// @ts-check
// The Professions page's Unlocks for Herbalism: a row for each rarity a herb has, at the rank that opens it, so a
// rarity added to the herbs cannot be left off the page.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { HERB_RARITY_MOST } from '../../src/net/commonDraws.js';
import { HERB_LANDS } from '../../src/net/herbLands.js';
import { TIER_RANKS } from '../../src/net/professionLaw.js';
import { unlocksOf } from '../../src/ui/professions/profPages.js';

test('Herbalism unlocks: every rarity a herb has is listed once, lowest first, at the rank that picks it', () => {
  const rows = unlocksOf('herbalism') ?? [];
  assert.deepEqual(
    rows.map(([words, tier]) => [words, TIER_RANKS[tier - 1]]),
    [
      ['Common herbs and foods', 0],
      ['Uncommon herbs', 10],
      ['Rare herbs', 25],
      ['Very rare herbs', 40],
      ['Fabled herbs', 55],
    ],
  );
  const listed = rows.map(([, tier]) => tier);
  const grown = [...new Set(HERB_LANDS.map((land) => land.rarity))].sort((first, second) => first - second);
  assert.deepEqual(listed, grown, 'the rarities the herbs that grow have');
  assert.equal(listed.length, HERB_RARITY_MOST, 'and every rarity the draw weighs');
});
