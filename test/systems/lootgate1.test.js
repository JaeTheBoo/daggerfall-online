// The level gate: the roller's level holds Rare and Legendary back by the installed rates (the made-up ones in
// test/lootRates.mjs, since the real ones are kept out of the repository); the Imbue at the Mages Guild's Reforge.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rareGate, legendaryGate, droughtHeld, registerRollerLevel } from '../../src/systems/loot/lootLevelGate.js';
import { rarityChances, pileSource, craftedRarityWorth } from '../../src/systems/loot/lootRarity.js';
import { imbuePiece, imbueRefusal, imbuePrice } from '../../src/systems/reforge.js';
import { welkyndShards } from '../../src/systems/gate/gateSpoils.js';
import { createRandomWeapon } from '../../src/systems/loot/loot.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { isAmmunition } from '../../src/systems/item/itemTemplates.js';
import { STAND_IN_LOOT_RATES, useStandInLootRates } from '../lootRates.mjs';

setPref('lootRarity', true);
registerRollerLevel(null);
useStandInLootRates();

test('LOOT-GATE the curves: each tier held at its floor to its hold level, a straight climb to 1 at its full level, the Legendary climb from its step (mutants: the hold ends a level early; the step ignored; Magic gated)', () => {
  const { rare, legendary, droughtFrom } = STAND_IN_LOOT_RATES;
  const rareClimb = rare.floor + (1 - rare.floor) / (rare.fullAt - rare.holdTo);
  assert.deepEqual([1, rare.holdTo, rare.holdTo + 1, rare.fullAt, 30].map((l) => +rareGate(l).toFixed(4)), [rare.floor, rare.floor, +rareClimb.toFixed(4), 1, 1]);
  const legendaryBeforeFull = legendary.step + ((1 - legendary.step) * (legendary.fullAt - 2 - legendary.holdTo)) / (legendary.fullAt - legendary.holdTo - 1);
  assert.deepEqual(
    [1, legendary.holdTo, legendary.holdTo + 1, legendary.fullAt - 1, legendary.fullAt].map((l) => +legendaryGate(l).toFixed(4)),
    [legendary.floor, legendary.floor, legendary.step, +legendaryBeforeFull.toFixed(4), 1],
  );
  const crypt = pileSource(9);
  const open = rarityChances(crypt), at1 = rarityChances({ ...crypt, rollerLevel: 1 }), grown = rarityChances({ ...crypt, rollerLevel: 30 });
  assert.equal(at1.magic, open.magic, 'Magic is never gated');
  assert.ok(Math.abs(at1.rare - open.rare * rare.floor) < 1e-9);
  assert.ok(Math.abs(at1.legendary - open.legendary * legendary.floor) < 1e-9);
  assert.deepEqual(grown, open, 'past both full levels the ladder is the source alone');
  assert.equal(droughtHeld(droughtFrom - 1), true); assert.equal(droughtHeld(droughtFrom), false); assert.equal(droughtHeld(null), false);
});

const weapon = () => { for (let i = 0; i < 50; i++) { const w = createRandomWeapon(5); if (w && !w.rarity && !isAmmunition(w)) return w; } throw new Error('no weapon'); };   // never an Arrow: the Imbue takes none, and one draw in twenty was one (the test's own flake)
const player = (level, gold, shards) => ({ level, items: [welkyndShards(shards)], goldPieces: gold });

test('LOOT-GATE the Imbue: plain to Magic and Magic to Rare at any level, one price at every level, and a counter pays for the piece it was (mutants: a level gate; a price moved; sold at the new worth)', () => {
  const p = player(3, 100000, 50);
  const w = weapon(); p.items.push(w);
  assert.deepEqual(imbuePrice(w), { shards: 2, gold: 2500 });
  assert.equal(imbuePiece(w, p).ok, true);
  assert.equal(w.rarity, 'magic'); assert.equal(w.imbued, true);
  assert.equal(craftedRarityWorth(w) > 0, true, 'its bought worth is taken off a counter');
  assert.equal(imbueRefusal(w, p), null, 'Rare at level 3: the price is the gate');
  assert.deepEqual(imbuePrice(w), { shards: 6, gold: 15000 });
  assert.equal(imbuePiece(w, p).ok, true);
  assert.equal(w.rarity, 'rare');
  assert.equal(imbueRefusal(w, p), 'not', 'never to Legendary');
  p.level = 40;
  assert.equal(imbueRefusal(w, p), 'not', 'never to Legendary, at any level');
});
