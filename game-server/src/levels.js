// The server builds a room's level itself, from the game's own files, so no client says where the
// walls are. A dungeon is laid out by the same code the client runs (dungeonLayout.js, at the size
// the online world gives it), and its room key is worked out again from that build: a level whose
// key differs from the room's is not the room's level, and none is used.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { GS_MARKED_FILES } from '../../src/net/gsWire.js';
import { MapsFile } from '../../src/formats/mapsFile.js';
import { BlocksFile } from '../../src/formats/blocksFile.js';
import { Arch3dFile } from '../../src/formats/arch3dFile.js';
import { dfMeshToModel, GLOBAL_SCALE } from '../../src/world/meshReader.js';
import { customModelFor, customAliasFor, emptyModel } from '../../src/world/customModels.js';
import { layoutDungeon } from '../../src/world/dungeon/dungeonLayout.js';
import { RDB_SIDE } from '../../src/world/rdbLayout.js';
import { ActionSystem, classifyPlacementAction, markerActs } from '../../src/world/actionSystem.js';
import { worldAabb } from '../../src/player/activate.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { isCellRoom } from '../../src/net/wire.js';
import { instanceOf } from '../../src/net/instanceRoom.js';
import { rolledDayOf } from '../../src/world/dungeon/dungeonDayRoll.js';
import { dayRollToRead, roomLaidRoll } from './dungeonRoomRoll.js';
import { gsReaches } from '../../src/net/gsReach.js';
import { trs, multiply } from '../../src/world/mat4.js';
import { Collider } from '../../src/player/collider.js';
import { interiorLevel, openTownPacks } from './interiors.js';
import { loadPlace, PLACES_DIR } from './places.js';
import { searchableKind, searchLockValue } from '../../src/systems/searchables.js';
import { noteStreetFiles } from './frontDoors.js';
import { madeDungeonOf, madeDungeonLocation, pastTheBayRoom, pastTheBayMaps, spawnIndexOf, madeBlocks } from './madeDungeons.js';
import { warmLairs } from './pastTheBayLairs.js';
import { madeTownRoom, warmMadeTowns } from './madeBuildings.js';
import { tamrielReady } from './serverTamriel.js';
import { cyrodiilMask } from '../../src/systems/wild/cyrodiilZone.js';
import { abyssWaterLevel, boundsTopY } from '../../src/world/oceanHoles.js';
import { setCityMaps } from '../../src/world/cityDistance.js';

/** A block's water level that means no water. */
const DRY = 10000;
const DUNGEON_KEY = /^dungeon:m(\d+)/;
/** A room key's curated block tag (src/net/online.js roomKeyFor), a rerolled dungeon's day tag the one after it. */
const CURATED_TAG = /\.c\d+(?=(?:\.d\d+)?$)/;

/**
 * A cell of open country or a town's streets: a room the server has no walls for. Its level is open ground with no
 * layout, so every foe in it is one a page asked for, and each is led by that page (ledFoes.js). Its frame is the
 * world's own, in metres. `maps` is the game's maps, which say where a location's ground is (wilds.js).
 */
export function fieldLevel(files, roomKey) {
  const header = { locationId: 0, unknown2: 0 };
  const location = { field: true, regionIndex: 0, mapTableData: {}, dungeon: { recordElement: { header } } };
  noteStreetFiles(files);
  return { field: true, foesKey: roomKey, roomKey, collider: new Collider(), actions: null, waterSurfaceYAt: null, dungeon: { blocks: [] }, location, bytes: files.bytes, arena2: files.arena2 ?? null, maps: files.maps ?? null };
}

const marksOf = new Map();
/**
 * The mark of each marked game file in `arena2` (gsWire.js GS_MARKED_FILES): the first sixteen hex digits of its
 * SHA-256, read once a thread. A file that is not there has none. Null with no folder.
 */
export function fileMarksOf(arena2) {
  if (!arena2) return null;
  if (!marksOf.has(arena2)) {
    const marks = [];
    for (const name of GS_MARKED_FILES) {
      try {
        marks.push([name, createHash('sha256').update(readFileSync(join(arena2, name))).digest('hex').slice(0, 16)]);
      } catch {
        // a folder without the file marks none of it
      }
    }
    marksOf.set(arena2, marks);
  }
  return marksOf.get(arena2);
}

/** The game's files, read once, `bytes` for any other the server reads later, and `arena2`, the folder they are read from. */
export function loadGameFiles(arena2) {
  const bytes = (name) => new Uint8Array(readFileSync(join(arena2, name)));
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  setCityMaps(maps);
  const blocks = new BlocksFile();
  blocks.load(bytes('BLOCKS.BSA'));
  const arch = new Arch3dFile();
  arch.load(bytes('ARCH3D.BSA'));
  return { maps, blocks, arch, bytes, arena2 };
}

/** A model's geometry as the client's dungeon build reads it: a registered model first, then ARCH3D. */
function modelReader(arch) {
  const cache = new Map();
  return (id) => {
    if (!cache.has(id)) {
      const custom = customModelFor(id);
      const alias = custom ? null : customAliasFor(id);
      const index = custom ? -1 : arch.getRecordIndex(alias ? alias.model : id);
      cache.set(id, custom ?? (index === -1 ? emptyModel() : dfMeshToModel(arch.getMesh(index), () => ({ width: 1, height: 1 }))));
    }
    return cache.get(id);
  };
}

/** The location of a MAPS.BSA map id, or null. */
export function bayLocationOf(maps, mapId) {
  // BAY-OWN: a `dungeon:m<id>` room is keyed by MAPS.BSA's map id, so its row is the Bay's own data.
  const signed = mapId | 0;
  for (let region = 0; region < maps.regionCount; region++) {
    const index = maps.getRegion(region)?.mapIdLookup?.get(signed);
    if (index !== undefined) return maps.getLocation(region, index);
  }
  return null;
}

/**
 * The dungeon map id `mapId` names, as its room is laid: a MAPS.BSA dungeon's row, else the one the port made on the
 * id (madeDungeons.js), laid from `dayRoll` where its room names a roll. Null for an id that names no dungeon. It lays
 * no block, so it leaves the world-data door as it stands.
 * @param {{ maps: any, blocks?: any, bytes?: (name: string) => Uint8Array }} files
 * @param {number} mapId
 * @param {?{ day: number, roll: object }} [dayRoll] the roll its room is laid from (dungeonRoomRoll.js roomLaidRoll)
 */
export const roomDungeonLocation = (files, mapId, dayRoll = null) => bayLocationOf(files.maps, mapId) ?? madeDungeonLocation(files, mapId, dayRoll);

/** A placement's lock when it is a chest or a crate the page locks (dungeonContext.js searchables), else 0. */
export const boxLockOf = (p, bi, mapId) => (p.action ? 0 : searchLockValue(searchableKind(p.modelIdNum), `d${mapId}`, `${bi}:${p.position}`));

/**
 * A dungeon room's level: its walls in a collider, its doors and platforms in an ActionSystem
 * (added as the client's dungeon build adds them, so their keys are the client's), its laid-out
 * blocks, the water surface at a point, its location as the client builds it, its locked chests and crates (`boxes`) and the game's files
 * (`bytes` and their folder `arena2`, for its foes, foes.js). Null when the key names no dungeon this server can build as the client does.
 * An instance's room is its place's public room at the layout its key names (net/instanceRoom.js): the world's drawn
 * layout is built at any reach, as its public room is; the dungeon whole where `reach` holds `dungeons`. So is the whole
 * public room of a dungeon the world draws smaller: a quest's dungeon where no instance can be had.
 * A dungeon the port made on an id of its own is built as its page builds it (madeDungeons.js), an abyss flooded (drownAbyss).
 * A rerolled dungeon's day room is laid from `dayRoll`, the roll its page laid it from (dayRollReads.js); its key names the day.
 */
export function dungeonLevel(files, roomKey, getModel = modelReader(files.arch), { reach = 'bay', dayRoll = null } = {}) {
  const match = DUNGEON_KEY.exec(roomKey);
  if (!match) return null;
  const instance = instanceOf(roomKey);
  const mapId = Number(match[1]);
  const location = bayLocationOf(files.maps, mapId) ?? madeDungeonOf(files, mapId, dayRoll);
  if (!location?.hasDungeon) return null;
  const keyOf = (sized) => roomKeyFor({ mode: 'dungeon', mapId: location.abyss?.id ?? location.mapTableData.mapId, size: dungeonRoomSize(sized), day: rolledDayOf(sized) });
  const want = instance?.base ?? roomKey;
  let built = dungeonLocationFor(location, { online: true });
  // a curated block is a game-made dungeon's drawn build's alone: its room without the block's tag is the whole
  // build at the same size, which the relay leaves to the server as it does the drawn one (gsDungeonRoom), in an
  // instance as in public
  const curatedWhole = keyOf(built) !== want && keyOf(built).replace(CURATED_TAG, '') === want;
  const drawn = keyOf(built) === want || curatedWhole;
  if (instance && !drawn && !gsReaches(reach, 'dungeons')) return null;
  if (curatedWhole || (!drawn && gsReaches(reach, 'dungeons'))) built = dungeonLocationFor(location, { online: true, whole: true });
  if (keyOf(built) !== want) return null;
  const dungeon = layoutDungeon(built, files.blocks, getModel);
  const collider = new Collider(() => -Infinity);
  const actions = new ActionSystem(collider);
  /** @type {Map<string, { lock: number, aabb: any }>} the locked chests and crates, by `block:position` */
  const boxes = new Map();
  // an abyss is flooded a metre over its tallest model, every one its page stands counted, a hidden door's too
  let top = -Infinity;
  const measure = location.abyss ? (model, matrix) => (top = Math.max(top, boundsTopY(model.positions ?? [], matrix))) : () => {};
  for (const [bi, b] of dungeon.blocks.entries()) {
    const origin = trs(b.originX, 0, b.originZ, 0, 0, 0);
    for (const p of b.layout.placements) {
      const model = getModel(p.modelIdNum);
      if (!model.positions?.length) continue;
      const matrix = multiply(origin, p.matrix);
      measure(model, matrix);
      if (p.pack?.animation) {
        // a dungeon pack's animated model: its walls move with it, on the room's own clock
        actions.addAnimated(bi, p.position, model, matrix, { animation: p.pack.animation, action: p.action, solid: !p.pack.passable }).aabb = worldAabb(model.positions, matrix);
        continue;
      }
      const kind = p.action ? classifyPlacementAction(p.action.actionFlag, false) : null;
      if (kind === 'move' || kind === 'specialDoor') {
        const o = kind === 'move' ? actions.addAction(bi, p.position, model, matrix, p.action) : actions.addSpecialDoor(bi, p.position, model, matrix, p.action);
        o.aabb = worldAabb(model.positions, matrix);
        o.restOnlyTrigger = true;
        continue;
      }
      const at = [matrix[12], matrix[13], matrix[14]];
      if (kind === 'effect') actions.addEffect(bi, p.position, p.action, at, p.modelIdNum).aabb = worldAabb(model.positions, matrix);
      else if (kind) actions.addRelay(bi, p.position, p.action, worldAabb(model.positions, matrix), at, p.modelIdNum);
      const lock = boxLockOf(p, bi, built.mapTableData.mapId);
      if (lock > 0) boxes.set(`${bi}:${p.position}`, { lock, aabb: worldAabb(model.positions, matrix) });
      if (!p.pack?.passable) collider.addMesh('dungeon', model.positions, model.indices, matrix);
    }
    for (const d of b.layout.actionDoors) {
      const model = getModel(d.modelIdNum);
      if (model.positions?.length) measure(model, multiply(origin, d.matrix));
      if (d.disabled || !model.positions?.length) continue;
      const matrix = multiply(origin, d.matrix);
      const o = actions.addDoor(model, matrix, { ns: bi, positionKey: d.position, action: d.action, startingLockValue: d.startingLockValue, loadID: d.loadID });
      if (d.action) {
        o.aabb = worldAabb(model.positions, matrix);
        o.restOnlyTrigger = true;
      }
    }
    // the acting flats and markers, as the page adds them: a torch that works a lever arms the platforms it moves
    // (acts.js), however far they stand. Their boxes are the page's; the gate measures to their centres.
    for (const f of b.layout.flats) if (f.action) actions.addFlat(bi, f.position, f.action, [f.x + b.originX, f.y, f.z + b.originZ]);
    for (const m of b.layout.markers) if (markerActs(m)) actions.addFlat(bi, m.position, m.action, [m.x + b.originX, m.y, m.z + b.originZ]);
  }
  if (location.abyss) built = drownAbyss(built, dungeon, top);
  const blockAt = (x, z) => dungeon.blocks.find((b) => x >= b.originX && x < b.originX + RDB_SIDE && z >= b.originZ && z < b.originZ + RDB_SIDE) ?? null;
  const waterSurfaceYAt = (x, z) => {
    const level = blockAt(x, z)?.layout.waterLevel;
    return level == null || level === DRY ? null : -level * GLOBAL_SCALE;
  };
  return { roomKey, collider, actions, dungeon, waterSurfaceYAt, location: built, boxes, bytes: files.bytes, arena2: files.arena2 ?? null, groundMaps: files.maps ?? null, ...(location.abyss ? { abyss: location.abyss } : {}) };
}

/**
 * An abyss laid out, as its page's OnSetDungeon leaves it (scenes/oceanHolesAbyss.js): every block's water at the
 * flood's level and the location under the abyss's name and id. Each block keeps the level it was laid out at
 * (`laidWaterLevel`), which its layout's foes were drawn by before the flood. A dungeon with no start marker stays dry.
 * Answers the location renamed. @param {any} built @param {any} dungeon @param {number} top
 */
export function drownAbyss(built, dungeon, top) {
  const renamed = { ...built, mapTableData: { ...built.mapTableData, mapId: built.abyss.id } };
  if (!dungeon.startMarker) return renamed;
  const level = abyssWaterLevel(dungeon.startMarker.y, top, 0);
  for (const b of dungeon.blocks) {
    b.laidWaterLevel = b.layout.waterLevel;
    b.layout.waterLevel = level;
  }
  return { ...renamed, dungeon: { ...renamed.dungeon, blocks: renamed.dungeon.blocks.map((b) => ({ ...b, waterLevel: level })) } };
}

/**
 * The level of a dungeon room the port made past the Bay, the continent installed: a day's room laid from that day's
 * roll, once `dayRolls` reads it, and null with no reader or no roll kept; a spawn's room on its own roll, which is
 * worked out here; any other room as dungeonLevel builds it.
 * @param {any} files @param {string} roomKey @param {(id: number) => any} getModel
 * @param {{ reach: string, dayRolls: ?{ rollOf: (id: number, day: number) => Promise<object | null> } }} options
 */
function pastTheBayLevel(files, roomKey, getModel, { reach, dayRolls }) {
  const levelOn = (/** @type {?{ day: number, roll: object } | undefined} */ laid) => (laid === undefined ? null : dungeonLevel(files, roomKey, getModel, { reach, dayRoll: laid }));
  const toRead = dayRollToRead(roomKey);
  if (!toRead) return levelOn(roomLaidRoll(roomKey));
  if (!dayRolls) return null;
  return dayRolls.rollOf(toRead.id, toRead.day).then((roll) => levelOn(roomLaidRoll(roomKey, roll && { day: toRead.day, roll })));
}

/**
 * Where a server's rooms get their levels: built from the game files at `arena2` when it is set
 * and the room is one it can build, and otherwise read from the place files in `places`. A build
 * that throws is logged and falls back to the place file, so one bad room never stops a thread.
 */
export function levelSourceFor({ arena2 = null, places = null, log = console.log, reach = 'bay', dayRolls = null } = {}) {
  const levelOf = arena2 ? createLevelSource(arena2, undefined, { reach, dayRolls }) : () => null;
  const dir = places || PLACES_DIR;
  const source = (/** @type {string} */ key) =>
    Promise.resolve()
      .then(() => levelOf(key))
      .catch((e) => {
        log(`build: ${key} failed: ${e?.message ?? e}`);
        return null;
      })
      .then((level) => level ?? loadPlace(dir, key));
  /** What a first build would read and work out, done now (createLevelSource warm). A fault is said, and the
   *  rooms build as before. Answers the milliseconds it took, or null with nothing to warm. */
  source.warm = () =>
    Promise.resolve()
      .then(() => /** @type {any} */ (levelOf).warm?.() ?? null)
      .catch((e) => {
        log(`build: the warm-up failed: ${e?.message ?? e}`);
        return null;
      });
  return source;
}

/**
 * Builds levels for the rooms a server is asked for, the game's files read on the first: a dungeon
 * at once, a building as a promise. `root` is the repository, whose vendor folder holds the town packs. `reach` is
 * how far the server's rooms go (src/net/gsReach.js). `dayRolls` reads the roll a rerolled dungeon's day room is laid
 * from (dayRollReads.js); with none, no day's room is built.
 */
export function createLevelSource(arena2, root = new URL('../../', import.meta.url), { reach = 'bay', loaded = null, dayRolls = null } = {}) {
  let files = loaded;
  let getModel = null;
  const levelOf = (/** @type {string} */ roomKey) => {
    const dungeon = DUNGEON_KEY.test(roomKey);
    const field = !dungeon && isCellRoom(roomKey) && gsReaches(reach, 'all');
    if (!dungeon && !field && !roomKey.startsWith('interior:')) return null;
    files ??= loadGameFiles(arena2);
    if (field) return fieldLevel(files, roomKey);
    // a building's room holds the foes its pages ask for where the reach holds indoors; one of a town the port made
    // past the Bay is typed off the continent, which this thread installs first (madeBuildings.js)
    const foes = { foes: gsReaches(reach, 'indoors') };
    if (!dungeon && madeTownRoom(roomKey)) return tamrielReady(files).then(() => interiorLevel(files, roomKey, root, undefined, foes));
    if (!dungeon) return interiorLevel(files, roomKey, root, undefined, foes);
    getModel ??= modelReader(files.arch);
    // a dungeon the port made past the Bay is dressed off the continent, which this thread installs first
    if (pastTheBayRoom(roomKey)) return tamrielReady(files).then(() => pastTheBayLevel(files, roomKey, getModel, { reach, dayRolls }));
    return dungeonLevel(files, roomKey, getModel, { reach });
  };
  /**
   * Everything a room's first build reads and works out once a thread, done ahead of any room: the game's files,
   * the world-data door with the town packs, the continent, the tables of the towns, lairs and dungeons the port
   * made past the Bay, and Cyrodiil's tiers, which a cell's first ask reads. Each takes hundreds of milliseconds,
   * which a build in a tick's gap has not got. Answers the milliseconds it took.
   */
  levelOf.warm = async () => {
    const t0 = performance.now();
    files ??= loadGameFiles(arena2);
    getModel ??= modelReader(files.arch);
    openTownPacks(files, root);
    if (await tamrielReady(files)) {
      warmMadeTowns(files);
      warmLairs(files);
      pastTheBayMaps(files.maps);
      spawnIndexOf(files.maps);
      madeBlocks(files);
      cyrodiilMask();
    }
    return performance.now() - t0;
  };
  return levelOf;
}
