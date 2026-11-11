// @ts-check
// THE TEST ROOM'S DOORS FOR THE NEXT RELEASE (systems/testRoom.js, scenes/testRoomDoors.js, scenes/forgeHall.js): the
// songs in a tavern, the forge hall of class foes, every metal's weapons at each wear tier, and the ride's cart.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  TEST_MUSIC, TEST_MUSIC_TEXT, TEST_HALL, TEST_WEAPONS, TEST_RIDE, TEST_WEAR, TEST_WEAPON_KINDS, testEntryById, testPresetById,
  seedTestWeapons, seedTestInstruments, seedTestCart, learnTestSongs, testDoorBeginsNoStory, TEST_SEA, TEST_LOOT,
} from '../../src/systems/testRoom.js';
import { totalWeight } from '../../src/systems/inventory.js';
import { MINSTREL_PLAY_H } from '../../src/systems/livingWorld/dayPlan.js';
import { weaponWearTier } from '../../src/combat/weaponWear.js';
import { hasCart } from '../../src/systems/inventorySession.js';
import { isInstrumentTemplate } from '../../src/systems/instruments/instrumentIds.js';
import { SONGS } from '../../src/systems/instruments/songScores.js';
import { knowsSong, _resetSongbookForTests } from '../../src/systems/instruments/songbook.js';
import { sheetSongOf } from '../../src/systems/instruments/songSheets.js';
import { hotbarEntry, HOTBAR_SIZE } from '../../src/systems/quickslots.js';
import { getPref } from '../../src/systems/uiPrefs.js';
import { hallRoster, dressHallFoe, hallWeaponOf, hallPlace, HALL_METALS, createForgeHall } from '../../src/scenes/forgeHall.js';
import { wantTestRoomDoors, testRoomFrame, _resetTestRoomDoors, TAVERN_RETRY_MS } from '../../src/scenes/testRoomDoors.js';
import { dressedLook } from '../../src/systems/studioArt/forgeDressed.js';
import { EQUIP_SLOTS, equipTableOf } from '../../src/systems/equip.js';
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };

const words = (/** @type {string} */ s) => s.split(/\s+/).filter(Boolean).length;

test('TRN1: the three doors resolve to a preset and their own word, start where they must, and say what they hold in plain words', () => {
  for (const [door, flag] of [[TEST_MUSIC, 'music'], [TEST_HALL, 'hall'], [TEST_WEAPONS, 'weapons']]) {
    const entry = /** @type {any} */ (testEntryById(door.id));
    assert.equal(entry.preset, testPresetById(door.preset), `${door.id}: a real preset`);
    assert.equal(entry[flag], true, `${door.id}: its own word`);
    assert.ok(words(door.blurb) <= 40, `${door.id}: at most 40 words`);
    for (const sentence of door.blurb.split(/(?<=\.)\s+/)) assert.ok(words(sentence) <= 25, `${door.id}: ${sentence}`);
  }
  for (const line of Object.values(TEST_MUSIC_TEXT)) assert.ok(words(line) <= 25);
  assert.deepEqual(TEST_MUSIC.door, { blockIndex: 676, recordIndex: 6, doorIndex: 0, buildingKey: 197894 }, 'The Beaver and Bird, Daggerfall');
  assert.match(TEST_RIDE.blurb, /cart/);
  assert.ok(words(TEST_RIDE.blurb) <= 40);
  assert.doesNotMatch(TEST_HALL.blurb, /console/, 'players have no console');
});

test('TRN1b: a door begins no story (no welcome tour, no courier\'s letter takes its first keys), a plain preset does; the music door starts in the minstrels\' evening', () => {
  for (const id of [TEST_RIDE.id, TEST_SEA.id, TEST_LOOT.id, TEST_MUSIC.id, TEST_HALL.id, TEST_WEAPONS.id]) assert.equal(testDoorBeginsNoStory(testEntryById(id)), true, id);
  assert.equal(testDoorBeginsNoStory(testEntryById('nord-warrior')), false);
  assert.equal(testDoorBeginsNoStory(null), false);
  const tod = /** @type {any} */ (testEntryById(TEST_MUSIC.id)).tod;
  assert.ok(tod >= MINSTREL_PLAY_H[0] * 60 && tod < MINSTREL_PLAY_H[1] * 60, 'a minute the minstrels play the taverns');
  const host = readFileSync(new URL('../../src/scenes/testPresetHost.js', import.meta.url), 'utf8');
  assert.match(host, /if \(Number\.isFinite\(testEntry\?\.tod\) && !params\.has\('tod'\) && !sharedClockOn\(\)\) setWorldMinutes\(/, 'the door\'s minute, unless ?tod= says another');
  assert.match(host, /if \(testDoorBeginsNoStory\(testEntry\)\) starts\?\.begin\?\.\(\(\) => \{\}\);\n\s+if \(testPreset\) \{/, 'the story begun empty before the game start can begin it');
});

test('TRN2: the weapons door holds each of the seven kinds in each of the ten metals, new and at Used, Worn and Battered', () => {
  const entity = { items: [] };
  const added = seedTestWeapons(entity);
  assert.equal(added.length, TEST_WEAPON_KINDS.length * 10 * TEST_WEAR.length);
  assert.equal(totalWeight(entity.items), 0, 'they weigh nothing: the pack\'s encumbrance is the character\'s own');
  assert.equal(TEST_WEAPON_KINDS.length, 7);
  for (const template of TEST_WEAPON_KINDS) {
    for (let metal = 0; metal <= 9; metal++) {
      const tiers = added.filter((w) => w.templateIndex === template && w.material === metal).map((w) => weaponWearTier(w));
      assert.deepEqual(tiers, [0, 1, 2, 3], `${template}/${metal}: new, then each wear tier in turn`);
    }
  }
});

test('TRN3: the music door puts the four instruments on the hotbar and spare sheets in the pack; every song is learnt once the player stands', () => {
  _resetSongbookForTests();
  const entity = { items: [] };
  const added = seedTestInstruments(entity);
  assert.equal(added.length, 4);
  assert.ok(added.every((item) => isInstrumentTemplate(item.templateIndex)));
  const bar = Array.from({ length: HOTBAR_SIZE }, (_, i) => hotbarEntry(i)).filter(Boolean);
  assert.equal(bar.filter((entry) => entry.type === 'item' && entry.kind === 'use').length, 4, 'all four on the hotbar, a press raising each');
  assert.ok(entity.items.filter((item) => sheetSongOf(item)).length >= 1, 'a spare sheet');
  assert.equal(getPref('quickbarStyle'), 'hotbar', 'the hotbar shown');
  assert.ok(!SONGS.every((song) => knowsSong(song.key)), 'not yet: the boot lays the songbook fresh');
  learnTestSongs();
  assert.ok(SONGS.every((song) => knowsSong(song.key)), 'every song known');
});

test('TRN4: the ride\'s cart is minted once', () => {
  const entity = { items: [] };
  assert.equal(seedTestCart(entity), true);
  assert.equal(hasCart(entity.items), true);
  assert.equal(seedTestCart(entity), false, 'once');
});

test('TRN5: the forge hall stands every class the forge draws on each body it has, each in a full suit of one metal and its own weapon in that metal', () => {
  const roster = hallRoster();
  const archives = new Set(roster.map((m) => m.archive));
  for (const [archive, look] of Object.entries(LOOKS.looks)) {
    if (look.weapon) assert.ok(archives.has(Number(archive)), `${archive}: in the hall`);   // a person of the town carries none, and is no foe
  }
  assert.ok(roster.every((m) => m.type >= 128 && m.type <= 146), 'the class foes alone');
  assert.equal(HALL_METALS.length, 12);
  for (const member of roster) {
    const entity = {};
    dressHallFoe(entity, member, 'Ebony');
    const slots = equipTableOf(entity);
    assert.equal(slots[EQUIP_SLOTS.RightHand]?.templateIndex, hallWeaponOf(member), `${member.type}: its weapon`);
    assert.equal(slots[EQUIP_SLOTS.ChestArmor]?.material, 519, `${member.type}: an ebony cuirass`);
    assert.deepEqual(/** @type {any} */ (entity).items, [], 'it drops nothing');
    const look = dressedLook(member.archive, slots);
    assert.ok(look?.gear.includes('cuirass_ebony'), `${member.archive}: the forge draws the suit`);
  }
  const archer = roster.find((m) => m.type === 141);
  assert.equal(archer && hallWeaponOf(archer), 130, 'the archer holds a long bow');
  // men in the near row, women behind, both centred on the player's line of sight
  const near = hallPlace([0, 0, 0], 0, 0, 1, 'male'), far = hallPlace([0, 0, 0], 0, 0, 1, 'female');
  assert.ok(near[2] > 0 && far[2] > near[2] && Math.abs(near[0]) < 1e-9);
});

/** A street pool that records its stands. */
function fakePool() {
  const stood = [];
  return {
    stood,
    removed: [],
    spawnFoe(type, at, opts) {
      const entity = { health: 50 };
      opts.kit?.(entity);
      const f = { type, at, opts, entity, ai: { isHostile: true, yaw: 0, feet: at }, mobile: { update() {} } };
      stood.push(f);
      return Promise.resolve(f);
    },
    removeFoe(f) { this.removed.push(f); },
    removeCorpse() {},
    damageFoe() {},
  };
}

test('TRN6: the doors wait for the first stand - then the songs are learnt, the tavern is walked into as soon as its block stands (tried again while the city builds, given up once it has), and the hall stands chained', async () => {
  _resetSongbookForTests();
  _resetTestRoomDoors();
  const said = [], talk = { say: (line) => said.push(line) };
  const entered = [];
  let built = false;   // the tavern's block, whose door restoreInterior finds
  const modes = { mode: 'exterior', restoreInterior: (saved, pos, opts) => { entered.push([saved, pos, opts]); return Promise.resolve(built); } };
  const player = { pos: [0, 0, 0] }, cam = { yaw: 0 };
  const tick = () => new Promise((r) => setTimeout(r, 0));
  wantTestRoomDoors(testEntryById('music'));
  testRoomFrame(false, modes, null, player, cam, false, talk, 0);
  assert.equal(entered.length, 0, 'not before the player stands');
  testRoomFrame(true, modes, null, player, cam, 3, talk, 0);
  assert.ok(SONGS.every((song) => knowsSong(song.key)), 'the songs at the first stand');
  assert.equal(entered.length, 1, 'tried while the city builds');
  await tick();
  assert.deepEqual(said, [], 'no door yet: nothing said, tried again');
  testRoomFrame(true, modes, null, player, cam, 3, talk, 1);
  assert.equal(entered.length, 1, 'not again before TAVERN_RETRY_MS');
  built = true;
  testRoomFrame(true, modes, null, player, cam, 3, talk, performance.now() + TAVERN_RETRY_MS);
  testRoomFrame(true, modes, null, player, cam, 3, talk, performance.now() + TAVERN_RETRY_MS);
  assert.equal(entered.length, 2, 'once a try');
  assert.deepEqual(entered[1], [{ door: TEST_MUSIC.door }, null, { strictDoor: true }]);
  await tick();
  assert.deepEqual(said, [TEST_MUSIC_TEXT.inside], 'inside before the city has built');
  // a city built with no such door: said once, never tried again
  _resetTestRoomDoors();
  built = false;
  wantTestRoomDoors(testEntryById('music'));
  testRoomFrame(true, modes, null, player, cam, 0, talk, 0);
  await tick();
  testRoomFrame(true, modes, null, player, cam, 0, talk, performance.now() + 10 * TAVERN_RETRY_MS);
  assert.equal(entered.length, 3);
  assert.deepEqual(said.slice(1), [TEST_MUSIC_TEXT.outside], 'given up once the city has built');

  const pool = fakePool();
  wantTestRoomDoors(testEntryById('hall'));
  testRoomFrame(true, modes, pool, player, cam, 0, talk);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(pool.stood.length, hallRoster().length, 'every member stood');
  for (const f of pool.stood) {
    assert.equal(f.entity.bout?.chained, true, 'chained');
    assert.equal(f.ai.isHostile, false, 'standing still');
    assert.equal(f.opts.transient && f.opts.loose && f.opts.eliteFoe === false && f.opts.champion === null, true, 'never saved, capped or promoted');
  }
  _resetTestRoomDoors();
  assert.equal(pool.removed.length, pool.stood.length, 'taken down');
});

test('TRN7: the hall\'s console word changes the metal and lets the chain go', async () => {
  const pool = fakePool(), said = [];
  const hall = createForgeHall({ foes: pool, player: { pos: [0, 0, 0] }, cam: { yaw: 0 }, say: (line) => said.push(line), win: null });
  await hall.stand();
  assert.equal(hall.metal(), 'Steel');
  hall.command(['metal', 'daedric']);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(hall.metal(), 'Daedric');
  assert.ok(pool.stood.slice(-hallRoster().length).every((f) => equipTableOf(f.entity)[EQUIP_SLOTS.ChestArmor]?.material === 521), 'stood again in daedric');
  hall.command(['fight']);
  assert.ok(hall.members().filter(Boolean).every((f) => f.ai.isHostile && f.entity.bout === null), 'the chain let go');
  hall.command(['metal', 'tin']);
  assert.match(said.at(-1), /No metal called tin/);
  hall.dispose();
});

/** A street pool with its live list, as exteriorFoes.js keeps one. */
function listPool() {
  const pool = fakePool();
  const foes = [];
  const spawn = pool.spawnFoe.bind(pool);
  return Object.assign(pool, {
    foes,
    spawnFoe(type, at, opts) { return spawn(type, at, opts).then((f) => { foes.push(f); return f; }); },
    removeFoe(f) { pool.removed.push(f); const i = foes.indexOf(f); if (i >= 0) foes.splice(i, 1); },
  });
}
/** A window's key listeners, pressed by hand. */
function fakeWin() {
  const on = [];
  return {
    on,
    addEventListener(type, fn) { on.push(fn); },
    removeEventListener(type, fn) { const i = on.indexOf(fn); if (i >= 0) on.splice(i, 1); },
    press(code, extra = {}) {
      const e = { code, repeat: false, ctrlKey: false, altKey: false, metaKey: false, target: null, prevented: false, preventDefault() { this.prevented = true; }, ...extra };
      for (const fn of [...on]) fn(e);
      return e;
    },
  };
}

test('TRN9: the hall\'s - and = step the metal in free play alone, once a press; each member is chained as it lands; a sweep of the street takes the hall and its keys down', async () => {
  const pool = listPool(), win = fakeWin(), said = [];
  let free = true;
  const hall = createForgeHall({ foes: pool, player: { pos: [0, 0, 0] }, cam: { yaw: 0 }, say: (line) => said.push(line), win, free: () => free });
  const standing = hall.stand();
  await new Promise((r) => setTimeout(r, 0));
  assert.ok(hall.members().filter(Boolean).every((f) => f.entity.bout?.chained && f.ai.isHostile === false), 'chained as each lands');
  assert.equal(said.length, 1, 'said once, at the first');
  await standing;
  assert.equal(win.press('Equal', { repeat: true }).prevented, true, 'a held key is the hall\'s');
  assert.equal(hall.metal(), 'Steel', 'but steps nothing');
  free = false;
  assert.equal(win.press('Equal').prevented, false, 'under a window, or off the street, the key is not the hall\'s');
  assert.equal(hall.metal(), 'Steel');
  free = true;
  assert.equal(win.press('Equal').prevented, true);
  assert.equal(hall.metal(), 'Silver');
  assert.equal(win.press('Minus', { ctrlKey: true }).prevented, false, 'a chord is not');
  await new Promise((r) => setTimeout(r, 0));
  hall.frame();
  assert.equal(win.on.length, 1, 'standing: its keys stand');
  pool.foes.length = 0;   // a load's sweep (exteriorFoes.js destroy)
  hall.frame();
  assert.equal(win.on.length, 0, 'swept: its keys are let go');
  win.press('Minus');
  hall.command(['next']);
  assert.equal(hall.metal(), 'Silver', 'and it answers nothing more');
});

test('TRN8: the wiring - the host fires the doors from its spawn gate beside the ride and the sea, and the pool lays a caller\'s kit before the sprite is dressed', () => {
  const world = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');
  assert.match(world, /if \(seaTestWanted && playerSpawned\) seaTest\(\);[^\n]*\n\s+testRoomFrame\(playerSpawned, modes, exteriorFoes, player, cam, building \|\| queue\.length \|\| inFlight\.size, townTalk\);/);
  const pool = readFileSync(new URL('../../src/scenes/exteriorFoes.js', import.meta.url), 'utf8');
  const kit = pool.indexOf('if (kit && !puppet) kit(entity);'), dress = pool.indexOf('wieldForgedWeapon(setupFoeLook(');
  assert.ok(kit > 0 && dress > kit, 'the kit, then the dress');
  const preset = readFileSync(new URL('../../src/scenes/testPresetHost.js', import.meta.url), 'utf8');
  assert.match(preset, /wantTestRoomDoors\(testEntry\);/);
});
