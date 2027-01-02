// @ts-check
// The numbers a dungeon pack's own blocks, models and pictures take in the game: ranges past every other owner's, one
// stretch of each a pack, by the pack's permanent number (packList.js). A leaf: no imports.

/** The highest number a pack may have: its blocks end below the walled towns' 1,000,000 (world/imperialBlocks.js). */
export const PACK_NUMBER_MAX = 89;
/** The most blocks, models and pictures one pack may hold. */
export const PACK_ITEMS_MAX = 1000;
/** Where a pack's entrances begin among its blocks. */
export const PACK_ENTRANCES_FROM = 700;

/** The first block index past the curated blocks and below the town walls. */
export const PACK_BLOCK_INDEX = 910_000;
/** The first model id: past Daggerfall's, the town walls' and the capitals' families. */
export const PACK_MODEL_ID = 70_000_000;
/** The first pseudo-archive: each picture is record 0 of an archive of its own, so a model loads only the ones it wears. */
export const PACK_PICTURE_ARCHIVE = 910_000;
/** The last pseudo-archive a pack can take. */
export const PACK_PICTURE_ARCHIVE_LAST = PACK_PICTURE_ARCHIVE + PACK_NUMBER_MAX * PACK_ITEMS_MAX + PACK_ITEMS_MAX - 1;
/** A block's place in the file, which its doors' saved ids are counted from: past the curated blocks' (2^36), apart by
 *  more than any object's offset. */
const PACK_BLOCK_POSITION = 2 ** 36 + 10_000 * 2 ** 28;

/** @param {number} number @param {number} item */
const slot = (number, item) => {
  if (!Number.isInteger(number) || number < 1 || number > PACK_NUMBER_MAX) throw new RangeError(`pack number ${number}`);
  if (!Number.isInteger(item) || item < 0 || item >= PACK_ITEMS_MAX) throw new RangeError(`pack item ${item}`);
  return number * PACK_ITEMS_MAX + item;
};

/** @param {number} number the pack's @param {number} item the block's place among the pack's */
export const packBlockIndex = (number, item) => PACK_BLOCK_INDEX + slot(number, item);
/** @param {number} number @param {number} item */
export const packBlockPosition = (number, item) => PACK_BLOCK_POSITION + slot(number, item) * 2 ** 28;
/** @param {number} number @param {number} item */
export const packModelId = (number, item) => PACK_MODEL_ID + slot(number, item);
/** @param {number} number @param {number} item */
export const packPictureArchive = (number, item) => PACK_PICTURE_ARCHIVE + slot(number, item);

/** Whether a model is a pack's. @param {number} id */
export const isPackModelId = (id) => id >= PACK_MODEL_ID && id < PACK_MODEL_ID + (PACK_NUMBER_MAX + 1) * PACK_ITEMS_MAX;

/** Where a pack dungeon's word stands among the curated blocks' in a room's name (net/wire.js dungeonRoomTag): `.c901`
 *  is the first pack's, and the relay admits it as it admits a curated block's. */
export const PACK_ROOM_FROM = 900;
/** @param {number} room the pack's room word (packList.js) */
export const packRoomNumber = (room) => PACK_ROOM_FROM + room;
