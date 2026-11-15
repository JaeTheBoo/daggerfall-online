// The heart: where it stands, its guardian, the cache's seal, its winner's share, the witness rule and the way back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  heartStands,
  heartGuardianIndex,
  markHeartGuardian,
  heartCacheSpot,
  HEART_PREF,
  HEART_TEXT,
  HEART_WITNESS_S,
  HEART_CACHE_OFFSET_M,
} from '../../../src/systems/dungeon/heartLaw.js';
import { heartPart, markDungeonHeart, HEART_CACHE_KEY } from '../../../src/scenes/dungeon/heartPart.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';
import { DELVE_VAULT_GOLD_PER_LEVEL } from '../../../src/systems/delve/delveVault.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
/** A dungeon location as MapsFile's reader gives one. */
const location = (extra = {}) => ({ name: 'Test Barrow', hasDungeon: true, mapTableData: { mapId: 1234567, dungeonType: 0 }, dungeon: { recordElement: { header: { locationId: 4321 } } }, ...extra });
const blocks = [{ name: 'N0000071.RDB', layout: { castleBlock: false } }];
/** Foe records as collectDungeonEnemies mints them. */
const records = () => [
  { x: 2, y: 0, z: 2, mobileType: 3, reaction: 'hostile' },
  { x: 40, y: -3, z: 5, mobileType: 3, reaction: 'hostile', eliteFoe: true, eliteSeed: 9 },
  { x: 90, y: -6, z: 10, mobileType: 3, reaction: 'hostile' },
  { x: 120, y: -6, z: 0, mobileType: 3, reaction: 'passive' },
  { x: 130, y: -6, z: 0, mobileType: 3, reaction: 'hostile', eliteCopy: true },
];
const START = { x: 0, y: 0, z: 0 };

test('where a heart stands: never a main-story dungeon, the Hold, an Abyss Hollow, a palace or no dungeon', () => {
  assert.equal(heartStands(location(), blocks), true);
  assert.equal(heartStands(location({ hasDungeon: false }), blocks), false);
  assert.equal(heartStands(location({ superTier: true }), blocks), false, 'a Hollow has its Rift');
  assert.equal(heartStands(location(), [{ name: 'S0000999.RDB', layout: { castleBlock: true } }]), false, 'a palace');
  assert.equal(heartStands(location({ mapTableData: { mapId: 187853213, dungeonType: 0 } }), blocks), false, 'Privateer\'s Hold is a main-story dungeon');
});

test('the guardian is the hostile layout foe farthest from the way in - never a passive one or an Elite copy', () => {
  assert.equal(heartGuardianIndex(records(), START), 2);
  assert.equal(heartGuardianIndex([], START), -1);
  assert.equal(heartGuardianIndex(records(), null), 0, 'no way in: the first');
});

test('marking the guardian: an elite with its own trait seed, the only elite of a regular dungeon, one of many in an Elite', () => {
  const r = records();
  assert.equal(markHeartGuardian(r, START, { allowed: true, key: 4321 }), 2);
  assert.equal(r[2].heartGuardian, true);
  assert.equal(r[2].eliteFoe, true);
  assert.ok(Number.isInteger(r[2].eliteSeed));
  assert.equal(r[1].eliteFoe, false, 'a regular dungeon keeps one elite: the guardian takes the drawn one\'s place');
  const e = records();
  markHeartGuardian(e, START, { allowed: true, eliteDungeon: true, key: 4321 });
  assert.equal(e[1].eliteFoe, true, 'an Elite dungeon keeps its own');
  const off = records();
  markHeartGuardian(off, START, { allowed: false });
  assert.equal(off[2].heartGuardian, true);
  assert.equal(off[2].eliteFoe, undefined, 'elites not allowed: a plain guardian');
  assert.equal(off[1].eliteFoe, true, 'and the pick left as it was');
  const again = records();
  markHeartGuardian(again, START, { key: 4321 });
  assert.equal(again[2].eliteSeed, r[2].eliteSeed, 'the same trait on every client');
});

test('the cache stands beside the guardian on the first open bearing', () => {
  const g = { x: 10, y: -2, z: 5 };
  assert.deepEqual(heartCacheSpot(g).at, [10 + HEART_CACHE_OFFSET_M, -2, 5]);
  assert.deepEqual(heartCacheSpot(g, (at, [dx]) => dx !== 1).at, [10, -2, 5 + HEART_CACHE_OFFSET_M]);
  assert.deepEqual(heartCacheSpot(g, () => false).at, [10, -2, 5], 'no open bearing: on the marker');
  assert.equal(heartCacheSpot(null), null);
});

/** A dungeon whose guardian stands, and the api's doors the part reads. */
function dungeon({ dead = false } = {}) {
  const guardian = { src: { x: 90, y: -6, z: 10, heartGuardian: true }, dead };
  const opened = [], said = [], teleports = [], targets = [], namers = [];
  const api = {
    foes: [{ src: { x: 2, y: 0, z: 2 }, dead: false }, guardian],
    openLootList: (items) => opened.push(items),
    startSpawn: () => [1, 2, 3],
    actions: { onTeleport: (t) => teleports.push(t) },
    addActivationTargets: (fn) => { targets.push(fn); return () => targets.splice(targets.indexOf(fn), 1); },
    addActivationNamer: (fn) => { namers.push(fn); return () => namers.splice(namers.indexOf(fn), 1); },
  };
  const engine = { plan: {}, ctx: { api, location: location(), blocks, player: () => ({ level: 7 }), rollPile: () => [{ name: 'pile' }], hud: { add: (t) => said.push(t) } } };
  return { part: heartPart(engine), guardian, opened, said, teleports, namers };
}

test('the cache: sealed while its guardian stands; won by a player who saw it stand, the vault\'s own roll; emptied, it carries them home', () => {
  setPref(HEART_PREF, true);
  const d = dungeon();
  assert.equal(d.part.name, 'heart');
  assert.equal(d.part.press('engine:trap:act:1:2'), null, 'another part\'s key');
  assert.equal(d.part.press(HEART_CACHE_KEY), 1);
  assert.deepEqual(d.said, [HEART_TEXT.sealed()]);
  assert.deepEqual(d.namers.map((f) => f(HEART_CACHE_KEY).subs), [[HEART_TEXT.sealed()]]);
  for (let t = 0; t < HEART_WITNESS_S + 1; t++) d.part.frame(1);
  d.guardian.dead = true;
  d.part.frame(1);
  assert.equal(d.said.at(-1), HEART_TEXT.opened());
  assert.equal(d.part.press(HEART_CACHE_KEY), 1);
  assert.equal(d.opened.length, 1);
  const items = d.opened[0];
  assert.equal(items[1].name, 'pile', 'the piece, then the dungeon\'s own pile');
  const gold = items.at(-1).stackCount;
  assert.ok(gold >= Math.round(0.8 * DELVE_VAULT_GOLD_PER_LEVEL * 7) && gold <= Math.round(1.2 * DELVE_VAULT_GOLD_PER_LEVEL * 7), `then the gold at the opener's level (${gold})`);
  assert.equal(d.part.contents(HEART_CACHE_KEY), items);
  // the save keeps the share; a press opens the same list
  assert.deepEqual(d.part.snapshot(), { items });
  d.part.press(HEART_CACHE_KEY);
  assert.equal(d.opened[1], items, 'the same share, never rolled twice');
  // emptied: the way back
  items.length = 0;
  assert.deepEqual(d.namers.map((f) => f(HEART_CACHE_KEY).subs), [[HEART_TEXT.stoneHint()]]);
  d.part.press(HEART_CACHE_KEY);
  assert.deepEqual(d.teleports, [{ pos: [1, 2, 3], yawDeg: 0 }]);
  assert.equal(d.said.at(-1), HEART_TEXT.returned());
  // the guardian stands again: a new heart, sealed until its next fall is seen
  d.guardian.dead = false;
  d.part.frame(1);
  assert.equal(d.part.state().items, null);
  d.part.press(HEART_CACHE_KEY);
  assert.equal(d.said.at(-1), HEART_TEXT.sealed());
});

test('the witness rule: a guardian that fell before the player saw it stand opens nothing for them', () => {
  setPref(HEART_PREF, true);
  const late = dungeon({ dead: true });
  late.part.frame(1);
  late.part.press(HEART_CACHE_KEY);
  assert.deepEqual(late.opened, []);
  assert.equal(late.said.at(-1), HEART_TEXT.wonBefore());
  const quick = dungeon();
  quick.part.frame(1);
  quick.guardian.dead = true;
  quick.part.frame(1);
  quick.part.press(HEART_CACHE_KEY);
  assert.deepEqual(quick.opened, [], 'a fall the player had seen stand for less than the witness time');
  // a loaded save that won it keeps its share
  const loaded = dungeon({ dead: true });
  loaded.part.restore({ items: [{ name: 'kept' }] });
  loaded.part.press(HEART_CACHE_KEY);
  assert.deepEqual(loaded.opened, [[{ name: 'kept' }]]);
});

test('the host marks the heart\'s guardian once, after its elite pick, gated on the row', () => {
  setPref(HEART_PREF, true);
  const r = records();
  assert.equal(markDungeonHeart(r, location(), blocks, START, { allowed: true }), 2);
  setPref(HEART_PREF, false);
  const off = records();
  assert.equal(markDungeonHeart(off, location(), blocks, START), -1);
  assert.equal(off[2].heartGuardian, undefined);
  setPref(HEART_PREF, true);
  assert.equal(heartPart({ plan: {}, ctx: { api: { foes: [] }, location: location({ superTier: true }), blocks } }), null, 'no heart, no part');
  const dc = rd('src/scenes/dungeonContext.js');
  const mark = dc.indexOf('  markDungeonHeart(enemies, dfLocation, dungeon.blocks, dungeon.enterMarker ?? dungeon.startMarker ?? null, { allowed: elitesAllowed(');
  assert.ok(mark > dc.indexOf('pickDungeonElites(enemies,') && mark < dc.indexOf('for (const e of enemies) await buildFoeAt(e);'), 'after the elite pick, before a foe is built');
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /\bheartPart\b/);
});
