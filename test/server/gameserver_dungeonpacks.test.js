// The dungeon packs this build ships (src/world/dungeonPacks/packList.js) on the page and on the game server: both read
// the same folder to the same cells and models, every file it names is there and whole, and a dungeon a pack takes for
// its day is the page's, under a room key of its own, which the server builds with its walls and its foes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { DUNGEON_PACKS } from '../../src/world/dungeonPacks/packList.js';
import { openedPacks, _resetPacks } from '../../src/world/dungeonPacks/openPacks.js';
import { isPackModelId, packModelId, packRoomNumber } from '../../src/world/dungeonPacks/packNumbers.js';
import { openPagePack, packModelsReady } from '../../src/scenes/dungeonPacksPage.js';
import { openServerPack, openServerPacks } from '../../game-server/src/dungeonPacks.js';
import { getDFBlockReplacementData } from '../../src/formats/worldData/worldDataReplacement.js';
import { customModelFor, _resetCustomModels } from '../../src/world/customModels.js';
import { decodedTextureTopDown, hasTextureReplacement, isVendorArchive, preloadTextureArchive, setTextureDeriveContext } from '../../src/systems/textureReplacement.js';
import { packPictureArchive } from '../../src/world/dungeonPacks/packNumbers.js';
import { layPackDungeon, packDayOf, packPlaceAt } from '../../src/world/dungeonPacks/packDraw.js';
import { lairCellOf, lairPlaceId, lairSite } from '../../src/world/tamrielDungeons.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { rollLairDay, rolledDayOf, DAY_ROLL_SIZES, DEFAULT_DAY_ODDS } from '../../src/world/dungeon/dungeonDayRoll.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { collectDungeonEnemies, dungeonFoeTable, dungeonPlace, WATER_SPECIES } from '../../src/characters/dungeonEnemies.js';
import { roomKeyFor } from '../../src/net/online.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { gsRunsLayout } from '../../server/src/gsDungeons.js';
import { createLevelSource, loadGameFiles } from '../../game-server/src/levels.js';
import { madeDungeonOf } from '../../game-server/src/madeDungeons.js';
import { lairAt } from '../../game-server/src/pastTheBayLairs.js';
import { tamrielReady } from '../../game-server/src/serverTamriel.js';
import { SERVICES, patternTest } from '../../infra/realm/runningCode.mjs';
import { FIRST_VISIT_COMPUTATIONS, computationReach } from '../../tools/computationPin.mjs';
import { pageLairHost } from './pageLairs.mjs';
import { plannedLair, seedList } from '../world/dungeonPackFixture.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const folderOf = (/** @type {{ slug: string }} */ { slug }) => new URL(`../../vendor/${slug}/DungeonPack/`, import.meta.url);

/** Every cell's objects and every model of an open pack, as the layout asks for them. @param {any} open */
function readAsLaid({ entry, pack }) {
  const cells = pack.cells.map((/** @type {any} */ cell) => getDFBlockReplacementData(-1, cell.block));
  const models = pack.models.map((/** @type {any} */ _, /** @type {number} */ i) => customModelFor(packModelId(entry.number, i)));
  return { cells, models };
}

test('dungeon packs: the page and the game server read a shipped pack to the same cells and the same models', async (t) => {
  t.mock.method(globalThis, 'fetch', async (/** @type {string} */ url) => new Response(readFileSync(new URL(url))));
  for (const entry of DUNGEON_PACKS) {
    const theirs = readAsLaid(openServerPack(entry, folderOf(entry)));
    _resetPacks();
    _resetCustomModels();
    const open = await openPagePack(entry, (file) => new URL(file, folderOf(entry)).href);
    await packModelsReady({ pack: { number: entry.number }, dungeon: { blocks: open.pack.cells.map(({ block }) => ({ blockName: block })) } });
    const ours = readAsLaid(open);
    assert.deepEqual(ours.cells, theirs.cells);
    const laid = new Set(ours.cells.flatMap((cell) => cell.rdbBlock.modelReferenceList.map((/** @type {any} */ m) => m.modelIdNum)).filter(isPackModelId));
    for (const [i, model] of ours.models.entries()) {
      if (!laid.has(packModelId(entry.number, i))) continue;   // an entrance's alone: the page fetches it when the ground is built
      assert.deepEqual(model, theirs.models[i], open.pack.models[i].name);
    }
  }
});

test('dungeon packs: every file a shipped pack names is there, its pictures of the size it says, and its cells whole', () => {
  _resetPacks();
  _resetCustomModels();
  for (const entry of DUNGEON_PACKS) {
    const { pack } = openServerPack(entry, folderOf(entry));
    const bytes = (/** @type {string} */ file) => readFileSync(new URL(file, folderOf(entry)));
    for (const [i, { file, from, width, height }] of pack.pictures.entries()) {
      const archive = packPictureArchive(entry.number, i);
      assert.ok(isVendorArchive(archive) && hasTextureReplacement(archive, 0), `${file ?? from} is on the texture door`);
      if (!file) continue;
      const png = bytes(file);
      assert.deepEqual([png.readUInt32BE(16), png.readUInt32BE(20)], [width, height], file);
    }
    for (const { music, sky } of pack.dungeons) for (const file of [music, sky]) if (file) bytes(file);
    for (const cell of pack.cells) {
      const block = getDFBlockReplacementData(-1, cell.block);
      const own = block.rdbBlock.modelReferenceList.filter((/** @type {any} */ m) => m.modelIdNum >= 1_000_000);
      assert.ok(own.every((/** @type {any} */ m) => isPackModelId(m.modelIdNum)), `${cell.name} places a model the pack does not hold`);
      const starts = block.rdbBlock.objectRootList.flatMap((/** @type {any} */ g) => g.rdbObjects ?? []).filter((/** @type {any} */ o) => o.resources?.flatResource?.textureArchive === 199 && o.resources.flatResource.textureRecord === 10);
      if (cell.start) assert.ok(starts.length, `${cell.name} has no place to arrive at`);
    }
    assert.ok(pack.cells.some((cell) => cell.random && cell.start), `${entry.slug} can lay a random dungeon`);
  }
});

test('dungeon packs: every random cell of a shipped pack is laid on some day', () => {
  _resetPacks();
  for (const entry of DUNGEON_PACKS) {
    const open = openServerPack(entry, folderOf(entry));
    const waiting = new Map(open.pack.cells.filter((cell) => cell.random).map((cell) => [cell.block, cell.name]));
    const choice = { whole: null, entrance: null, name: null };
    for (const [i, layoutSeed] of seedList(8000).entries()) {
      const roll = { size: DAY_ROLL_SIZES[i % DAY_ROLL_SIZES.length], layoutSeed };
      for (const { blockName } of layPackDungeon(plannedLair(roll), open, roll, choice).dungeon.blocks) waiting.delete(blockName);
    }
    assert.deepEqual([...waiting.values()], [], `${entry.slug}: cells too heavy to be laid`);
  }
});

test('dungeon packs: a texture of Daggerfall\'s on a pack\'s model is read from the player\'s data, and no file of it is asked for', async (t) => {
  const asked = t.mock.method(globalThis, 'fetch', async (/** @type {string} */ url) => new Response(readFileSync(new URL(url))));
  const read = t.mock.fn(async () => ({ width: 2, height: 1, data: new Uint8Array([10, 20, 30, 255, 40, 50, 60, 255]) }));
  setTextureDeriveContext({ classicRgba: read });
  t.after(() => setTextureDeriveContext(null));
  for (const entry of DUNGEON_PACKS) {
    const { pack } = await openPagePack(entry, (file) => new URL(file, folderOf(entry)).href);
    const before = asked.mock.callCount();
    for (const [i, { from }] of pack.pictures.entries()) {
      if (!from) continue;
      const archive = packPictureArchive(entry.number, i);
      await preloadTextureArchive(archive);
      assert.deepEqual(read.mock.calls.at(-1)?.arguments, [...from, 0]);
      assert.deepEqual([...decodedTextureTopDown(archive, 0).rgba], [10, 20, 30, 255, 40, 50, 60, 255]);
    }
    assert.equal(asked.mock.callCount(), before);
  }
  assert.ok(read.mock.callCount() >= 2, 'the Dwemer ruins wear two');
});

test('dungeon packs: a deploy that changes a pack restarts the game server, and a page works out its kept ground again', () => {
  for (const { slug } of DUNGEON_PACKS) {
    const blocks = `vendor/${slug}/DungeonPack/blocks.json.gz`;
    assert.ok(SERVICES.gs.data.some((pattern) => patternTest(pattern)(blocks)), `${blocks} is the game server's`);
    for (const kept of ['groundTiles', 'locationRects']) assert.ok(computationReach(FIRST_VISIT_COMPUTATIONS[kept]).data.includes(blocks), `${kept} is kept on ${blocks}`);
  }
});

/** How many of each the lairs are looked for: a pack's own, and a regular one that holds one cell. */
const LAIRS_OF_EACH = 3;

test('dungeon packs: a lair a pack takes for its day, or lends a cell, is the page\'s, and the server builds its room with its foes', { skip, timeout: 300_000 }, async () => {
  const files = loadGameFiles(ARENA2);
  assert.equal(await tamrielReady(files), true);
  openServerPacks();
  const { places: page } = pageLairHost(files, ARENA2);
  const random = seededRng(5);
  const day = Math.max(...DUNGEON_PACKS.map((entry) => entry.fromDay));
  const checked = { whole: 0, oneCell: 0 };
  const isDone = () => Object.values(checked).every((count) => count === LAIRS_OF_EACH);
  const [firstLook, step] = [[-900, -600], 8];
  for (let py = firstLook[1]; py < 1400 && !isDone(); py += step) for (let px = firstLook[0]; px < 3300 && !isDone(); px += step) {
    if (inBay(px, py)) continue;
    const c = lairCellOf(px, py), id = lairPlaceId(c), roll = rollLairDay(DEFAULT_DAY_ODDS, random);
    const site = lairSite(c);
    const packDay = packDayOf({ day, roll }, roll.kind, packPlaceAt(site.px, site.py), openedPacks());
    const kind = packDay?.isOneCell ? 'oneCell' : 'whole';
    if (!packDay || checked[kind] === LAIRS_OF_EACH) continue;
    const ours = lairAt(files, c, { day, roll });
    if (!ours) continue;   // no lair stands on that cell
    checked[kind]++;
    const { entry } = packDay.open;
    const label = `${ours.name} (${kind}) at ${site.px},${site.py}`;
    assert.equal(ours.pack?.number, entry.number, label);
    assert.deepEqual(ours, page.lairLocationOn(site.px, site.py, { day, roll }), `the page's lair: ${label}`);
    assert.deepEqual(madeDungeonOf(files, id, { day, roll }), ours, 'by its id');
    const before = lairAt(files, c, { day: day - 1, roll });
    assert.equal(before?.pack, undefined, 'the day before, no pack is drawn');
    const isPackCell = (/** @type {{ blockName: string }} */ { blockName }) => packDay.open.pack.cells.some((cell) => cell.block === blockName);
    const cells = ours.dungeon.blocks.filter(isPackCell).length;
    if (packDay.isOneCell) assert.deepEqual([cells, ours.name, ours.pack.foes], [1, before.name, null], label);
    else assert.ok(cells >= 3 && ours.pack.foes === entry.foes, label);
    const built = dungeonLocationFor(ours, { online: true });
    const key = roomKeyFor({ mode: 'dungeon', mapId: id, size: dungeonRoomSize(built), day: rolledDayOf(ours) });
    assert.ok(key.includes(`.c${packRoomNumber(entry.room)}`) && key.endsWith(`.d${day}`), key);
    assert.ok(gsRunsLayout({ GAME_SERVER_FOES: 'wss://gs.example.test', GS_REACH: 'all' }, key), `${key} is the server's`);
    const dayRolls = { rollOf: async () => roll };
    const level = await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: files, dayRolls })(key);
    assert.equal(level?.roomKey, key, 'built');
    assert.deepEqual(level.dungeon.blocks.map((b) => b.name), ours.dungeon.blocks.map((b) => b.blockName));
    const placed = level.dungeon.blocks.flatMap((b) => b.layout.placements).filter((p) => isPackModelId(p.modelIdNum));
    assert.ok(placed.length > 5 && placed.every((p) => customModelFor(p.modelIdNum).positions.length), 'its walls stand');
    const foes = collectDungeonEnemies(level.dungeon.blocks.map((b) => ({ markers: b.layout.markers, waterLevel: b.layout.waterLevel, originX: b.originX, originZ: b.originZ })),
      { ...dungeonPlace(level.location), dungeonType: level.location.mapTableData.dungeonType, playerLevel: 10, alternate: false });
    assert.ok(foes.length > 5, `${foes.length} foes`);
    if (!packDay.isOneCell) {
      const isOfDaggerfalls = (/** @type {any} */ foe) => !isPackCell(ours.dungeon.blocks[foe.blockIndex]);
      const isListed = (/** @type {any} */ foe) => entry.foes.includes(foe.mobileType) || WATER_SPECIES.has(foe.mobileType);
      assert.deepEqual(foes.filter((foe) => isOfDaggerfalls(foe) && !foe.fixed && !isListed(foe)).map((foe) => foe.mobileType), [], 'Daggerfall\'s cells roll the pack\'s enemies');
      assert.deepEqual(dungeonFoeTable(level.location.mapTableData.dungeonType, dungeonPlace(level.location)), entry.foes, 'and so does a rest in them');
    }
    assert.equal(await createLevelSource(ARENA2, undefined, { reach: 'all', loaded: files, dayRolls })(key.replace(/\.c\d+/, '')), null, 'a page without the pack asks for a room nobody lays');
  }
  assert.deepEqual(checked, { whole: LAIRS_OF_EACH, oneCell: LAIRS_OF_EACH }, 'lairs a pack takes, and lends a cell');
});
