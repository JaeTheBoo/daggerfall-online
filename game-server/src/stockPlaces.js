// What the game's files say a place holds, for its stock (stockRolls.js): a Bay building's shop shelves and cupboards,
// counted as the interior build counts them (src/scenes/interiorContext.js), and a dungeon's searchable things, in the
// order its build lists them (src/scenes/dungeonContext.js `searchables`). A page names a list by its place among
// these; one past them, or of another kind, stands nowhere. A building a town pack laid out or whose block a pack
// replaces (packBlocks.js), and a place past the Bay, are not read here: there the page's index stands within its
// kind's most. Read once a place, on a judge's thread.
import { isShopShelfModel } from '../../src/systems/shopStock.js';
import { isHouseContainerModel } from '../../src/systems/containers.js';
import { isBedModel } from '../../src/systems/roleplayRealism/rrRealism.js';
import { classicModelIdOf } from '../../src/world/customModels.js';
import { isBulletinBoard } from '../../src/world/rmbLayout.js';
import { isBadInteriorModel, PROP_MODEL_TYPE, INTERIOR_MARKER } from '../../src/world/interior/interiorLayout.js';
import { EDITOR_FLATS_ARCHIVE } from '../../src/world/rmbFlats.js';
import { searchableKind } from '../../src/systems/searchables.js';
import { layoutDungeon } from '../../src/world/dungeon/dungeonLayout.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { instanceOf } from '../../src/net/instanceRoom.js';
import { PACK_BLOCKS } from './packBlocks.js';

const INTERIOR_KEY = /^interior:m(\d{1,10})\.(\d{1,12})(?:\.|$)/;
const DUNGEON_KEY = /^dungeon:m(\d{1,10})/;
/** The layout tag above a building key's 24 bits (interiors.js TAG_UNIT): a town pack laid the town out. */
const TAG_UNIT = 0x1000000;
/** The places read and kept, the ones asked longest ago let go first. */
export const STOCK_PLACES_MAX = 2048;
/** A model to lay a dungeon out by: only the placements' order and models are read, never their shape. */
const NO_SHAPE = Object.freeze({});

/** @type {{ maps: any, blocks: any } | null} */
let files = null;
/** @type {Map<string, any>} */
const kept = new Map();

/** The game's files a judge's thread reads places from (judgePlaces.js judgePlacesSetup), or null for none. @param {{ maps: any, blocks: any } | null} f */
export function setStockFiles(f) {
  files = f && f.maps && f.blocks ? f : null;
  kept.clear();
}

/** The location of a MAPS.BSA map id, or null. @param {any} maps @param {number} mapId */
export function bayLocation(maps, mapId) {
  // BAY-OWN: a building's and a dungeon's room are keyed by MAPS.BSA's map id, so its row is the Bay's own data
  for (let region = 0; region < maps.regionCount; region++) {
    const index = maps.getRegion(region)?.mapIdLookup?.get(mapId | 0);
    if (index !== undefined) return maps.getLocation(region, index);
  }
  return null;
}

/** A Bay building's shop shelves and cupboards, as its interior build sorts its props, or null. @param {string} seat */
function buildingHolds(seat) {
  const m = INTERIOR_KEY.exec(seat);
  if (!m || !files) return null;
  const raw = Number(m[2]);
  if (Math.floor(raw / TAG_UNIT) !== 0) return null;
  const location = bayLocation(files.maps, Number(m[1]));
  const grid = location?.exterior?.exteriorData;
  const x = (raw >> 16) & 0xff, y = (raw >> 8) & 0xff, record = raw & 0xff;
  if (!grid || x >= grid.width || y >= grid.height) return null;
  const name = files.blocks.checkName(files.maps.getRmbBlockName(location, x, y));
  // a block a town pack replaces stands the pack's props, not the classic file's
  if (typeof name !== 'string' || PACK_BLOCKS.has(name.toUpperCase())) return null;
  const block = files.blocks.getBlockByName(name);
  const objects = block?.rmbBlock?.subRecords?.[record]?.interior?.block3dObjectRecords;
  if (!Array.isArray(objects)) return null;
  let shelves = 0;
  let cupboards = 0;
  for (const obj of objects) {
    if (isBadInteriorModel(block.index, record, obj) || isBulletinBoard(obj.modelIdNum) || obj.objectType !== PROP_MODEL_TYPE) continue;
    // a shelf model is a shelf first, a bed is a bed, and only then a model is a cupboard
    if (isShopShelfModel(obj.modelIdNum)) shelves++;
    else if (!isBedModel(classicModelIdOf(obj.modelIdNum)) && isHouseContainerModel(obj.modelIdNum)) cupboards++;
  }
  // a marker the editor flats mark as treasure, where a tavern or a hall stands a pile (interiorContext.js)
  const flats = block?.rmbBlock?.subRecords?.[record]?.interior?.blockFlatObjectRecords;
  const treasures = Array.isArray(flats) ? flats.filter((f) => f.textureArchive === EDITOR_FLATS_ARCHIVE && f.textureRecord === INTERIOR_MARKER.TREASURE).length : null;
  return { shelves, cupboards, treasures };
}

/** A Bay dungeon's searchable things, each by its kind, in its build's order, or null. @param {string} seat */
function dungeonHolds(seat) {
  const m = DUNGEON_KEY.exec(seat);
  if (!m || !files) return null;
  const location = bayLocation(files.maps, Number(m[1]));
  if (!location?.hasDungeon) return null;
  // the room's own build, as the game server lays its level out (levels.js dungeonLevel): the world's drawn layout, an
  // instance's at that layout too, else the dungeon whole
  const want = instanceOf(seat)?.base ?? seat;
  const keyOf = (/** @type {any} */ sized) => roomKeyFor({ mode: 'dungeon', mapId: location.mapTableData.mapId, size: dungeonRoomSize(sized) });
  let built = dungeonLocationFor(location, { online: true });
  if (keyOf(built) !== want) built = dungeonLocationFor(location, { online: true, whole: true });
  if (keyOf(built) !== want) return null;
  const finds = [];
  for (const b of layoutDungeon(built, files.blocks, () => NO_SHAPE).blocks)
    for (const p of b.layout.placements) {
      const kind = p.action ? null : searchableKind(p.modelIdNum);
      if (kind) finds.push(kind);
    }
  return { finds };
}

/**
 * What the files say the place at `seat` holds: `{ shelves, cupboards, treasures }` for a building, `{ finds }` for a dungeon,
 * null where they say nothing. @param {string} seat
 */
export function stockPlaceOf(seat) {
  if (!files || typeof seat !== 'string') return null;
  if (kept.has(seat)) {
    const had = kept.get(seat);
    kept.delete(seat);
    kept.set(seat, had);
    return had;
  }
  let holds = null;
  try {
    holds = seat.startsWith('interior:') ? buildingHolds(seat) : seat.startsWith('dungeon:') ? dungeonHolds(seat) : null;
  } catch {
    holds = null;
  }
  kept.set(seat, holds);
  while (kept.size > STOCK_PLACES_MAX) kept.delete(/** @type {string} */ (kept.keys().next().value));
  return holds;
}
