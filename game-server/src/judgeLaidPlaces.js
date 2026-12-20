// @ts-check
// The buildings the judge's place reader (judgePlaces.js) does not read off a classic block: a Bay town's building
// whose key's layout tag names the town packs its page laid the town with, and a building of a town the port made
// past the Bay (madeBuildings.js), as the game server's room types them. Both are read through the world-data door,
// installed only while that one read runs and taken down after it, so every other read of the thread stays the
// classic files'. A read never leans on a door an earlier one opened: the teardown leaves the town packs' blocks
// unread, and a made town read on what is left would type its buildings off the wrong blocks. Each type is kept by
// its room.
import { setWorldDataDoor } from '../../src/formats/worldData/worldDataDoor.js';
import { installWorldDataReplacement, bindWorldDataBlocks, quietLocationOverrides, setLayoutPinOracle, _resetWorldDataReplacement } from '../../src/formats/worldData/worldDataReplacement.js';
import { setNewLocationIndexResolver } from '../../src/systems/worldDataVariants.js';
import { LAYOUT_ROOM_MODS } from '../../src/world/interior/interiorShared.js';
import { madeBuilding, madeTownRoom, layoutPacksOfTag } from './madeBuildings.js';
import { openTownPacks } from './interiors.js';

const INTERIOR_KEY = /^interior:m\d{1,10}\.(\d{1,12})(?:\.|$)/;
/** The layout tag above a building key's 24 bits (interiors.js TAG_UNIT). */
const TAG_UNIT = 0x1000000;
/** The most rooms whose type a thread keeps; the oldest is read again. */
export const LAID_KEPT_MAX = 4096;

/**
 * `read` run on `files` with the world-data door serving exactly the town packs `vendors`, and the door taken down
 * after. @template T @param {{ maps: any, blocks: any, bytes?: (name: string) => Uint8Array }} files @param {string[]} vendors @param {() => T} read
 */
export function underTownPacks(files, vendors, read) {
  openTownPacks(files);
  _resetWorldDataReplacement({ assets: false });
  installWorldDataReplacement();
  bindWorldDataBlocks(files.blocks);
  quietLocationOverrides(true);
  const pin = { in: new Set(vendors), out: new Set(LAYOUT_ROOM_MODS.filter((v) => !vendors.includes(v))) };
  setLayoutPinOracle(() => pin);
  try {
    return read();
  } finally {
    setLayoutPinOracle(null);
    _resetWorldDataReplacement({ assets: false });
    setNewLocationIndexResolver(null);
    setWorldDataDoor(null);
  }
}

/**
 * The reader over a thread's `files` (its maps, blocks and bytes): `buildingOf(room, bay)` the type of a pack-laid
 * Bay building (`bay` its town's MAPS.BSA row) or a made town's, `{ type, quality: null, factionId: null }`, or null
 * where none stands. A building's guild and quality are its town's draw, unread here as a classic block's are.
 * @param {{ maps: any, blocks: any, bytes?: (name: string) => Uint8Array }} files
 */
export function laidPlaces(files) {
  /** @type {Map<string, { type: number, quality: null, factionId: null } | null>} */
  const kept = new Map();

  /** `read` run under the packs `vendors` alone. @template T @param {string[]} vendors @param {() => T} read */
  const underPacks = (vendors, read) => underTownPacks(files, vendors, read);

  /** A pack-laid Bay building's type, its block read under the packs. @param {number} raw @param {any} bay */
  function bayLaid(raw, bay) {
    const tag = Math.floor(raw / TAG_UNIT);
    if (tag >= 1 << LAYOUT_ROOM_MODS.length) return null;
    return underPacks(layoutPacksOfTag(tag), () => {
      const location = files.maps.getLocation(bay.region, bay.index);
      const grid = location?.exterior?.exteriorData;
      const key = raw % TAG_UNIT, x = (key >> 16) & 0xff, y = (key >> 8) & 0xff, record = key & 0xff;
      if (!grid || x >= grid.width || y >= grid.height) return null;
      const head = files.blocks.getBlockByName(files.blocks.checkName(files.maps.getRmbBlockName(location, x, y)))?.rmbBlock?.fldHeader;
      const b = record < (head?.numBlockDataRecords ?? 0) ? head.buildingDataList?.[record] : null;
      return Number.isInteger(b?.buildingType) ? b.buildingType : null;
    });
  }

  /**
   * A made town's building's type, read under the door as a Bay building's is: madeBuilding pins the packs its key
   * names, but reads the town's blocks off whatever door stands, which a Bay building's read takes down after it.
   * @param {number} raw the room's building key, its layout tag included @param {string} room
   */
  const madeLaid = (raw, room) => underPacks(layoutPacksOfTag(Math.floor(raw / TAG_UNIT)), () => madeBuilding(files, room)?.type ?? null);

  /** @param {string} room @param {any} bay */
  function buildingOf(room, bay) {
    const m = INTERIOR_KEY.exec(room);
    if (!m || !files.blocks || (!bay && !madeTownRoom(room))) return null;
    if (kept.has(room)) return kept.get(room) ?? null;
    const raw = Number(m[1]);
    const type = bay ? bayLaid(raw, bay) : madeLaid(raw, room);
    const out = type == null ? null : { type, quality: null, factionId: null };
    // a made town not stood yet (the continent still loading) is not kept, so it is read again
    if (bay || type != null) kept.set(room, out);
    if (kept.size > LAID_KEPT_MAX) kept.delete(/** @type {string} */ (kept.keys().next().value));
    return out;
  }
  return { buildingOf };
}
