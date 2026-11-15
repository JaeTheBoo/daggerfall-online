// The Forge by default: the world lays every dungeon in Forge blocks but a palace, a made level and the arena's own;
// `forge: false` keeps Daggerfall's. A save from another layout stands at the start; the plan's kit tells them apart.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DUNGEON_TYPES, LOCATION_TYPES } from '../../../src/formats/mapsFile.js';
import { forgeTakes, forgeLocation, isForgeName, FORGE_VERSION } from '../../../src/world/forge/forgeDungeon.js';
import {
  dungeonLocationFor,
  smallerDungeonsStamp,
  needsStartWarp,
  sizeWarp,
  relaidOnline,
  FORGE_STAMP,
  SMALLER_DUNGEONS_STATE,
  onlineDungeonSize,
} from '../../../src/world/smallerDungeons.js';
import { dungeonSizeOnline } from '../../../src/world/dungeon/dungeonLabel.js';
import { PRIVATEERS_HOLD_MAP_ID } from '../../../src/world/dungeon/dungeonTextures.js';
import { GATE_ARENA_LOCATION_ID } from '../../../src/world/gate/gateArena.js';
import { SD_REALM_LOCATION_ID } from '../../../src/world/superDungeon/sdRealm.js';
import { EG_HALL_LOCATION_ID } from '../../../src/world/eliteGates/egHall.js';
import { KT_SHIP_LOCATION_ID } from '../../../src/world/ketch/ketchShip.js';
import { ARENA_FLOOR_LOCATION_ID } from '../../../src/world/arena/arenaFloor.js';
import { UNDERCROFT_LOCATION_ID } from '../../../src/world/arena/arenaCity.js';
import { dungeonPlanOf, planHash } from '../../../src/world/dungeon/plan/dungeonPlan.js';
import { synthesizeDungeonLocation, WORLD_SALT } from '../../../src/world/spawnedDungeons.js';

const CLASSIC = { setting: false, medium: false, world: false };
/** A dungeon of `n` interior squares in a row (the first the way in) and a border cap at each end. */
function dungeon({ mapId = 5150, locationId = 31, n = 3, type = DUNGEON_TYPES.Crypt, locationType = LOCATION_TYPES.DungeonLabyrinth, ...o } = {}) {
  const blocks = Array.from({ length: n }, (_, i) => ({ x: i, z: 0, blockName: `N000000${i + 1}.RDB`, isStartingBlock: i === 0 }));
  blocks.push({ x: -1, z: 0, blockName: 'B0000001.RDB', isStartingBlock: false }, { x: n, z: 0, blockName: 'B0000002.RDB', isStartingBlock: false });
  return {
    name: 'Test Hold',
    hasDungeon: true,
    climate: { worldClimate: 231 },
    mapTableData: { mapId, dungeonType: type, locationType },
    dungeon: { recordElement: { header: { locationId } }, blocks },
    ...o,
  };
}
const made = (locationId, o) => dungeon({ locationId, ...o });

test('the Forge takes every dungeon Daggerfall\'s blocks laid, the main story\'s, the palaces, the capitals\' castles, the undercroft and one past the Bay - but a made level and the arena\'s floor', () => {
  assert.equal(forgeTakes(dungeon()), true);
  assert.equal(forgeTakes(dungeon({ mapId: PRIVATEERS_HOLD_MAP_ID })), true, 'the main story\'s');
  const far = synthesizeDungeonLocation(dungeon(), { salt: WORLD_SALT, px: 2600, py: 1400 });
  assert.ok(far && far.mapTableData.mapId !== 5150, 'a spawn past the Bay, its own id');
  assert.equal(forgeTakes(far), true, 'past the Bay');
  for (const t of [LOCATION_TYPES.TownCity, LOCATION_TYPES.TownHamlet, LOCATION_TYPES.TownVillage])
    assert.equal(forgeTakes(dungeon({ locationType: t })), true, `a town's palace (${t})`);
  assert.equal(forgeTakes(dungeon({ locationType: LOCATION_TYPES.TownCity, capital: { key: 'x', k: 0, s: 0 } })), true, 'a capital\'s castle');
  assert.equal(forgeTakes(made(GATE_ARENA_LOCATION_ID, { gate: 1 })), false, 'the Burning Court');
  assert.equal(forgeTakes(made(SD_REALM_LOCATION_ID, { sdRealm: 1 })), false, 'the Shattered Hour');
  assert.equal(forgeTakes(made(EG_HALL_LOCATION_ID, { egBreach: 'b', egCircle: 1 })), false, 'the Spire');
  assert.equal(forgeTakes(made(KT_SHIP_LOCATION_ID, { ketch: { key: 'k' } })), false, 'the ketch');
  assert.equal(forgeTakes(made(ARENA_FLOOR_LOCATION_ID, { arenaFloor: 'f' })), false, 'the arena\'s floor');
  assert.equal(forgeTakes(made(UNDERCROFT_LOCATION_ID, { arenaUndercroft: true })), true, 'the undercroft');
  assert.equal(forgeTakes(made(GATE_ARENA_LOCATION_ID)), true, 'an id alone is no made level');
  assert.equal(forgeTakes({ ...dungeon(), hasDungeon: false }), false, 'no dungeon');
  const caps = dungeon();
  caps.dungeon.blocks = caps.dungeon.blocks.filter((b) => b.blockName.startsWith('B'));
  assert.equal(forgeTakes(caps), false, 'border caps alone');
  assert.equal(forgeTakes(null), false);
});

test('the build: forged by default, at its size, whole or not; `forge: false` Daggerfall\'s own; a palace forged too', () => {
  const loc = dungeon();
  const built = dungeonLocationFor(loc, CLASSIC);
  assert.deepEqual([built.forge, built.kit], [FORGE_VERSION, FORGE_VERSION]);
  assert.equal(built.dungeon.blocks.length, 3, 'the interior squares, the caps gone');
  assert.ok(built.dungeon.blocks.every((b) => isForgeName(b.blockName)));
  assert.deepEqual(built.dungeon.blocks.map((b) => [b.x, b.z, b.isStartingBlock]), [[0, 0, true], [1, 0, false], [2, 0, false]]);
  assert.deepEqual(dungeonLocationFor(loc, { ...CLASSIC, whole: true }).dungeon.blocks, built.dungeon.blocks, 'whole: the same layout');
  assert.deepEqual(built.dungeon.blocks, forgeLocation(loc).dungeon.blocks);
  assert.equal(dungeonLocationFor(loc, { ...CLASSIC, forge: false }), loc, 'Daggerfall\'s own, untouched');
  assert.equal(loc.forge, undefined, 'the cached location untouched');
  const palace = dungeon({ locationType: LOCATION_TYPES.TownCity });
  assert.ok(dungeonLocationFor(palace, CLASSIC).dungeon.blocks.every((b) => isForgeName(b.blockName)));
  // at a smaller size: the Forge lays the squares the size kept
  const big = dungeon({ mapId: 6100, n: 12 });
  const small = dungeonLocationFor(big, { setting: true, medium: false, world: false });
  const smallClassic = dungeonLocationFor(big, { setting: true, medium: false, world: false, forge: false });
  const interior = smallClassic.dungeon.blocks.filter((b) => !/^B/.test(b.blockName));
  assert.ok(interior.length < 12, 'the size trimmed it');
  assert.deepEqual(small.dungeon.blocks.map((b) => [b.x, b.z]), interior.map((b) => [b.x, b.z]));
  assert.ok(small.dungeon.blocks.every((b) => isForgeName(b.blockName)));
});

test('a forged build\'s save stamp is its own: a save from Daggerfall\'s layout, or none, stands at the start - the main story\'s too', () => {
  const loc = dungeon(), forged = dungeonLocationFor(loc, CLASSIC), classic = dungeonLocationFor(loc, { ...CLASSIC, forge: false });
  const off = SMALLER_DUNGEONS_STATE.Disabled;
  assert.equal(smallerDungeonsStamp(classic), off);
  assert.equal(smallerDungeonsStamp(forged), FORGE_STAMP * FORGE_VERSION + off);
  assert.equal(smallerDungeonsStamp({ ...forged, forge: 0 }), off, 'no Forge');
  assert.equal(needsStartWarp(off, forged), true, 'saved in Daggerfall\'s layout');
  assert.equal(needsStartWarp(smallerDungeonsStamp(forged), forged), false, 'saved in this one');
  assert.equal(needsStartWarp(undefined, forged), true, 'saved before any stamp');
  assert.equal(needsStartWarp(undefined, classic), false);
  assert.equal(needsStartWarp(off, classic), false);
  const story = dungeon({ mapId: PRIVATEERS_HOLD_MAP_ID });
  const storyForged = dungeonLocationFor(story, CLASSIC);
  assert.equal(needsStartWarp(off, storyForged), true, 'the main story\'s, saved in Daggerfall\'s blocks');
  assert.equal(needsStartWarp(smallerDungeonsStamp(storyForged), storyForged), false);
  assert.equal(needsStartWarp(12345, dungeonLocationFor(story, { ...CLASSIC, forge: false })), false, 'Daggerfall\'s main story: never');
  // the warp's words: the size's only where the Forge is the same - else the layout's
  const smallForged = dungeonLocationFor(dungeon({ mapId: 6100, n: 12 }), { setting: true, medium: false, world: false });
  const smallStamp = smallerDungeonsStamp(smallForged);
  assert.equal(smallStamp, FORGE_STAMP * FORGE_VERSION + SMALLER_DUNGEONS_STATE.Enabled);
  assert.equal(sizeWarp(smallerDungeonsStamp(forged), smallForged), true, 'one Forge, another size');
  assert.equal(sizeWarp(SMALLER_DUNGEONS_STATE.Enabled, forged), false, 'Daggerfall\'s layout: a new layout\'s words');
  assert.equal(sizeWarp(undefined, forged), false);
  assert.equal(sizeWarp(smallStamp, smallForged), false, 'no warp');
  assert.equal(sizeWarp(SMALLER_DUNGEONS_STATE.Enabled, classic), true, 'Daggerfall\'s layouts, two sizes');
});

test('the plan names the Forge: its kit and stamp, so a room or a save of Daggerfall\'s layout is another plan; online the forged whole is its room', () => {
  const loc = dungeon();
  const forged = dungeonPlanOf(dungeonLocationFor(loc, CLASSIC)), classic = dungeonPlanOf(dungeonLocationFor(loc, { ...CLASSIC, forge: false }));
  assert.equal(forged.kit, FORGE_VERSION);
  assert.equal(classic.kit, 0);
  assert.notEqual(planHash(forged), planHash(classic));
  assert.equal(planHash(dungeonPlanOf(dungeonLocationFor(loc, CLASSIC))), planHash(forged), 'the same every build');
  const whole = dungeon({ mapId: 7, n: 2 });
  assert.equal(relaidOnline(whole), false, 'a small dungeon, laid whole online: the room and the instance one layout');
});

test('the size word online counts Daggerfall\'s blocks at that size, its caps with them - the Forge lays those squares', () => {
  let mapId = 9000;
  while (onlineDungeonSize({ hasDungeon: true, mapTableData: { mapId } }) !== 'full') mapId++;
  const loc = dungeon({ mapId, n: 7 });
  assert.equal(dungeonLocationFor(loc, { online: true }).dungeon.blocks.length, 7, 'laid whole online, forged: no caps');
  assert.equal(dungeonSizeOnline(loc), 'large', 'seven squares and two caps');
});
