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
import { createDungeonEngine } from '../../../src/scenes/dungeon/dungeonEngine.js';
import { DELVE_CHEST_MODEL } from '../../../src/scenes/delve/delvePieces.js';
import { Collider } from '../../../src/player/collider.js';
import { RDB_SIDE } from '../../../src/world/rdbLayout.js';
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

test('the guardian stands where a walk comes: an interior block\'s marker before a border cap\'s, the dry before the drowned', () => {
  const lay = (name, originX, waterLevel) => ({ name, originX, originZ: 0, layout: waterLevel == null ? {} : { waterLevel } });
  const caps = [lay('N0000001.RDB', 0), lay('N0000002.RDB', RDB_SIDE, 0), lay('B0000003.RDB', 2 * RDB_SIDE)];
  const foe = (x, y = 0) => ({ x, y, z: 10, mobileType: 3, reaction: 'hostile' });
  const list = [foe(10), foe(RDB_SIDE + 10, -2), foe(2 * RDB_SIDE + 30)];
  assert.equal(heartGuardianIndex(list, START), 2, 'with no blocks told, the farthest');
  assert.equal(heartGuardianIndex(list, START, { blocks: caps }), 0, 'the cap is out, and the next block\'s marker stands under its water');
  assert.equal(heartGuardianIndex(list, START, { blocks: caps, floorOf: () => 1 }), 1, 'its floor over the water: dry');
  assert.equal(heartGuardianIndex([list[2]], START, { blocks: caps }), 0, 'every marker in a cap: the cap\'s');
});

test('the guardian keeps the elite rules: a champion stays a champion, a kind under the floor stays plain, a class foe by the party\'s level', () => {
  const champ = records();
  champ[2].champion = 1;
  markHeartGuardian(champ, START, { key: 4321 });
  assert.equal(champ[2].heartGuardian, true);
  assert.ok(!champ[2].eliteFoe, 'one or the other');
  assert.equal(champ[1].eliteFoe, true, 'and the drawn elite stays');
  const rat = records();
  rat[2].mobileType = 0;
  markHeartGuardian(rat, START, { key: 4321 });
  assert.ok(!rat[2].eliteFoe, 'a level-1 kind is never an elite');
  const knight = records();
  knight[2].mobileType = 128 + 6;
  markHeartGuardian(knight, START, { key: 4321, classLevel: 2 });
  assert.ok(!knight[2].eliteFoe, 'offline, a level-2 party\'s class foe');
  const strong = records();
  strong[2].mobileType = 128 + 6;
  markHeartGuardian(strong, START, { key: 4321, classLevel: 5 });
  assert.equal(strong[2].eliteFoe, true);
});

test('the cache stands on the floor under the guardian\'s marker, not at the marker\'s height', async () => {
  setPref(HEART_PREF, true);
  const collider = new Collider(() => -100);
  collider.addMesh('dungeon', new Float32Array([60, -6, -20, 120, -6, -20, 120, -6, 40, 60, -6, 40]), new Uint32Array([0, 2, 1, 0, 3, 2]), [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  const draws = [];
  const api = {
    foes: [{ src: { x: 90, y: -5.2, z: 10, heartGuardian: true }, dead: false }],
    collider,
    dynamicDraws: draws,
    addActivationTargets: () => null,
    addActivationNamer: () => null,
  };
  const cpu = { positions: new Float32Array([-0.5, 0, -0.5, 0.5, 0.8, 0.5]), indices: new Uint32Array([0, 1, 0]) };
  const deps = { getGpuMesh: () => ({}), cpuModels: new Map([[DELVE_CHEST_MODEL, cpu]]) };
  const part = heartPart({ plan: {}, ctx: { api, deps, location: location(), blocks } });
  part.frame(1);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(draws.length, 1);
  const m = draws[0].object.matrix;
  assert.ok(Math.abs(m[13] - -6) < 1e-4, `the chest's foot on the floor (${m[13]})`);
  assert.ok(Math.abs(Math.hypot(m[12] - 90, m[14] - 10) - HEART_CACHE_OFFSET_M) < 1e-4, 'beside the marker');
  part.destroy();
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
  return { part: heartPart(engine), guardian, opened, said, teleports, namers, api };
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
  // the save keeps the share and whose it is - a copy, so a later take does not reach a save already made
  const saved = d.part.snapshot();
  assert.deepEqual(saved, { items: [...items], mine: true });
  assert.notEqual(saved.items, items);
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
  assert.deepEqual(late.namers.map((f) => f(HEART_CACHE_KEY).subs), [[HEART_TEXT.wonBefore()]], 'the plaque says so before a press');
  late.part.press(HEART_CACHE_KEY);
  assert.deepEqual(late.opened, []);
  assert.equal(late.said.at(-1), HEART_TEXT.wonBefore());
  const quick = dungeon();
  quick.part.frame(1);
  quick.guardian.dead = true;
  quick.part.frame(1);
  quick.part.press(HEART_CACHE_KEY);
  assert.deepEqual(quick.opened, [], 'a fall the player had seen stand for less than the witness time');
  // a loaded save that won it keeps its share, a copy of the save's
  const loaded = dungeon({ dead: true });
  const rec = { items: [{ name: 'kept' }], mine: true };
  loaded.part.restore(rec);
  loaded.part.press(HEART_CACHE_KEY);
  assert.deepEqual(loaded.opened, [[{ name: 'kept' }]]);
  loaded.opened[0].length = 0;
  assert.equal(rec.items.length, 1, 'a take after the load leaves the save as it was');
});

test('the save carries the winner: a load whose heart was won but not yet opened still opens it; a load with none forgets the visit', () => {
  setPref(HEART_PREF, true);
  const d = dungeon();
  for (let t = 0; t < HEART_WITNESS_S + 1; t++) d.part.frame(1);
  d.guardian.dead = true;
  d.part.frame(1);
  const saved = d.part.snapshot();
  assert.deepEqual(saved, { items: null, mine: true }, 'won, never pressed');
  const again = dungeon({ dead: true });
  again.part.restore(saved);
  again.part.frame(1);
  assert.ok(!again.said.includes(HEART_TEXT.opened()), 'the first frame after a load is no news');
  again.part.press(HEART_CACHE_KEY);
  assert.equal(again.opened.length, 1, 'its winner rolls it');
  again.part.restore(null);
  assert.equal(again.part.snapshot(), null);
  assert.equal(again.part.state().mine, false);
  // a player who has watched the guardian stand loads a save where it lies won: no second word of its opening
  const watcher = dungeon();
  for (let t = 0; t < HEART_WITNESS_S + 1; t++) watcher.part.frame(1);
  watcher.guardian.dead = true;
  watcher.part.restore(saved);
  watcher.part.frame(1);
  assert.ok(!watcher.said.includes(HEART_TEXT.opened()));
  assert.equal(watcher.part.state().mine, true);
});

test('the guardian is found by its place in the list: a respawn rebuilt in place is a new heart, and no frame scans the list', () => {
  setPref(HEART_PREF, true);
  // a dungeon whose guardian is not there looks for it about once a second, never every frame
  let scans = 0;
  const api = { foes: [{ src: { x: 1, y: 0, z: 1 }, dead: false }], addActivationTargets: () => null, addActivationNamer: () => null };
  api.foes.findIndex = function (...args) {
    scans++;
    return Array.prototype.findIndex.apply(this, args);
  };
  const lone = heartPart({ plan: {}, ctx: { api, location: location(), blocks } });
  for (let t = 0; t < 60; t++) lone.frame(1 / 60);
  assert.ok(scans <= 2, `one second of frames, ${scans} looks`);
  // won, then the respawn stands a new body, built from a copy of the record, in the same place
  const d = dungeon();
  for (let t = 0; t < HEART_WITNESS_S + 1; t++) d.part.frame(1);
  d.guardian.dead = true;
  d.part.frame(1);
  assert.equal(d.part.state().mine, true);
  const risen = { src: { ...d.guardian.src }, dead: false };
  d.api.foes[1] = risen;
  d.part.frame(1);
  assert.equal(d.part.state().guardian, risen, 'the new body in its place');
  assert.equal(d.part.state().mine, false, 'it stands again: a new heart, sealed');
  assert.equal(d.part.press(HEART_CACHE_KEY), 1);
  assert.equal(d.said.at(-1), HEART_TEXT.sealed());
});

test('the host marks the heart\'s guardian once, after its elite pick, gated on the row', () => {
  setPref(HEART_PREF, true);
  const r = records();
  assert.equal(markDungeonHeart(r, location(), blocks, START, { allowed: true }), 2);
  const capped = records();
  const laid = [{ name: 'N0000071.RDB', originX: 0, originZ: 0, layout: {} }, { name: 'B0000001.RDB', originX: 60, originZ: 0, layout: {} }];
  assert.equal(markDungeonHeart(capped, location(), laid, START, { allowed: true }), 1, 'the host\'s blocks keep it out of a cap');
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
