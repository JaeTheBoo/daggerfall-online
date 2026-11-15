// A building's room, built on the server by the client's own interior build (interiorContext.js),
// so no client says where its walls are. The town packs stand on the world-data door as the
// client's do, and a room's key names the packs its town was laid out in. The room is built turned
// as its building stands but at no place: the client sends its position less the door's
// translation, so the server needs no town layout and no floating origin.
import { readFileSync } from 'node:fs';
import { gunzipSync } from 'node:zlib';
import { buildInteriorContext } from '../../src/scenes/interiorContext.js';
import { layoutRmbBlock } from '../../src/world/rmbLayout.js';
import { dfMeshToModel } from '../../src/world/meshReader.js';
import { patchSeams } from '../../src/world/arch3dSeams.js';
import { customModelBuilt, customAliasFor } from '../../src/world/customModels.js';
import { installTownStandIns } from '../../src/world/townStandIns.js';
import { isResidence, isTavern } from '../../src/world/buildingNames.js';
import { madeBuilding } from './madeBuildings.js';
import { standRoomHidden } from '../../src/scenes/decor/decorBase.js';
import { LAYOUT_ROOM_MODS } from '../../src/world/interior/interiorShared.js';
import { INSTANCE_TAG_SOURCE } from '../../src/net/instanceRoom.js';
import { openWorldDataPack } from '../../src/formats/worldData/worldDataPack.js';
import {
  registerWorldDataPack,
  installWorldDataReplacement,
  bindWorldDataBlocks,
  quietLocationOverrides,
  setLayoutPinOracle,
  _resetWorldDataReplacement,
} from '../../src/formats/worldData/worldDataReplacement.js';
import { setValue } from '../../src/systems/settings/settings.js';
import { bayLocationOf } from './levels.js';
import { Collider } from '../../src/player/collider.js';

const INTERIOR_KEY = new RegExp(`^interior:m(\\d+)\\.(\\d+)(?:${INSTANCE_TAG_SOURCE})?$`);
/** The layout tag sits above the 24 bits of a building key (interiorShared.js layoutRoomKey). */
const TAG_UNIT = 0x1000000;
/** The client's load order of the town packs: a higher priority wins a file both carry. */
const PACK_PRIORITY = Object.freeze({ 'beautiful-villages': 10, 'beautiful-cities': 20 });

const noop = () => {};
const RENDERER = { createBillboardBatch: () => ({}), destroyBatch: noop, createMesh: () => ({}), destroyMesh: noop, uploadTexture: noop };
/** No pictures: a server has no use for them, and the lights' archive (210) answers none, as the client's tests do. */
const noPictures = async (archive) => (archive === 210 ? null : { recordCount: 0 });

/** A building room's parts: its town's map id, the packs it was laid out in, and its block and record. */
export function interiorKeyParts(roomKey) {
  const m = INTERIOR_KEY.exec(roomKey);
  if (!m) return null;
  const raw = Number(m[2]);
  const tag = Math.floor(raw / TAG_UNIT);
  const key = raw % TAG_UNIT;
  return {
    mapId: Number(m[1]),
    vendors: LAYOUT_ROOM_MODS.filter((_, i) => tag & (1 << i)),
    x: (key >> 16) & 0xff,
    y: (key >> 8) & 0xff,
    record: key & 0xff,
  };
}

/** Opens the world-data door once, with both town packs on it as the client loads them. */
function openDoor(files, root) {
  if (files.door) return files.door;
  setValue('Enhancements', 'AssetInjection', 'True');
  installWorldDataReplacement();
  bindWorldDataBlocks(files.blocks);
  for (const vendor of LAYOUT_ROOM_MODS) {
    const json = JSON.parse(gunzipSync(readFileSync(new URL(`vendor/${vendor}/WorldDataPack/${vendor}.pack.json.gz`, root))).toString('utf8'));
    registerWorldDataPack(openWorldDataPack(json, { blocks: files.blocks }), () => true, { priority: PACK_PRIORITY[vendor] });
  }
  quietLocationOverrides(true);
  installTownStandIns(() => true);
  files.door = { pins: null };
  return files.door;
}

/** The town packs opened on the game's files as a page loads them, for a reader that is no building's room. @param {any} files */
export const openTownPacks = (files, root = new URL('../../', import.meta.url)) => openDoor(files, root);

/**
 * Pins the door to the room's packs for as long as `read` runs. The door keeps what it served
 * whatever pin asked, so a different set of packs from the last read starts it afresh.
 */
async function pinned(files, parts, read) {
  const door = files.door;
  const pins = parts.vendors.join('+');
  if (door.pins !== null && door.pins !== pins) {
    _resetWorldDataReplacement({ assets: false });
    setValue('Enhancements', 'AssetInjection', 'True');
    installWorldDataReplacement();
    bindWorldDataBlocks(files.blocks);
    quietLocationOverrides(true);
  }
  door.pins = pins;
  const pin = { in: new Set(parts.vendors), out: new Set(LAYOUT_ROOM_MODS.filter((v) => !parts.vendors.includes(v))) };
  setLayoutPinOracle(() => pin);
  try {
    return await read();
  } finally {
    setLayoutPinOracle(null);
  }
}

/** The block a building stands in, or null. */
function blockOf(files, parts) {
  const location = bayLocationOf(files.maps, parts.mapId);
  const grid = location?.exterior?.exteriorData;
  if (!grid || parts.x >= grid.width || parts.y >= grid.height) return null;
  return files.blocks.getBlockByName(files.blocks.checkName(files.maps.getRmbBlockName(location, parts.x, parts.y)));
}

/** A model's geometry as the client's pipeline builds it: a port model first, then ARCH3D with its seams mended. */
function modelSource(arch) {
  const cpuModels = new Map();
  const built = new Map();
  const size = () => ({ width: 64, height: 64 });
  const classicModel = (id) => {
    const i = arch.getRecordIndex(id);
    return i === -1 ? null : dfMeshToModel(arch.getMesh(i), size);
  };
  const getGpuMesh = async (id) => {
    if (built.has(id)) return built.get(id);
    let m = await customModelBuilt(id, { classicModel });
    if (!m) {
      const alias = customAliasFor(id);
      const model = alias ? alias.model : id;
      const i = arch.getRecordIndex(model);
      m = i === -1 ? null : dfMeshToModel(patchSeams(model, arch.getMesh(i)), size);
    }
    if (m) cpuModels.set(id, { modelIdNum: id, ...m, doors: m.doors ?? [] });
    built.set(id, m ? { id } : null);
    return built.get(id);
  };
  return { renderer: RENDERER, getGpuMesh, cpuModels, getTexture: noPictures, uploadRecord: noop, uploadRecordFrame: noop, palette: null, getMachineryParts: null };
}

async function quietly(fn) {
  const saved = [console.warn, console.log];
  console.warn = console.log = noop;
  try {
    return await fn();
  } finally {
    [console.warn, console.log] = saved;
  }
}

/**
 * A building room's level: its walls in a collider and its doors in an ActionSystem, keyed as the
 * client's. A town past the Bay's building is a room with no walls (openBuilding); null when the key
 * names a Bay town's building this server cannot build. A house stands with its
 * furniture as every client builds it, each piece its own bucket. `standHidden(list)` takes out what
 * the home's owner took out, as the account service lists it, and nothing else ever does. A home's
 * placed pieces are not here, so its floor is `looseFloor`: a client may stand on one of them. With
 * `foes` it carries what a room's foes read (foesPlace), so the foes a page asks for stand in it.
 */
export function interiorLevel(files, roomKey, root, deps = (files.models ??= modelSource(files.arch)), { foes = false } = {}) {
  const parts = interiorKeyParts(roomKey);
  if (!parts) return Promise.resolve(null);
  openDoor(files, root);
  // One build at a time: the door and its pin are the whole process's.
  const built = (files.queue ?? Promise.resolve())
    .then(() => quietly(() => pinned(files, parts, () => buildRoom(roomKey, parts, files, deps))))
    .then((level) => (level && foes ? { ...level, ...foesPlace(files, parts) } : level))
    .then((level) => level ?? openBuilding(files, roomKey, parts, foes));
  files.queue = built.catch(noop);
  return built;
}

/**
 * A building of a town with no MAPS.BSA row, past the Bay, whose block the server cannot lay out: a room with no walls,
 * as an open cell is (levels.js fieldLevel). A seat's body there is where its page says, at the open world's pace
 * (fieldBody.js), and with `foes` its foes are the ones its pages ask for, held and led as a cell's, their bodies
 * rolled here. A Bay town's building that will not build has no such room: its key names nothing there.
 */
function openBuilding(files, roomKey, parts, foes) {
  if (bayLocationOf(files.maps, parts.mapId)) return null;
  // its type as its page's town stands it, for the services its pools take there (placeUses.js)
  const made = madeBuilding(files, roomKey);
  return { field: true, roomKey, collider: new Collider(), actions: null, waterSurfaceYAt: null, maps: null, buildingType: made?.type ?? null, buildingFaction: made?.factionId ?? null, ...(foes ? foesPlace(files, parts) : {}) };
}

/** The town a building stands in, by its map id, or null. */
function townOf(maps, mapId) {
  // BAY-OWN: a building's room is keyed by its town's MAPS.BSA map id, so its row is the Bay's own data.
  for (let region = 0; region < maps.regionCount; region++) {
    const index = maps.getRegion(region)?.mapIdLookup?.get(mapId | 0);
    if (index !== undefined) return maps.getLocation(region, index);
  }
  return null;
}

/**
 * What a room's foes read of a building (foes.js RoomFoes): the game's files, no laid-out blocks, and a place that
 * is the building's town with the room's own number where a dungeon has its location's.
 */
function foesPlace(files, parts) {
  const town = townOf(files.maps, parts.mapId) ?? {};
  const header = { locationId: parts.mapId >>> 0, unknown2: 0 };
  return { bytes: files.bytes, arena2: files.arena2 ?? null, dungeon: { blocks: [] }, location: { ...town, building: true, dungeon: { recordElement: { header } } } };
}

async function buildRoom(roomKey, parts, files, deps) {
  const block = blockOf(files, parts);
  const placed = block && layoutRmbBlock(block).models.find((p) => p.recordIndex === parts.record);
  if (!placed) return null;
  const turn = placed.matrix.slice();
  turn[12] = turn[13] = turn[14] = 0;
  const type = block.rmbBlock.fldHeader.buildingDataList[parts.record]?.buildingType ?? -1;
  const home = isResidence(type);
  const ctx = await buildInteriorContext(deps, block, block.index, parts.record, 0, 0, turn, { placeCardTable: isTavern(type), baseEditable: home });
  const standHidden = (list) => standRoomHidden(ctx.base, list);
  return {
    standHidden,
    looseFloor: !!ctx.base,
    roomKey,
    collider: ctx.collider,
    actions: ctx.actions,
    waterSurfaceYAt: null,
    enter: ctx.enterMarkers,
    markers: ctx.markers,
    interior: { dfBlock: block, block: block.name, record: parts.record, turn: [turn[0], turn[2], turn[8], turn[10]] },
  };
}
