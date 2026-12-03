// A room's body rolled with no player loaded is the game server's, which rolls every served dungeon body. Unleveled
// Loot divides that corpse's gold by the room's level, as a page divides it, and touches nothing else there: the metal
// drop and the materials stay Daggerfall Unity's. A page with a player keeps the whole mod.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rollContainerBase, lootPlace } from '../../src/scenes/roomBaseRoll.js';
import { raiseEnemyDeath } from '../../src/scenes/corpseMarker.js';
import {
  installUnleveledLoot,
  uninstallUnleveledLoot,
  setUnleveledLootWorld,
  _worldReader,
  _resetUnleveledLoot,
  UNLEVELED_MATERIAL_NAMES,
} from '../../src/systems/unleveledLoot.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { goldStack, isGoldPieces } from '../../src/systems/inventory.js';

const DAEDRA_LORD = 31;
const ROOM_LEVEL = 36;
const ROOM_LUCK = 50;
const BODIES = 40;
const DESECRATED_TEMPLE = 4;
const career = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, attackModifierFlags: 0 });
const always = (value) => () => value;
const enabled = (key) => (key === 'Enabled' ? true : key === 'Orcish' ? 8 : key === 'Daedric' ? 9 : UNLEVELED_MATERIAL_NAMES.indexOf(key));
const place = lootPlace({ location: { regionIndex: 17, mapTableData: { dungeonType: DESECRATED_TEMPLE } } });
const roomTerms = { g: 1, lv: ROOM_LEVEL, n: 1, tm: 1 };
const savedWorld = _worldReader();

/** A page's player at the room's level and Luck. */
const pagePlayer = () =>
  setUnleveledLootWorld({
    playerEntity: () => ({ level: ROOM_LEVEL, stats: { luck: ROOM_LUCK }, gender: 'male', raceId: 1 }),
    insideOpenShop: () => false,
    buildingQuality: () => 0,
    insideDungeon: () => true,
    regionIndex: () => 17,
    locationDungeonType: () => DESECRATED_TEMPLE,
  });

/** A Daedra Lord's corpse carrying `gold` pieces and nothing else. */
function lordWithGold(gold) {
  const lord = makeEnemyEntity(DAEDRA_LORD, ENEMY_BASICS[DAEDRA_LORD], career(), ROOM_LEVEL, always(0.5));
  lord.items = [goldStack(gold)];
  return lord;
}

const goldOf = (items) => items.filter(isGoldPieces).reduce((sum, item) => sum + (item.stackCount ?? 0), 0);
const metalOf = (items) => items.filter((item) => item.group === 'Weapons' || item.group === 'Armor');
/** A list with each gold stack's count taken out: what is left must not move. */
const withoutGold = (items) => JSON.stringify(items.map((item) => (isGoldPieces(item) ? { ...item, stackCount: null } : item)));

/** Runs `run` with the mod installed (its switches from `read`, or the Mods pane's), and takes it out after. */
function withMod(read, run) {
  uninstallUnleveledLoot();
  installUnleveledLoot(read ? { read } : {});
  try {
    return run();
  } finally {
    uninstallUnleveledLoot();
    setUnleveledLootWorld(savedWorld);
    _resetUnleveledLoot();
  }
}

test('a room\'s death with no player divides the corpse\'s gold alone; a page with a player keeps the whole mod (mutants: the room\'s gold left whole; the metal drop rolled too; any raise with no player divided)', () => {
  withMod(enabled, () => {
    setUnleveledLootWorld(null);
    // 0.999 grants the Lord's metal drop on a page: Range(0, 101) is 100, over 70.
    const server = lordWithGold(3600);
    raiseEnemyDeath(server, { rolls: always(0.999), luck: ROOM_LUCK, level: ROOM_LEVEL, room: true });
    assert.equal(goldOf(server.items), 500, '3600 / 36 = 100, x Range(1, 6) at 0.999 = 5');
    assert.equal(metalOf(server.items).length, 0, 'no metal drop with no player');

    const notRoom = lordWithGold(3600);
    raiseEnemyDeath(notRoom, { rolls: always(0.999), luck: ROOM_LUCK, level: ROOM_LEVEL });
    assert.equal(goldOf(notRoom.items), 3600, 'no player and no room: Daggerfall Unity\'s gold');

    pagePlayer();
    const page = lordWithGold(3600);
    raiseEnemyDeath(page, { rolls: always(0.999), luck: ROOM_LUCK, level: ROOM_LEVEL, room: true });
    assert.equal(goldOf(page.items), 500, 'a page divides the same gold');
    assert.equal(metalOf(page.items).length, 1, 'and a page still rolls the Lord\'s metal drop');
  });
});

test('the game server\'s room roll: a body\'s gold is divided by the room\'s level, and every other piece, and every pile, is the roll without the mod', () => {
  const lordBody = (name) => {
    const entity = makeEnemyEntity(DAEDRA_LORD, ENEMY_BASICS[DAEDRA_LORD], career(), ROOM_LEVEL, always(0.5));
    return rollContainerBase(place, { foe: { entity, mobileType: DAEDRA_LORD, src: {}, eliteFoe: false } }, name, roomTerms);
  };
  const pile = (name) => rollContainerBase(place, { pile: { stopKey: null } }, name, roomTerms);
  const rollAll = () => {
    setUnleveledLootWorld(null);
    const bodies = [];
    const piles = [];
    for (let index = 0; index < BODIES; index++) bodies.push(lordBody(`room|corpse:${index}`));
    for (let index = 0; index < BODIES; index++) piles.push(pile(`room|loot:${index}`));
    return { bodies, piles };
  };
  uninstallUnleveledLoot();
  const without = rollAll();
  const withIt = withMod(null, rollAll);
  let goldBodies = 0;
  for (let index = 0; index < BODIES; index++) {
    const before = goldOf(without.bodies[index].items);
    const after = goldOf(withIt.bodies[index].items);
    assert.equal(withoutGold(withIt.bodies[index].items), withoutGold(without.bodies[index].items), `body ${index}: only the gold moves`);
    if (!before) continue;
    goldBodies++;
    const divided = Math.max(1, Math.trunc(before / ROOM_LEVEL));
    assert.ok(after % divided === 0 && after / divided >= 1 && after / divided <= 5, `body ${index}: ${before} became ${after}, ${divided} x Range(1, 6)`);
  }
  assert.ok(goldBodies > BODIES / 2, `most bodies carry gold: ${goldBodies}`);
  for (let index = 0; index < BODIES; index++) assert.equal(withIt.piles[index].h, without.piles[index].h, `pile ${index}: the materials are untouched`);
  const metal = without.piles.flatMap((base) => metalOf(base.items));
  assert.ok(metal.length > 5, `the piles roll weapons and armour, so the material roll is reached: ${metal.length}`);
});
