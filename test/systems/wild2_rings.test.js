// WILD2 + WILD3 (2026-10-07, bible/11-Multiplayer/Wild-Zone.md sections 2, 6, 9-11): THE ZONE'S FOUR RINGS and their
// loot, and the strangers' names. The rings stand on the sea's depth bands (test/systems/wild/etherwild.test.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  WILD_RINGS, WILD_RING_LOOT, wildRingLoot, wildRingBonus, wildLootOpts, wildFoeLoot, wildPileMore, applyWildFoe, setWildHere, wildRing,
  WILD_STRANGER_M, WILD_STRANGER_SLOW_M,
} from '../../src/systems/wild/wildZone.js';
import { plainFoeLootRule } from '../../src/systems/foeLootCap.js';
import { GOLD_TEMPLATE } from '../../src/systems/inventory.js';
import { wildLootAfter } from '../../src/scenes/hostCombat.js';
import { RemotePlayers } from '../../src/net/remotePlayers.js';

const W = (rel) => readFileSync(new URL(`../../${rel}`, import.meta.url), 'utf8');

test('WILD2: four rings, +25% to +100%, never lighter going in; a ring nobody can name paid as the heart', () => {
  assert.equal(WILD_RINGS, 4);
  assert.deepEqual([...WILD_RING_LOOT], [1.25, 1.5, 1.75, 2], '"25% more ... 50% ... 75 ... 100% more loot"');
  assert.equal(wildRingBonus(1), '+25% loot'); assert.equal(wildRingBonus(4), '+100% loot');
  for (let r = 2; r <= WILD_RINGS; r++) assert.ok(wildRingLoot(r) > wildRingLoot(r - 1), `ring ${r} richer than ring ${r - 1}`);
  assert.equal(wildRingLoot(9), 2, 'a ring nobody can name is paid as the heart');
  assert.equal(wildRingLoot(0), 2);
});

test('WILD2: a foe of a ring - its odds, its gold and its cap at the ring\'s multiplier; a pile its share of a second roll', () => {
  setWildHere(true, 2); assert.equal(wildRing(), 2); setWildHere(false); assert.equal(wildRing(), 0);
  assert.deepEqual(wildLootOpts({ lootDropMult: 1.2 }, 2), { lootDropMult: 1.2 * 1.5, lootQualityMult: 1.5 }, 'over an elite\'s');
  const e = { maxHealth: 10, health: 10 };
  applyWildFoe(e, { ring: 1 });
  assert.equal(wildFoeLoot(e), 1.25);
  assert.equal(wildFoeLoot({}), 1, 'a foe of no zone');
  const plain = plainFoeLootRule({ mobileType: 1, level: 1 }).cap;
  assert.equal(plainFoeLootRule({ mobileType: 1, level: 1, wildFoe: true, wildRing: 4 }).cap, plain * 2, 'the heart\'s cap twice as wide');
  const rich = { wildFoe: true, wildRing: 3, items: [{ group: 'Currency', templateIndex: GOLD_TEMPLATE, stackCount: 40 }] };
  wildLootAfter(rich);
  assert.equal(rich.items[0].stackCount, 70, 'gold x1.75 in the high crags');
  const roll = () => [{ templateIndex: 7 }];
  assert.equal(wildPileMore([{ templateIndex: 1 }], roll, 4, () => 0.99).length, 2, 'the heart always rolls twice');
  assert.equal(wildPileMore([{ templateIndex: 1 }], roll, 1, () => 0.3).length, 1, 'the foothills one time in four');
  assert.equal(wildPileMore([{ templateIndex: 1 }], roll, 1, () => 0.2).length, 2);
});

test('WILD3: strangers red, nameless, and enemies to a journey', () => {
  assert.deepEqual([WILD_STRANGER_M, WILD_STRANGER_SLOW_M], [600, 200], '"Like 600m away" - "like 200m it slows you down"');
  assert.match(W('src/scenes/world.js'), /for \(const g of _wildStrangers\) if \(!\(_tvAttack\?\.kind === 'peer' && _tvAttack\.id === g\.id\)\) out\.push\(\{ dx: g\.feet\[0\] - fx\[0\], dz: g\.feet\[2\] - fx\[2\], reach: WILD_STRANGER_SLOW_M \}\);/, 'a journey slows for them (PVPNEAR: never for the one I attack)');
  // the names: a masked point is a Stranger in its tint, in both faces
  const seen = [];
  const host = { namePoints: () => [{ id: 'a', name: 'Ria', gt: 'X' }, { id: 'b', name: 'Mack' }], drawNamePoints: (_r, _f, pts, _s, colorOf) => { for (const p of pts) seen.push([p.name, colorOf?.(p.id) ?? null]); return pts.length; } };
  RemotePlayers.prototype.nameFrame.call(host, { font: {}, mask: (p) => (p.id === 'a' ? { ...p, name: 'Stranger', gt: null, tint: [1, 0, 0, 1] } : p), colorOf: () => null });
  assert.deepEqual(seen, [['Stranger', [1, 0, 0, 1]], ['Mack', null]]);
});
