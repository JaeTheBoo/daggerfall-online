// WILD1 (2026-10-07, bible/11-Multiplayer/Wild-Zone.md): THE OPEN ZONE - its foes, what a death in it keeps and drops,
// the respawn's clear ground and the death screen's hold. Its ground is the Eltheric Ocean past Veilhaven's peace
// (systems/wild/etherWild.js): no province is the zone's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  WILD_FOE_HEALTH_MULT, WILD_FOE_DAMAGE_MULT, WILD_RING_LOOT, WILD_DEATH_HOLD_S, applyWildFoe, setWildDeath, wildDeath,
  wildDeathLines, setWildHere, wildHere, wildZoneKind,
} from '../../src/systems/wild/wildZone.js';
import { ETHER_KIND } from '../../src/systems/wild/etherWild.js';   // the sea registers the zone's words: its only ground
import { keptOnWildDeath, wildCanLose, takeWildDrop, wornOffer, wildRecord, wildChunks, wildSpawnSpot } from '../../src/systems/wild/wildDeath.js';
import { DeathScreen, DEATH_AUTO_RISE_S } from '../../src/ui/deathScreen.js';
import { TEMPLATES } from '../../src/systems/useItem.js';
import { letterOfCredit } from '../../src/systems/inventory.js';   // LETTERS-DROP / KEEP-WALLET: the pieces as their producers mint them
import { mintWallet } from '../../src/systems/walletItem.js';
import { sigilStone, welkyndShards } from '../../src/systems/gate/gateSpoils.js';

test('WILD1: the zone\'s numbers are the owner\'s', () => {
  assert.deepEqual([WILD_FOE_HEALTH_MULT, WILD_FOE_DAMAGE_MULT], [4, 4], '"Mobs are 4x stronger"');
  assert.equal(WILD_RING_LOOT.at(-1), 2, '"twice gold and twice the dropchance for rarity items and double drops" - in the heart');
  assert.equal(WILD_DEATH_HOLD_S, 10, 'PIN MOVED (DEATH-10): "give death a 10 second timer", "for pve and pvp" (PVP-RISE: a minute)');
});

test('WILD1: a foe of the zone - four times its health and its blows over an elite\'s, once; a puppet its blows alone', () => {
  const e = { maxHealth: 50, health: 50, damageScale: 3, healthMult: 5 };
  assert.equal(applyWildFoe(e), true);
  // PVPDUNGEONS: and its ring's share on top (no ring said: the heart's, twice)
  assert.deepEqual([e.maxHealth, e.health, e.damageScale, e.healthMult], [400, 400, 24, 40]);
  assert.equal(applyWildFoe(e), false, 'never twice');
  assert.equal(e.maxHealth, 400);
  const f = { maxHealth: 40, health: 40 };
  applyWildFoe(f, { ring: 1 });
  assert.deepEqual([f.maxHealth, f.damageScale], [200, 5], 'the foothills: +25% over the zone\'s four times');
  const p = { maxHealth: 30, health: 30 };
  applyWildFoe(p, { own: false });
  assert.deepEqual([p.maxHealth, p.health, p.damageScale], [30, 30, 8], 'its maximum is its owner\'s word');
});

test('WILD1: a death keeps the consumables and what never changes hands, drops the bag - never what is worn, and (STORE-KEEPS) never the cart', () => {
  const potion = { group: 'UselessItems1', templateIndex: TEMPLATES.Glass_Bottle };
  const torch = { group: 'UselessItems2', templateIndex: TEMPLATES.Torch };
  const sword = { group: 'Weapons', templateIndex: 120, equipSlot: 5 };
  const helm = { group: 'Armor', templateIndex: 102, equipSlot: 0 };
  const loose = { group: 'Armor', templateIndex: 103 };
  const quest = { group: 'Armor', templateIndex: 104, questItem: true };
  const cart = { group: 'Transportation', templateIndex: 1 };
  const book = { group: 'UselessItems2', templateIndex: TEMPLATES.Spellbook };
  const cargo = { group: 'Weapons', templateIndex: 121 };
  assert.ok(keptOnWildDeath(potion) && keptOnWildDeath(torch), '"except campfires, torches, potions etc"');
  assert.ok(!wildCanLose(potion) && !wildCanLose(quest) && !wildCanLose(cart) && !wildCanLose(book));
  assert.ok(wildCanLose(sword), 'a worn piece may leave - to a killer\'s choice');
  const items = [potion, sword, loose, quest, cart, torch, book, helm];
  const wagon = [cargo];
  const drop = takeWildDrop(items, wagon);
  assert.deepEqual(drop, [loose], 'the bag alone');   // PIN MOVED (STORE-KEEPS, 2026-10-26, the owner: "Make it where you cant lose your wagon/horse or anything stored on death"): it was [loose, cargo], the bag first, then the cart
  assert.deepEqual(items, [potion, sword, quest, cart, torch, book, helm], 'the rest stays, in its order');
  assert.deepEqual(wagon, [cargo], 'the cart is storage: its cargo stays');   // PIN MOVED (STORE-KEEPS): it was [], "it also loses all loot in it"
  assert.deepEqual(wornOffer(items), [sword, helm], 'the killer\'s choice: the worn pieces a death lets go');
  const rec = wildRecord({ ...sword, questItem: true });
  assert.equal(rec.equipSlot, undefined); assert.equal(rec.questItem, undefined);
  assert.deepEqual(wildChunks([1, 2, 3, 4, 5], 2), [[1, 2], [3, 4], [5]]);
});

test('LETTERS-DROP and KEEP-WALLET (2026-10-09): a death in the zone drops a letter of credit at its whole value, from the bag (STORE-KEEPS: never the cart\'s), never a quest\'s; the wallet and the Embers and Shards it holds stay with the fallen (mutants: the letter kept; the wallet\'s guard gone - equivalent, every piece it holds is bound by its row)', () => {
  const wallet = mintWallet(), embers = Object.assign(sigilStone(), { stackCount: 4 }), shards = welkyndShards(3);
  const letter = letterOfCredit(25000), carted = letterOfCredit(900), quests = { ...letterOfCredit(10), questItem: true };
  for (const kept of [wallet, embers, shards, quests]) assert.equal(wildCanLose(kept), false, `${kept.name}: kept`);
  assert.equal(wildCanLose(letter), true, '"letter of credits should be dropped"');
  const items = [wallet, letter, embers, quests, shards], wagon = [carted];
  const drop = takeWildDrop(items, wagon);
  assert.deepEqual(drop, [letter], 'the bag\'s letter; the cart\'s stays');   // PIN MOVED (STORE-KEEPS, 2026-10-26): it was [letter, carted], the bag's letter, then the cart's
  assert.deepEqual(wagon, [carted], 'the cart is storage');
  assert.deepEqual(drop.map((l) => wildRecord(l).value), [25000], 'at its whole value');
  assert.deepEqual(items, [wallet, embers, quests, shards], '"the wallet shouldnt drop in the zone" - nor what it holds');
});

test('WILD1: the rise\'s clear ground - off every other body, facing open ground for the team', () => {
  const at = wildSpawnSpot([0, 0, 0], { bodies: [[0, 0, 0], [0, 0, 2]], yaw: 0, room: 2.5, step: 2 });
  assert.ok(Math.hypot(at.pos[0], at.pos[2]) >= 2, 'never on a body');
  assert.ok(Math.hypot(at.pos[0] - 0, at.pos[2] - 2) >= 2.5);
  const walled = wildSpawnSpot([0, 0, 0], { clear: (p, yaw) => Math.abs(yaw - Math.PI) < 1e-9 });
  assert.equal(walled.yaw, Math.PI, 'the bearing whose back is open');
  assert.deepEqual(wildSpawnSpot([3, 1, 4], { clear: () => false }).pos, [3, 1, 4], 'nothing better: the marker itself');
});

test('WILD1: the death screen holds its WILD_DEATH_HOLD_S (10 s, DEATH-10) in the zone and Enter rises at once; its lines say what it cost', () => {
  const realDoc = globalThis.document;
  try {
    setWildDeath(null);
    const s = new DeathScreen({ online: true });
    assert.equal(s.holdSeconds, DEATH_AUTO_RISE_S);   // PIN MOVED (DEATH-10)
    setWildDeath({ killer: 'Ria', dropped: 3 });
    assert.equal(s.holdSeconds, WILD_DEATH_HOLD_S);
    assert.equal(s.respawnIn, WILD_DEATH_HOLD_S);   // PIN MOVED (DEATH-10): 10, the PvE wait
    s.input('confirm');
    assert.equal(s.sequence.reset, true, 'PIN MOVED (DEATH-10): Enter rises at once in the zone too');
    assert.deepEqual(wildDeathLines(wildDeath()), ['Ria may take one uninsured worn piece of yours, or gold.', '3 things you carried lie where you fell, for ten minutes.', 'Past the Veil the dead rise after 10 seconds.']);   // the sea's, the zone's only ground   // PIN MOVED (PVP-WORDS): 'Ria may claim one piece of your worn gear.'
    setWildDeath({ killer: 'Ria', dropped: 0, claimed: 'Iron Helm' });
    assert.equal(wildDeathLines()[0], 'Ria took your Iron Helm.');
  } finally { setWildDeath(null); globalThis.document = realDoc; }
});

test('WILD1: the live flag - on, on the sea\'s ground unless another is named; off, no ground', () => {
  setWildHere(true); assert.equal(wildHere(), true); assert.equal(wildZoneKind(), ETHER_KIND);
  setWildHere(false); assert.equal(wildHere(), false); assert.equal(wildZoneKind(), null);
});
