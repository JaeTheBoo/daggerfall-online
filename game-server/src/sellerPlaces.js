// @ts-check
// A potion seller as its page stands it, for its shelf's grade (src/net/potionShelfLaw.js): its building's quality, 1 to
// 20, as its town's draw hands it (talkTopics.js mergeNamedBuildings), and its town's blocks. A town is read as the
// judge reads its building (judgePlaces.js): a Bay town whose key names no pack off MAPS.BSA as it stands, any other
// under the town packs its key names (judgeLaidPlaces.js), one the port made past the Bay off its place host
// (madeBuildings.js). A seat the files do not name sells as a middling shop in a middling town. Read once a seat.
import { mergeNamedBuildings } from '../../src/systems/talk/talkTopics.js';
import { imperialBlockOf } from '../../src/world/imperialBlocks.js';
import { fabricCellBuildings } from '../../src/world/imperialFabricBuildings.js';
import { LAYOUT_ROOM_MODS } from '../../src/world/interior/interiorShared.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { sellerGrade, SELLER_QUALITY_MOST } from '../../src/net/potionShelfLaw.js';
import { townProsperity, townKeyOf, townDayOf, isEconTown, TOWN_BASE } from '../../src/net/townEconLaw.js';
import { bayLocation } from './stockPlaces.js';
import { underTownPacks } from './judgeLaidPlaces.js';
import { madeTownRead, madeTownRoom, layoutPacksOfTag } from './madeBuildings.js';

const INTERIOR_KEY = /^interior:m(\d{1,10})\.(\d{1,12})(?:\.|$)/;
/** The layout tag above a building key's 24 bits (interiors.js TAG_UNIT). */
const TAG_UNIT = 0x1000000;
/** The sellers read and kept, the ones asked longest ago let go first. */
export const SELLERS_MAX = 2048;
/** A seller the files do not name: a building of the middle quality in a town of 8 blocks, so an Apprentice. */
export const UNREAD_SELLER = Object.freeze({ quality: 10, blocks: 8, townType: null });

/** @typedef {{ quality: number, blocks: number, townType: number | null }} SellerRead */

/** @type {{ maps: any, blocks: any, bytes?: (name: string) => Uint8Array } | null} */
let files = null;
/** @type {Map<string, SellerRead | null>} */
const kept = new Map();

/** The game's files a judge's thread reads sellers from (judgePlaces.js judgePlacesSetup), or null for none. @param {any} f */
export function setSellerFiles(f) {
  files = f && f.maps && f.blocks ? f : null;
  kept.clear();
}

/**
 * The quality the town's draw hands building `record` of its block at (x, y), or null. A cell of the Imperial City's
 * own fabric holds its buildings' own (imperialFabricBuildings.js).
 * @param {any} town @param {(x: number, y: number) => string} blockName @param {number} x @param {number} y @param {number} record
 */
function drawnQuality(town, blockName, x, y, record) {
  const grid = town?.exterior?.exteriorData;
  if (!files || !grid || x >= grid.width || y >= grid.height) return null;
  const own = imperialBlockOf(blockName(x, y));
  if (own) return own.kind === 'own' ? (fabricCellBuildings(own.r, own.c)[record]?.quality ?? null) : null;
  const blocks = [];
  for (let by = 0; by < grid.height; by++)
    for (let bx = 0; bx < grid.width; bx++) {
      const dfBlock = files.blocks.getBlockByName(files.blocks.checkName(blockName(bx, by)));
      if (dfBlock?.rmbBlock?.fldHeader) blocks.push({ dfBlock, x: bx, y: by });
    }
  const at = blocks.find((b) => b.x === x && b.y === y);
  if (!at) return null;
  return mergeNamedBuildings(town.exterior.buildings ?? [], blocks, { locationIndex: town.locationIndex ?? 0 }).get(at)?.[record]?.quality ?? null;
}

/** The seller at `seat` as the files stand it, or null. @param {string} seat @returns {SellerRead | null} */
function readSeller(seat) {
  const m = INTERIOR_KEY.exec(seat);
  const f = files;
  if (!m || !f) return null;
  const raw = Number(m[2]);
  const tag = Math.floor(raw / TAG_UNIT);
  if (tag >= 1 << LAYOUT_ROOM_MODS.length) return null;
  const key = raw % TAG_UNIT;
  const x = (key >> 16) & 0xff, y = (key >> 8) & 0xff, record = key & 0xff;
  const read = (/** @type {any} */ town, /** @type {(x: number, y: number) => string} */ blockName) => {
    const grid = town?.exterior?.exteriorData;
    const quality = drawnQuality(town, blockName, x, y, record);
    if (!grid || !Number.isInteger(quality) || quality < 1 || quality > SELLER_QUALITY_MOST) return null;
    const type = town.mapTableData?.locationType;
    return { quality: /** @type {number} */ (quality), blocks: grid.width * grid.height, townType: Number.isInteger(type) ? type : null };
  };
  const bay = () => {
    const town = bayLocation(f.maps, Number(m[1]));
    return town ? read(town, (bx, by) => String(f.maps.getRmbBlockName(town, bx, by) ?? '')) : null;
  };
  const made = madeTownRoom(seat);
  if (tag === 0 && !made) return bay();
  return underTownPacks(f, layoutPacksOfTag(tag), () => (made ? madeTownRead(f, seat, read) : bay()));
}

/** The seller at `seat`, or null where the files do not name one. @param {string} seat @returns {SellerRead | null} */
export function sellerOf(seat) {
  if (!files || typeof seat !== 'string') return null;
  if (kept.has(seat)) {
    const had = kept.get(seat) ?? null;
    kept.delete(seat);
    kept.set(seat, had);
    return had;
  }
  let read = null;
  try {
    read = readSeller(seat);
  } catch {
    read = null;
  }
  kept.set(seat, read);
  while (kept.size > SELLERS_MAX) kept.delete(/** @type {string} */ (kept.keys().next().value));
  return read;
}

/** Whether list `s` of a building of `type` holds potions a grade brews: a shop's counter shelf, or a hall's Buy Potions. @param {any} s @param {number | null} type */
export const sellsPotions = (s, type) =>
  (s?.k === 'shelf' && s.i === 0 && (type === BUILDING_TYPES.Alchemist || type === BUILDING_TYPES.GeneralStore)) || (s?.k === 'guild' && s.i === 1);

/**
 * A town's Prosperity on the real day `now` falls in, as its size and its market's cycle set it (townEconLaw.js
 * townProsperity), the middle for a place with no economy. @param {any} place @param {number | null} townType @param {number} now
 */
export function sellerProsperity(place, townType, now) {
  const type = townType ?? place?.locationType ?? null;
  const pixel = place?.mapPixel;
  if (!pixel || !isEconTown(type)) return TOWN_BASE;
  return townProsperity({ key: townKeyOf(pixel.x, pixel.y), type, day: townDayOf(now) });
}

/**
 * The seller at `seat` as its potions read it (systems/potionShelves.js PotionSeller).
 * @param {string} seat @param {any} place the seat's place (actPlace.js) @param {number} [now] @returns {import('../../src/systems/potionShelves.js').PotionSeller}
 */
export function potionSellerAt(seat, place, now = Date.now()) {
  const read = sellerOf(seat) ?? UNREAD_SELLER;
  const region = Number.isSafeInteger(place?.regionIndex) ? place.regionIndex : null;
  return { grade: sellerGrade(read.quality, read.blocks), quality: read.quality, prosperity: sellerProsperity(place, read.townType, now), region };
}
