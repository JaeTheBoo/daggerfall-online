// @ts-check
// The Dwemer dungeons (src/world/dungeonPacks/): every cell on the ledger, the zones of Tamriel they are drawn in and
// how often, what each size holds of them, who lives there, and the rare regular dungeon with one cell. With
// ARENA2_PATH, tools/dwemerCensus.mjs lays them from the game's own blocks and walks each plan.
import test from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DWEMER_CELLS, LENT_DWEMER_BLOCKS } from '../../src/world/dungeonPacks/dwemerCells.js';
import { BLOCKS_WITH_PEOPLE, DWEMER_FOES } from '../../src/world/dungeonPacks/dwemerFoes.js';
import { DWEMER_ZONE_RATE, DWEMER_ZONE_RATES } from '../../src/world/dungeonPacks/dwemerZones.js';
import { packDayOf } from '../../src/world/dungeonPacks/packDraw.js';
import { readDungeonPack } from '../../src/world/dungeonPacks/packFormat.js';
import { DUNGEON_PACKS } from '../../src/world/dungeonPacks/packList.js';
import { mixPackCells, PACK_PART_OF_SIZE } from '../../src/world/dungeonPacks/packMix.js';
import { BIOMES, BIOME_BY_KEY } from '../../src/world/tamriel/tamrielBiomes.js';
import { DAY_ROLL_SIZES } from '../../src/world/dungeon/dungeonDayRoll.js';
import { isBorderBlock } from '../../src/world/dungeon/dungeonFires.js';
import { DUNGEON_TYPES, LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { collectDungeonEnemies, packFoesAllow } from '../../src/characters/dungeonEnemies.js';
import { _resetEncounterTableSelectors } from '../../src/characters/encounterTableDoor.js';
import { clearCustomEnemies } from '../../src/characters/enemy/customEnemies.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { _resetMintRowEditors } from '../../src/characters/enemy/enemyEntity.js';
import { farTermsOf, standLayoutFoes } from '../../src/characters/farFoes.js';
import { DEX_VENDOR, _resetEnemyExpansion, installEnemyExpansion } from '../../src/systems/enemyExpansion/dexInstall.js';
import { latchModLoaded } from '../../src/systems/modSettings.js';
import { _resetExtraQuestRows } from '../../src/systems/quest/tables.js';
import { foeFamilyOf } from '../../src/systems/song/musicPlace.js';
import { censusDwemer } from '../../tools/dwemerCensus.mjs';
import { plannedLair, seedList } from './dungeonPackFixture.mjs';

const ARENA2 = process.env.ARENA2_PATH ?? '';
const skip = ['BLOCKS.BSA', 'ARCH3D.BSA', 'MAPS.BSA'].every((file) => existsSync(join(ARENA2, file))) ? false : 'ARENA2_PATH not set (sh tools/fetch-data.sh)';
const entry = /** @type {import('../../src/world/dungeonPacks/packList.js').PackEntry} */ (DUNGEON_PACKS.find(({ slug }) => slug === 'dwemer-ruin'));
const pack = readDungeonPack(JSON.parse(readFileSync(new URL('../../vendor/dwemer-ruin/DungeonPack/pack.json', import.meta.url), 'utf8')));
/** The pack as the draw asks for it: no block of it is read there. */
const packs = [/** @type {any} */ ({ entry, pack })];
const seeds = seedList(40_000);
const roll = (/** @type {number} */ layoutSeed, more = {}) => ({ day: entry.fromDay, roll: { layoutSeed, size: 'full', ...more } });
/** What the day makes of a dungeon in a zone. @param {number} seed @param {string} zone @param {number} [kind] @param {any} [more] */
const dayIn = (seed, zone, kind = LOCATION_TYPES.DungeonRuin, more = {}) => packDayOf(roll(seed, more), kind, { province: BIOME_BY_KEY.get(zone)?.province ?? null, zone }, packs);
const shareOf = (/** @type {(seed: number) => any} */ isOne) => seeds.filter(isOne).length / seeds.length;

test.afterEach(() => {
  _resetEnemyExpansion();
  _resetEncounterTableSelectors();
  clearCustomEnemies();
  _resetMintRowEditors();
  _resetExtraQuestRows();
  latchModLoaded(DEX_VENDOR, undefined);
});

test('every Dwemer cell and entrance is on the ledger with its name and its part, and nothing else is', () => {
  const roleOf = (/** @type {import('../../src/world/dungeonPacks/packFormat.js').PackCell} */ cell) => {
    if (!cell.random) return 'quest';
    if (isBorderBlock(cell.block)) return 'border';
    return cell.start ? 'start' : 'interior';
  };
  const shipped = [...pack.cells.map((cell) => [cell.block, cell.name, roleOf(cell)]), ...pack.entrances.map(({ block, name }) => [block, name, 'entrance'])];
  assert.deepEqual(DWEMER_CELLS.map(({ block, name, role }) => [block, name, role]), shipped);
  assert.ok(pack.entrances.length === 3 && pack.entrances.every((entrance) => entrance.random), 'each of the three entrances is drawn');
  assert.deepEqual(LENT_DWEMER_BLOCKS, pack.cells.filter((cell) => cell.random).map((cell) => cell.block), 'a regular dungeon may hold any but a quest\'s');
});

test('the ruins stand in the zones of the lore, one dungeon in twenty in each, and nowhere else', () => {
  const zones = Object.keys(DWEMER_ZONE_RATES);
  for (const zone of zones) assert.ok(BIOME_BY_KEY.has(zone), `${zone} is a zone of the land`);
  assert.deepEqual([...new Set(zones.map((zone) => BIOME_BY_KEY.get(zone).province))].sort(), ['Hammerfell', 'HighRock', 'Morrowind', 'Skyrim']);
  assert.equal(entry.zones, DWEMER_ZONE_RATES);
  assert.equal(DWEMER_ZONE_RATE, 0.05);
  for (const { key } of BIOMES) {
    const share = shareOf((seed) => dayIn(seed, key)?.isOneCell === false);
    if (zones.includes(key)) assert.ok(Math.abs(share - DWEMER_ZONE_RATE) < 0.005, `${key}: ${share}`);
    else assert.equal(shareOf((seed) => dayIn(seed, key)), 0, `${key} has neither a ruin nor a cell of one`);
  }
});

test('one regular dungeon in fifty in those zones holds a cell, an Elite dungeon is drawn as any other, and no graveyard or dungeon of the Bay is touched', () => {
  const zone = 'skyrimReach';
  const share = shareOf((seed) => dayIn(seed, zone)?.isOneCell);
  assert.ok(Math.abs(share - (1 - DWEMER_ZONE_RATE) / 50) < 0.003, `${share}`);
  assert.equal(shareOf((seed) => dayIn(seed, zone, LOCATION_TYPES.Graveyard)), 0);
  for (const seed of seeds.slice(0, 2000)) assert.deepEqual(dayIn(seed, zone, LOCATION_TYPES.DungeonRuin, { elite: true }), dayIn(seed, zone));
  assert.equal(shareOf((seed) => packDayOf(roll(seed), LOCATION_TYPES.DungeonRuin, { province: null, zone: null }, packs)), 0);
});

test('each size holds at least its fewest Dwemer cells, every cell of the ledger is laid, and no block with people is kept', () => {
  const dwemer = new Map(DWEMER_CELLS.map(({ block, role }) => [block, role]));
  const waiting = new Set(LENT_DWEMER_BLOCKS);
  assert.deepEqual(DAY_ROLL_SIZES.map((size) => [PACK_PART_OF_SIZE[size].inner, PACK_PART_OF_SIZE[size].border]), [[1, 2], [2, 2], [2, 3], [4, 4]]);
  for (const size of DAY_ROLL_SIZES)
    for (const layoutSeed of seeds.slice(0, 1500)) {
      const laid = mixPackCells(plannedLair({ size, layoutSeed }).dungeon.blocks, pack.cells, { size, layoutSeed }, BLOCKS_WITH_PEOPLE) ?? [];
      const roles = laid.map(({ blockName }) => dwemer.get(blockName)).filter(Boolean);
      const borders = roles.filter((role) => role === 'border').length;
      assert.ok(roles.length - borders >= PACK_PART_OF_SIZE[size].inner && borders >= PACK_PART_OF_SIZE[size].border, `${size} seed ${layoutSeed}`);
      for (const { blockName } of laid) waiting.delete(blockName);
    }
  assert.deepEqual([...waiting], [], 'too heavy to be laid');
  assert.equal(entry.neverKept, BLOCKS_WITH_PEOPLE);
});

test('automatons, golems, the dead and vermin live in a Dwemer dungeon at every level, and never a person', () => {
  installEnemyExpansion({ on: true, meaner: true, log: () => {} });
  const ENCOUNTER_TABLE_PLACES = 20;
  const isPerson = (/** @type {number} */ id) => ['humans', 'orcs'].includes(foeFamilyOf(id) ?? '');
  assert.equal(DWEMER_FOES.length, ENCOUNTER_TABLE_PLACES);
  for (const id of DWEMER_FOES) assert.ok(ENEMY_BASICS[id]?.maleTexture && !isPerson(id), `${id} stands, and is no person`);
  /** A room of rolled foes near enough to be one group, each on a slot of its own. */
  const markers = Array.from({ length: 64 }, (_, slot) => ({ archive: 199, record: 15, flags: slot + 1, x: slot % 8, y: 0, z: slot >> 3, rawY: 0, factionOrMobileId: 0 }));
  const DRY = 10_000;
  const FLOODED = -100;
  const FARTHEST = 3;
  const dungeonType = DUNGEON_TYPES.HumanStronghold;
  for (let level = 1; level <= 60; level++) {
    const roll = { locationId: 1000 + level, dungeonType, table: [...DWEMER_FOES], playerLevel: level, alternate: false };
    const room = (/** @type {number} */ waterLevel) => collectDungeonEnemies([{ markers, waterLevel, originX: 0, originZ: 0 }], roll);
    const dry = room(DRY);
    assert.equal(dry.length, markers.length);
    for (const stood of [dry, room(FLOODED)]) {
      if (stood === dry) assert.ok(stood.every(({ mobileType }) => DWEMER_FOES.includes(mobileType)), 'drawn from the list');
      const laid = standLayoutFoes(stood, { level, allows: packFoesAllow({ pack: { foes: DWEMER_FOES } }), terms: farTermsOf(FARTHEST, level), dungeonType, seed: roll.locationId });
      assert.deepEqual(laid.filter(({ mobileType }) => isPerson(mobileType)).map(({ mobileType }) => mobileType), [], `level ${level}`);
    }
  }
});

test('laid from the game\'s blocks, every Dwemer dungeon and every one-cell dungeon can be walked from end to end', { skip, timeout: 300_000 }, () => {
  const { sizes, stands, lent, problems } = censusDwemer(ARENA2, { rolls: 400 });
  assert.deepEqual(problems, []);
  for (const size of DAY_ROLL_SIZES) {
    const { inner, border } = PACK_PART_OF_SIZE[size];
    assert.ok(sizes[size].fewestInner >= inner && sizes[size].fewestBorder >= border, size);
    assert.ok(sizes[size].dwemerShare > 0.35 && sizes[size].dwemerShare < 0.75, `${size}: ${sizes[size].dwemerShare} of its cells`);
  }
  for (const block of LENT_DWEMER_BLOCKS) assert.ok((stands.get(block) ?? 0) > 0.01 && (lent.get(block) ?? 0) > 0.01, block);
});
