// A short blade's blow that lands at a foe online lands again for a share of its damage: a Dagger twice for 15%, a
// Tanto and a Shortsword once for 30%, a Wakizashi once for 25%. The page's strike and a game server's roll land them
// through the same follow-up function, and none reaches a player, a warded foe or an offline game.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS, WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import {
  SHORT_BLADE_FOLLOW_UPS,
  SHORT_BLADE_FOLLOW_UP_LEAST,
  shortBladeFollowUps,
  shortBladeFollowUpWord,
} from '../../src/combat/shortBladeFollowUps.js';
import * as lootPowers from '../../src/systems/loot/lootPowers.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';

const ONLINE = { online: true };
const stats = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 });
const player = () => ({ isPlayer: true, items: [], stats: stats(), skills: new Array(35).fill(30), level: 20, career: {}, activeEffects: [], health: 1000, maxHealth: 1000 });
/** A game server's record of a player: a peer it rolls the player's own blows from. */
const servedRecord = () => ({ ...player(), peer: true, servedPlayer: true });
const weapon = (templateIndex) => ({ group: 'Weapons', templateIndex, material: WEAPON_MATERIALS.Steel, flags: 0, maxCondition: 100, currentCondition: 100 });
const foeRecord = () => ({ entity: { health: 300, maxHealth: 300, careerIndex: 0, career: {}, items: [], activeEffects: [] }, dead: false, ai: { feet: [1, 0, 0] } });

/** Sets a door on `foes` and answers the hits it lands, each as [damage, word]. */
function doorOn(foes) {
  const hits = [];
  setPlayerDoor({ foes: () => foes.filter((f) => !f.dead), feet: () => [0, 0, 0], hurtFoe: (f, n, word) => hits.push([n, word]), castOnPlayer: () => {}, player: () => null });
  return hits;
}
function fresh() {
  _resetForTests();
  setPref('lootRarity', true);
  lootPowers._resetLootPowersForTests();
  setPlayerDoor(null);
}
/** Runs `fn` as a page with the online address. */
function onlinePage(fn) {
  const location = globalThis.location;
  globalThis.location = /** @type {any} */ ({ search: '?online' });
  try {
    return fn();
  } finally {
    globalThis.location = location;
  }
}

test('SHORT-BLADE-FOLLOW-UPS: the smaller the blade, the more hits - a Dagger adds 30% in two, a Tanto and a Shortsword 30% in one, a Wakizashi 25%', () => {
  const total = (templateIndex) => SHORT_BLADE_FOLLOW_UPS[templateIndex].hits * SHORT_BLADE_FOLLOW_UPS[templateIndex].share;
  assert.deepEqual(SHORT_BLADE_FOLLOW_UPS[WEAPONS.Dagger], { hits: 2, share: 0.15 });
  assert.deepEqual(SHORT_BLADE_FOLLOW_UPS[WEAPONS.Tanto], { hits: 1, share: 0.3 });
  assert.deepEqual(SHORT_BLADE_FOLLOW_UPS[WEAPONS.Shortsword], { hits: 1, share: 0.3 });
  assert.deepEqual(SHORT_BLADE_FOLLOW_UPS[WEAPONS.Wakazashi], { hits: 1, share: 0.25 });
  assert.ok(Math.abs(total(WEAPONS.Dagger) - 0.3) < 1e-9);
  assert.equal(Object.keys(SHORT_BLADE_FOLLOW_UPS).length, 4, 'the four short blades, no other weapon');
  assert.equal(shortBladeFollowUpWord(), 'Quick Cut');
});

test('SHORT-BLADE-FOLLOW-UPS: each short blade\'s hits for a blow of 40, and none for a long blade, a fist or a bow', () => {
  const me = player();
  assert.deepEqual(shortBladeFollowUps(me, weapon(WEAPONS.Dagger), 40, ONLINE), [6, 6]);
  assert.deepEqual(shortBladeFollowUps(me, weapon(WEAPONS.Tanto), 40, ONLINE), [12]);
  assert.deepEqual(shortBladeFollowUps(me, weapon(WEAPONS.Shortsword), 40, ONLINE), [12]);
  assert.deepEqual(shortBladeFollowUps(me, weapon(WEAPONS.Wakazashi), 40, ONLINE), [10]);
  for (const templateIndex of [WEAPONS.Longsword, WEAPONS.Katana, WEAPONS.War_Axe, WEAPONS.Mace, WEAPONS.Staff, WEAPONS.Long_Bow])
    assert.deepEqual(shortBladeFollowUps(me, weapon(templateIndex), 40, ONLINE), [], `template ${templateIndex}`);
  assert.deepEqual(shortBladeFollowUps(me, null, 40, ONLINE), [], 'a fist');
});

test('SHORT-BLADE-FOLLOW-UPS: offline, a miss, a peer\'s stand-in and a hit under a whole point give none', () => {
  const dagger = weapon(WEAPONS.Dagger);
  assert.deepEqual(shortBladeFollowUps(player(), dagger, 40, { online: false }), [], 'offline');
  assert.deepEqual(shortBladeFollowUps(player(), dagger, 40), [], 'a page with no online address is offline');
  assert.deepEqual(shortBladeFollowUps(player(), dagger, 0, ONLINE), [], 'a miss');
  assert.deepEqual(shortBladeFollowUps({ ...player(), peer: true }, dagger, 40, ONLINE), [], 'another player\'s stand-in');
  assert.deepEqual(shortBladeFollowUps({ ...player(), isPlayer: false }, dagger, 40, ONLINE), [], 'a foe\'s blow');
  const leastDamage = SHORT_BLADE_FOLLOW_UP_LEAST / SHORT_BLADE_FOLLOW_UPS[WEAPONS.Dagger].share;
  assert.deepEqual(shortBladeFollowUps(player(), dagger, leastDamage - 0.01, ONLINE), [], 'under a whole point: left out, never rounded up');
  assert.equal(shortBladeFollowUps(player(), dagger, leastDamage, ONLINE).length, 2, 'a whole point: both hits');
});

test('SHORT-BLADE-FOLLOW-UPS: a game server\'s record is online with no page address, so its served blow gives the hits', () => {
  assert.deepEqual(shortBladeFollowUps(servedRecord(), weapon(WEAPONS.Shortsword), 40), [12]);
});

test('SHORT-BLADE-FOLLOW-UPS: the follow-up function lands each hit on the struck foe with its word, for the server and the page alike', () => {
  fresh();
  const foe = foeRecord();
  const hits = doorOn([foe]);
  lootPowers.lootFollowUps(servedRecord(), foe.entity, 40, weapon(WEAPONS.Dagger), { wraps: null, blow: true });
  assert.deepEqual(hits, [[6, 'Quick Cut'], [6, 'Quick Cut']], 'the server\'s roll: two hits of 15%');
  hits.length = 0;
  onlinePage(() => lootPowers.lootStrike(player(), foe.entity, 40, weapon(WEAPONS.Wakazashi), { blow: true }));
  assert.deepEqual(hits, [[10, 'Quick Cut']], 'the page\'s own strike online: one hit of 25%');
  hits.length = 0;
  lootPowers.lootStrike(player(), foe.entity, 40, weapon(WEAPONS.Wakazashi), { blow: true });
  assert.deepEqual(hits, [], 'the page\'s strike offline: none');
});

test('SHORT-BLADE-FOLLOW-UPS: never at a player or a warded foe', () => {
  fresh();
  const foe = foeRecord();
  const hits = doorOn([foe]);
  const record = servedRecord();
  const dagger = weapon(WEAPONS.Dagger);
  lootPowers.lootFollowUps(record, { ...player() }, 40, dagger);
  lootPowers.lootFollowUps(record, { ...foe.entity, warded: true }, 40, dagger);
  assert.deepEqual(hits, [], 'a player and a warded foe');
});
