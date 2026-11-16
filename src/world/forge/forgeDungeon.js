// THE FORGE'S DUNGEON: every dungeon is laid in blocks of Daggerfall Online's own (forgeBlock.js) on the squares its source
// dungeon's interior blocks stood on - but a palace, a made level and the arena's own, whose blocks hold their people.
// Its border caps go - a Forge block closes its own outer edges - and every two blocks side by side share an edge
// contract: one or two doorways, each a cell along the edge and a storey both blocks have. Each block is served by name
// through the world-data door (a block family), and its meshes through the model registry; the names, ids and seeds are
// a pure function of the dungeon's own identity, so every client lays the same dungeon.
import { registerPortBlockFamily, forgetPortBlock } from '../../formats/worldData/worldDataReplacement.js';
import { registerCustomModel, unregisterCustomModel } from '../customModels.js';
import { fnv1a } from '../../formats/fnv1a.js';
import { utf8 } from '../dungeon/plan/sha256.js';
import { laneRandom } from '../dungeon/plan/seedLanes.js';
import { DUNGEON_TYPES } from '../../formats/mapsFile.js';
import { madeLevelOf } from '../../systems/madeLevel.js';
import { isArenaFloor } from '../arena/arenaFloor.js';
import { FORGE, DEFAULT_STYLE, OPPOSITE } from './forgeGrid.js';
import { forgeBlockRecord, forgeDfBlock, doorModel } from './forgeBlock.js';
import { FORGE_STYLE_SETS } from './forgePictures.js';
import { gateModel, riddleStoneModel } from './forgeRiddle.js';
import { forgeCastOf } from './forgePeople.js';
import { pinnedForgeName } from './forgePin.js';
import { forgeSceneryOf, forgeTrapOf, trapPlateModel } from './forgeScenery.js';

/** The Forge's version: a change to what it lays is a new version, so a save or a room of the old one is told apart. */
export const FORGE_VERSION = 2;
/** Ranges no other block or model of the game's or the port's takes. A block's index and a dungeon's model window are
 *  the session's own, handed out in turn, so no two dungeons ever share one: the meshes the pipeline keeps are keyed by
 *  model id. Neither travels - the print names a Forge block's models by their place (dungeonPlan.js layoutDigest).
 *  A dungeon let go whole gives its window up, and takes the next one when it is laid again. */
export const FORGE_BLOCK_INDEX = 100_000_000;
export const FORGE_MODEL_BASE = 1_000_000_000;
export const FORGE_MODEL_WINDOW = 4096;
/** The windows under 2 ^ 31: a session would lay this many dungeons before one came round again. */
export const FORGE_WINDOWS = Math.floor((2 ** 31 - FORGE_MODEL_BASE) / FORGE_MODEL_WINDOW);
export const FORGE_POSITION = 2 ** 40;
/** The one door model every Forge block's doors stand (one mesh, not one a block), under the model window's range; and
 *  the riddle vault's portcullis and riddle stone (forgeRiddle.js) and the trap's plate (forgeScenery.js) beside it. */
export const FORGE_DOOR_MODEL = FORGE_MODEL_BASE - 1;
export const FORGE_GATE_MODEL = FORGE_MODEL_BASE - 2;
export const FORGE_STONE_MODEL = FORGE_MODEL_BASE - 3;
export const FORGE_PLATE_MODEL = FORGE_MODEL_BASE - 4;
const SHARED_MODELS = new Set([FORGE_DOOR_MODEL, FORGE_GATE_MODEL, FORGE_STONE_MODEL, FORGE_PLATE_MODEL]);
/** Is a model id the Forge's: a shared one, or one of a dungeon's window? */
export const isForgeModel = (id) => SHARED_MODELS.has(id) || id >= FORGE_MODEL_BASE;
/** The dungeons whose made blocks and meshes are kept: the last two made, and always the one stood in (forgePin.js). An
 *  older one's meshes are unregistered and its made blocks forgotten, made again if it is laid again. */
export const FORGE_KEEP_DUNGEONS = 2;
/** The dungeons whose block names and model windows are kept, for the quests that ask after many: an older one's are
 *  forgotten too, but the one stood in, and named again when it is laid again. */
export const FORGE_KEEP_LOCATED = 64;

/**
 * Does the Forge lay this dungeon? Every dungeon Daggerfall's blocks laid: the main story's, the palaces and the
 * capitals' castles (their courts carried, forgePeople.js), the arena's undercroft. A made level (the Burning Court,
 * the Hour, the Spire, the ketch) and the arena's floor are laid in blocks of their own already.
 */
export function forgeTakes(loc) {
  if (!loc?.hasDungeon || !(loc.dungeon?.blocks ?? []).some((b) => !isBorder(b.blockName))) return false;
  return madeLevelOf(loc) == null && !isArenaFloor(loc);
}

/** Each type's look and rooms: its main archive and its second, how many rooms a storey, their size, height and
 *  shape, and the share of its doorways a door stands in. */
const STYLES = Object.freeze({
  crypt: {
    sets: FORGE_STYLE_SETS.crypt,
    rooms: [3, 5],
    roomCells: [2, 4],
    roomH: [3.2, 4.4],
    shape: 'rect',
    doors: 0.6,
  },
  hall: {
    sets: FORGE_STYLE_SETS.hall,
    rooms: [2, 4],
    roomCells: [3, 7],
    roomH: [4.0, 5.6],
    shape: 'mixed',
    doors: 0.5,
  },
  cave: { sets: FORGE_STYLE_SETS.cave, rooms: [2, 4], roomCells: [3, 6], roomH: [4.4, 5.6], shape: 'cave', doors: 0.1 },
  cells: {
    sets: FORGE_STYLE_SETS.cells,
    rooms: [4, 6],
    roomCells: [2, 3],
    roomH: [3.2, 3.6],
    shape: 'rect',
    doors: 0.8,
  },
  temple: {
    sets: FORGE_STYLE_SETS.temple,
    rooms: [2, 4],
    roomCells: [3, 6],
    roomH: [4.4, 5.6],
    shape: 'mixed',
    doors: 0.5,
  },
  mine: { sets: FORGE_STYLE_SETS.mine, rooms: [2, 3], roomCells: [2, 5], roomH: [3.2, 4.4], shape: 'cave', doors: 0.2 },
  // a castle's block: a court's great rooms, high and square, their pillars standing
  court: {
    sets: FORGE_STYLE_SETS.court,
    rooms: [2, 3],
    roomCells: [5, 7],
    roomH: [4.8, 5.6],
    shape: 'rect',
    doors: 0.6,
  },
});
const TYPES = DUNGEON_TYPES;
const STYLE_OF = new Map([
  [TYPES.Crypt, 'crypt'],
  [TYPES.Cemetery, 'crypt'],
  [TYPES.OrcStronghold, 'hall'],
  [TYPES.HumanStronghold, 'hall'],
  [TYPES.RuinedCastle, 'hall'],
  [TYPES.GiantStronghold, 'hall'],
  [TYPES.BarbarianStronghold, 'hall'],
  [TYPES.NaturalCave, 'cave'],
  [TYPES.SpiderNest, 'cave'],
  [TYPES.HarpyNest, 'cave'],
  [TYPES.VolcanicCaves, 'cave'],
  [TYPES.ScorpionNest, 'cave'],
  [TYPES.DragonsDen, 'cave'],
  [TYPES.Prison, 'cells'],
  [TYPES.DesecratedTemple, 'temple'],
  [TYPES.Coven, 'temple'],
  [TYPES.VampireHaunt, 'temple'],
  [TYPES.Laboratory, 'temple'],
  [TYPES.Mine, 'mine'],
]);
/** A dungeon type's style (a type the table does not know builds halls). */
export const forgeStyleOf = (type) => STYLES[STYLE_OF.get(type) ?? 'hall'];

const seedOf = (text) => fnv1a(utf8(text)) >>> 0;
const isBorder = (name) => /^B/i.test(String(name ?? ''));
/** The kind of block a source was - normal, wet, a quest's or a mausoleum's, by its name's first letter - which a
 *  landmark's name reads (systems/dungeon/landmarkLaw.js). */
const kindOf = (name) => (/^[NWSM]/i.test(String(name ?? '')) ? String(name)[0].toUpperCase() : 'N');

/**
 * THE DUNGEON'S SPEC, from its source location: its key (the map id, the location id and the squares), and for each
 * interior block its square, seed, storeys and openings. Pure.
 */
export function forgeDungeonSpec(loc) {
  const src = (loc?.dungeon?.blocks ?? []).filter((b) => !isBorder(b.blockName));
  const mapId = loc?.mapTableData?.mapId ?? 0,
    locationId = loc?.dungeon?.recordElement?.header?.locationId ?? 0;
  const key = `${FORGE_VERSION}:${mapId}:${locationId}:${src.map((b) => `${b.x},${b.z}`).join(';')}`;
  const type = loc?.mapTableData?.dungeonType;
  const style = forgeStyleOf(type);
  const blocks = src.map((b, i) => {
    const rng = laneRandom(seedOf(`forge:storeys:${key}:${i}`));
    const { people, foes, riddles, castle } = forgeCastOf(b.blockName);
    return {
      x: b.x,
      z: b.z,
      start: !!b.isStartingBlock,
      people,
      foes,
      riddles,
      castle,
      kind: kindOf(b.blockName),
      scenery: castle ? [] : forgeSceneryOf(type),
      trap: castle ? null : forgeTrapOf(type),
      seed: seedOf(`forge:block:${key}:${i}`),
      storeys: b.isStartingBlock ? rng.int(1, 2) : rng.int(1, FORGE.maxStoreys),
      openings: [],
      style: { ...DEFAULT_STYLE, ...(castle ? STYLES.court : style) },
    };
  });
  const byCell = new Map(blocks.map((b, i) => [`${b.x},${b.z}`, i]));
  blocks.forEach((a, i) => {
    for (const [side, dx, dz] of [
      [0, 1, 0],
      [1, 0, 1],
    ]) {
      const j = byCell.get(`${a.x + dx},${a.z + dz}`);
      if (j === undefined) continue;
      const b = blocks[j];
      const rng = laneRandom(seedOf(`forge:edge:${key}:${i}:${j}`));
      const count = rng.int(1, 2);
      const cells = new Set();
      for (let k = 0; k < count; k++) {
        const cell = rng.int(FORGE.edgeLo, FORGE.edgeHi);
        if (cells.has(cell)) continue;
        cells.add(cell);
        const storey = rng.int(0, Math.min(a.storeys, b.storeys) - 1);
        a.openings.push({ side, cell, storey });
        b.openings.push({ side: OPPOSITE[side], cell, storey });
      }
    }
  });
  return { key, blocks };
}

const _entries = new Map(); // name -> { key, spec, index, position, modelBase }
const _names = new Map(); // index -> name
const _indices = new Map(); // name -> its index, while it is named
const _windows = new Map(); // key -> its model window, while it is named
let _nextIndex = 0,
  _nextWindow = 0;
const _located = new Map(); // key -> its block names, the latest laid last
const _made = new Map(); // key -> the model ids its made blocks registered, the latest made last
let _installed = false;

/** Moves a key to the end of an LRU, with `fresh()` its value when it is new; answers the value. */
function touch(lru, key, fresh) {
  const value = lru.get(key) ?? fresh();
  lru.delete(key);
  lru.set(key, value);
  return value;
}

/** Lets an LRU's oldest dungeons go past `keep`, by `letGo` - never the one stood in. */
function trim(lru, keep, letGo) {
  const pinned = _entries.get(pinnedForgeName())?.key;
  for (const key of [...lru.keys()]) {
    if (lru.size <= keep) return;
    if (key !== pinned) letGo(key);
  }
}

/** The block a name stands for, made when first read: its meshes registered under its ids, then its record. */
function makeBlock(name) {
  const entry = _entries.get(name);
  if (!entry) return null;
  const [main, second] = entry.spec.style.sets ?? FORGE_STYLE_SETS.hall;
  const rec = forgeBlockRecord(entry.spec, {
    models: (level) => entry.modelBase + level,
    exitModel: entry.modelBase + FORGE.maxStoreys,
    doorModelId: FORGE_DOOR_MODEL,
    gateModelId: FORGE_GATE_MODEL,
    stoneModelId: FORGE_STONE_MODEL,
    plateModelId: FORGE_PLATE_MODEL,
    sets: { room: (id) => (id % 3 === 2 ? second : main), corridor: main },
    alt: (id) => id % 2 === 1,
  });
  const models = touch(_made, entry.key, () => new Set());
  for (const [id, model] of rec.models) {
    if (SHARED_MODELS.has(id)) continue;
    registerCustomModel(id, () => model);
    models.add(id);
  }
  trim(_made, FORGE_KEEP_DUNGEONS, letGoMade);
  return forgeDfBlock(name, entry.index, entry.position, rec.rdbBlock);
}

/** A dungeon's made blocks and meshes let go: its meshes unregistered, its made blocks forgotten (its names kept). */
function letGoMade(key) {
  const models = _made.get(key);
  if (!models) return;
  _made.delete(key);
  for (const id of models) unregisterCustomModel(id);
  for (const name of _located.get(key) ?? []) if (_entries.get(name)?.key === key) forgetPortBlock(name);
}

/** A dungeon let go whole: its made blocks and meshes, and its names where no later dungeon took them. */
function letGoLocated(key) {
  letGoMade(key);
  const names = _located.get(key);
  _located.delete(key);
  _windows.delete(key);
  for (const name of names ?? []) {
    const entry = _entries.get(name);
    if (entry?.key !== key) continue;
    _entries.delete(name);
    _indices.delete(name);
    if (_names.get(entry.index) === name) _names.delete(entry.index);
    forgetPortBlock(name);
  }
}

/** How many dungeons the Forge holds: named, made, and with a model window (for a test and the lab). */
export const forgeHeld = () => ({ located: _located.size, made: _made.size, windows: _windows.size });

/** Once: the block family the world-data door asks for a Forge block's name and index, and the shared door. */
export function installForge() {
  if (_installed) return;
  _installed = true;
  let door = null,
    gate = null,
    stone = null,
    plate = null;
  registerCustomModel(FORGE_DOOR_MODEL, () => (door ??= doorModel()));
  registerCustomModel(FORGE_GATE_MODEL, () => (gate ??= gateModel()));
  registerCustomModel(FORGE_STONE_MODEL, () => (stone ??= riddleStoneModel()));
  registerCustomModel(FORGE_PLATE_MODEL, () => (plate ??= trapPlateModel()));
  registerPortBlockFamily({
    indexOf: (name) => _entries.get(name)?.index ?? -1,
    nameOf: (index) => _names.get(index) ?? null,
    make: (name) => makeBlock(name),
    keep: 128,
  });
}

/** A block's name: NF and two 32-bit hashes in seven base-36 digits each - an N first, an ordinary block's
 *  (formats/blocksFile.js getRdbType). Every client names a block alike, and 64 bits never name two blocks one name. */
export const forgeBlockName = (high, low) =>
  `NF${[high, low]
    .map((hash) => (hash >>> 0).toString(36).padStart(7, '0'))
    .join('')
    .toUpperCase()}.RDB`;
export const isForgeName = (name) => /^NF[0-9A-Z]{14}\.RDB$/.test(String(name ?? ''));
/** A Forge model's place in its dungeon - its block's slot and storey - the same in every window, so a print agrees
 *  whatever window a session gave the dungeon; any other id as it is. */
export const forgeModelKey = (id) =>
  id >= FORGE_MODEL_BASE ? -1 - ((id - FORGE_MODEL_BASE) % FORGE_MODEL_WINDOW) : id;

/**
 * THE LOCATION AS THE FORGE LAYS IT: the source's interior squares, each a Forge block by name, the way-in block kept;
 * no border cap. Registers each block's spec so the world-data door can make it. Pure but for that registry. The world
 * lays every dungeon forgeTakes takes through it (world/smallerDungeons.js dungeonLocationFor).
 */
export function forgeLocation(loc) {
  installForge();
  const spec = forgeDungeonSpec(loc);
  const names = touch(_located, spec.key, () => new Set());
  trim(_located, FORGE_KEEP_LOCATED, letGoLocated);
  if (!_windows.has(spec.key)) _windows.set(spec.key, (_nextWindow++ % FORGE_WINDOWS) * FORGE_MODEL_WINDOW);
  const window = _windows.get(spec.key);
  const blocks = spec.blocks.map((b, i) => {
    const nameHash = seedOf(`forge:name:${spec.key}:${i}`);
    const name = forgeBlockName(nameHash, seedOf(`forge:name:low:${spec.key}:${i}`));
    if (!_indices.has(name)) _indices.set(name, FORGE_BLOCK_INDEX + (_nextIndex++ % (2 ** 31 - FORGE_BLOCK_INDEX)));
    const index = _indices.get(name);
    const entry = {
      key: spec.key,
      spec: b,
      index,
      position: FORGE_POSITION + (nameHash % 2 ** 28) * 2 ** 20,
      modelBase: FORGE_MODEL_BASE + window + i * 8,
    };
    // a name another dungeon's block held: its made block is let go, so the next read makes this one
    if (_entries.has(name) && _entries.get(name).key !== spec.key) forgetPortBlock(name);
    _entries.set(name, entry);
    _names.set(index, name);
    names.add(name);
    return {
      x: b.x,
      z: b.z,
      blockNumber: index,
      blockIndex: index,
      blockName: name,
      isStartingBlock: b.start,
      kind: b.kind,
    };
  });
  // the plan's kit is the Forge's version (world/dungeon/plan/dungeonPlan.js): a save or a room of another is told apart
  return { ...loc, forge: FORGE_VERSION, kit: FORGE_VERSION, dungeon: { ...loc.dungeon, blocks } };
}
